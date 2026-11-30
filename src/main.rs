//! dhcp-client: broadcast a DHCPDISCOVER and print every DHCPOFFER on the LAN.
//! Zero dependencies: std only, one static binary for Linux and Windows.

mod dhcp;
mod net;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{self, ErrorKind, IsTerminal};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::process::ExitCode;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "\
dhcp-client — broadcast a DHCPDISCOVER and dump every DHCPOFFER on the LAN.
It only asks and listens: it never sends DHCPREQUEST, so it never takes a lease.

USAGE:
    dhcp-client [OPTIONS]

OPTIONS:
    -i, --iface <NAME>     Linux: send and listen on this interface (SO_BINDTODEVICE)
    -b, --bind <IPV4>      Probe only the interface with this local IPv4.
                           Default on Windows: every active IPv4 interface.
                           Default on Linux: the interface of the default route.
    -t, --timeout <SECS>   How long to listen for offers (default 10)
    -m, --mac <MAC>        Client MAC in chaddr (default: random, locally administered)
    -r, --raw              Also print the hex dump of each offer
    -v, --verbose          Print packets that are ignored (other clients, not DHCP)
    -h, --help             Print this help
    -V, --version          Print the version

EXIT CODE:
    0 at least one offer, 1 no offer, 2 error

Port 68 needs root on Linux (sudo, or setcap cap_net_bind_service,cap_net_raw+ep).
";

struct Args {
    iface: Option<String>,
    bind: Ipv4Addr,
    timeout: Duration,
    mac: Option<[u8; 6]>,
    raw: bool,
    verbose: bool,
}

fn parse_args() -> Result<Option<Args>, String> {
    let mut a = Args {
        iface: None,
        bind: Ipv4Addr::UNSPECIFIED,
        timeout: Duration::from_secs(10),
        mac: None,
        raw: false,
        verbose: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        let mut value = |name: &str| {
            inline
                .clone()
                .or_else(|| it.next())
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match flag.as_str() {
            "-i" | "--iface" => a.iface = Some(value("--iface")?),
            "-b" | "--bind" => {
                let v = value("--bind")?;
                a.bind = v.parse().map_err(|_| format!("bad IPv4 address: {v}"))?;
            }
            "-t" | "--timeout" => {
                let v = value("--timeout")?;
                let s: f64 = v.parse().map_err(|_| format!("bad timeout: {v}"))?;
                if !(s > 0.0 && s <= 3600.0) {
                    return Err(format!("timeout must be in (0, 3600]: {v}"));
                }
                a.timeout = Duration::from_secs_f64(s);
            }
            "-m" | "--mac" => {
                let v = value("--mac")?;
                a.mac = Some(dhcp::parse_mac(&v).ok_or_else(|| format!("bad MAC: {v}"))?);
            }
            "-r" | "--raw" => a.raw = true,
            "-v" | "--verbose" => a.verbose = true,
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("dhcp-client {VERSION}");
                return Ok(None);
            }
            _ => return Err(format!("unknown argument: {arg} (see --help)")),
        }
    }
    Ok(Some(a))
}

/// splitmix64 seeded from time, pid and a stack address. Good enough for xid/MAC.
struct Rng(u64);
impl Rng {
    fn new() -> Self {
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let local = 0u8;
        let addr = &local as *const u8 as u64;
        Rng(t ^ ((std::process::id() as u64) << 32) ^ addr.rotate_left(17))
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

fn main() -> ExitCode {
    // Started by a double click in Explorer: keep the window open at the end.
    let own_console = net::own_console() && io::stdin().is_terminal();
    let code = real_main();
    if own_console {
        println!("\nPress Enter to close this window.");
        let _ = io::stdin().read_line(&mut String::new());
    }
    code
}

fn real_main() -> ExitCode {
    let args = match parse_args() {
        Ok(Some(a)) => a,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(0) => ExitCode::from(1),
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            if e.kind() == ErrorKind::PermissionDenied {
                eprintln!(
                    "hint: port 68 is privileged. Linux: run with sudo. \
                     Windows: allow the program in the firewall."
                );
            }
            ExitCode::from(2)
        }
    }
}

/// One socket per probed interface.
struct Probe {
    label: String,
    sock: UdpSocket,
}

fn open_probes(a: &Args) -> io::Result<Vec<Probe>> {
    let single = |label: String| -> io::Result<Vec<Probe>> {
        let sock = net::open(a.bind, dhcp::CLIENT_PORT, a.iface.as_deref())?;
        Ok(vec![Probe { label, sock }])
    };
    if let Some(i) = &a.iface {
        return single(format!("interface {i}"));
    }
    if !a.bind.is_unspecified() {
        return single(a.bind.to_string());
    }
    // No interface given: on Windows, probe every active IPv4 interface.
    let ips = net::local_ipv4s().unwrap_or_default();
    if ips.is_empty() {
        return single("default route".into());
    }
    let mut probes = Vec::new();
    let mut last_err = None;
    for ip in ips {
        match net::open(ip, dhcp::CLIENT_PORT, None) {
            Ok(sock) => probes.push(Probe {
                label: ip.to_string(),
                sock,
            }),
            Err(e) => {
                eprintln!("· skip {ip}: {e}");
                last_err = Some(e);
            }
        }
    }
    match (probes.is_empty(), last_err) {
        (true, Some(e)) => Err(e),
        (true, None) => single("default route".into()),
        _ => Ok(probes),
    }
}

/// A datagram received by one probe thread.
struct Rx {
    probe: usize,
    data: Vec<u8>,
    from: SocketAddr,
    at: Duration,
}

fn run(a: &Args) -> io::Result<usize> {
    let mut rng = Rng::new();
    let xid = rng.next() as u32;
    let mac = a.mac.unwrap_or_else(|| {
        let r = rng.next().to_be_bytes();
        // locally administered (bit 1) + unicast (bit 0 clear)
        [(r[0] & 0xfc) | 0x02, r[1], r[2], r[3], r[4], r[5]]
    });

    let probes = open_probes(a)?;
    let pkt = dhcp::build_discover(
        xid,
        mac,
        dhcp::DEFAULT_PARAMS,
        &format!("dhcp-client/{VERSION}"),
    );

    println!(
        "dhcp-client {VERSION} · DHCPDISCOVER xid=0x{xid:08x} chaddr={}",
        dhcp::format_mac(&mac)
    );
    let start = Instant::now();
    let deadline = start + a.timeout;
    let (tx, rx) = mpsc::channel::<io::Result<Rx>>();
    let mut sent = 0;
    for (idx, p) in probes.iter().enumerate() {
        match p
            .sock
            .send_to(&pkt, (Ipv4Addr::BROADCAST, dhcp::SERVER_PORT))
        {
            Ok(_) => {
                sent += 1;
                println!("  sent {} bytes via {}", pkt.len(), p.label);
            }
            Err(e) => {
                println!("  send via {} failed: {e}", p.label);
                continue;
            }
        }
        let sock = p.sock.try_clone()?;
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                let now = Instant::now();
                if now >= deadline {
                    return;
                }
                if let Err(e) = sock.set_read_timeout(Some(deadline - now)) {
                    let _ = tx.send(Err(e));
                    return;
                }
                match sock.recv_from(&mut buf) {
                    Ok((n, from)) => {
                        let msg = Rx {
                            probe: idx,
                            data: buf[..n].to_vec(),
                            from,
                            at: start.elapsed(),
                        };
                        if tx.send(Ok(msg)).is_err() {
                            return;
                        }
                    }
                    Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                        return;
                    }
                    // Windows reports ICMP port-unreachable on UDP as ConnectionReset.
                    Err(e) if e.kind() == ErrorKind::ConnectionReset => continue,
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        return;
                    }
                }
            }
        });
    }
    drop(tx);
    if sent == 0 {
        return Err(io::Error::other(
            "the DISCOVER could not be sent on any interface",
        ));
    }
    println!("  listening {:.1} s ...\n", a.timeout.as_secs_f64());

    let mut offers = 0usize;
    let mut seen: HashSet<Vec<u8>> = HashSet::new();
    let mut servers: BTreeMap<String, BTreeSet<Ipv4Addr>> = BTreeMap::new();
    for msg in rx {
        let m = match msg {
            Ok(m) => m,
            Err(e) => {
                eprintln!("· receive error: {e}");
                continue;
            }
        };
        let label = &probes[m.probe].label;
        let r = match dhcp::parse(&m.data) {
            Ok(r) => r,
            Err(e) => {
                if a.verbose {
                    println!("· ignored {} bytes from {}: {e}", m.data.len(), m.from);
                }
                continue;
            }
        };
        if r.op != 2 || r.xid != xid {
            if a.verbose {
                let t = r.message_type().map(dhcp::message_type_name).unwrap_or("?");
                println!(
                    "· ignored {t} from {} (xid=0x{:08x}, chaddr={})",
                    m.from,
                    r.xid,
                    dhcp::format_mac(&r.chaddr)
                );
            }
            continue;
        }
        // The same datagram can reach more than one socket, and servers retransmit.
        if !seen.insert(m.data.clone()) {
            continue;
        }
        offers += 1;
        let entry = servers.entry(label.clone()).or_default();
        if let Some(s) = r.server_id() {
            entry.insert(s);
        }
        print_reply(offers, &r, m.from, label, m.at);
        if a.raw {
            println!("  raw ({} bytes):", m.data.len());
            for chunk in m.data.chunks(16) {
                println!("    {}", dhcp::hex(chunk));
            }
        }
        println!();
    }

    if offers == 0 {
        println!(
            "no offer in {:.1} s (no DHCP server, firewall, or wrong interface?)",
            a.timeout.as_secs_f64()
        );
        println!(
            "hint: check with tcpdump/Wireshark if an offer reaches the wire. If it does, a \
             host firewall drops broadcasts (e.g. Proxmox 'nosmurfs')."
        );
        if a.mac.is_none() {
            println!(
                "hint: some servers ignore the broadcast flag and reply by unicast to the \
                 chaddr MAC. Retry with --mac <MAC of your network card>."
            );
        }
        return Ok(0);
    }
    println!("summary: {offers} offer(s)");
    for (label, set) in &servers {
        let list: Vec<String> = set.iter().map(|s| s.to_string()).collect();
        println!(
            "  on {label}: {} server(s): {}",
            set.len(),
            if list.is_empty() {
                "?".into()
            } else {
                list.join(", ")
            }
        );
        if set.len() > 1 {
            println!("  WARNING: more than one DHCP server on {label} — check for a rogue server");
        }
    }
    Ok(offers)
}

fn print_reply(n: usize, r: &dhcp::Reply, from: SocketAddr, label: &str, elapsed: Duration) {
    let t = r
        .message_type()
        .map(dhcp::message_type_name)
        .unwrap_or("BOOTREPLY");
    println!(
        "#{n} {t} from {from} on {label} after {:.1} ms",
        elapsed.as_secs_f64() * 1000.0
    );
    let row = |k: &str, v: String| println!("  {k:<16} {v}");
    row("offered-ip", r.yiaddr.to_string());
    if !r.siaddr.is_unspecified() {
        row("next-server", r.siaddr.to_string());
    }
    if !r.giaddr.is_unspecified() {
        row("relay-agent", r.giaddr.to_string());
    }
    if !r.ciaddr.is_unspecified() {
        row("client-ip", r.ciaddr.to_string());
    }
    if !r.sname.is_empty() {
        row("server-name", r.sname.clone());
    }
    if !r.file.is_empty() {
        row("boot-file", r.file.clone());
    }
    println!("  options:");
    for (code, v) in &r.options {
        println!(
            "    {code:>3}  {:<20} {}",
            dhcp::option_name(*code),
            dhcp::format_option(*code, v)
        );
    }
}
