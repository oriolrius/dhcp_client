//! DHCPv4 packet build and parse (RFC 2131 / RFC 2132). Pure code, no I/O.

use std::fmt::Write as _;
use std::net::Ipv4Addr;

pub const SERVER_PORT: u16 = 67;
pub const CLIENT_PORT: u16 = 68;
const MAGIC_COOKIE: [u8; 4] = [99, 130, 83, 99];
const BOOTP_FIXED_LEN: usize = 236;
const MIN_PACKET_LEN: usize = 300;

/// Options we ask the server for (option 55).
pub const DEFAULT_PARAMS: &[u8] = &[
    1, 2, 3, 6, 12, 15, 26, 28, 42, 44, 46, 47, 51, 54, 58, 59, 66, 67, 114, 119, 121, 150, 249,
    252,
];

/// Build a DHCPDISCOVER with the broadcast flag set, so the server replies by broadcast
/// and we can receive the offer without an IP address.
pub fn build_discover(xid: u32, mac: [u8; 6], params: &[u8], vendor_class: &str) -> Vec<u8> {
    let mut p = vec![0u8; BOOTP_FIXED_LEN];
    p[0] = 1; // op: BOOTREQUEST
    p[1] = 1; // htype: Ethernet
    p[2] = 6; // hlen
    p[4..8].copy_from_slice(&xid.to_be_bytes());
    p[10] = 0x80; // flags: broadcast
    p[28..34].copy_from_slice(&mac);
    p.extend_from_slice(&MAGIC_COOKIE);

    p.extend_from_slice(&[53, 1, 1]); // message type: DISCOVER
    p.extend_from_slice(&[61, 7, 1]); // client identifier: type 1 (Ethernet) + MAC
    p.extend_from_slice(&mac);
    p.extend_from_slice(&[57, 2]); // max message size
    p.extend_from_slice(&1500u16.to_be_bytes());
    let params = &params[..params.len().min(255)];
    p.extend_from_slice(&[55, params.len() as u8]);
    p.extend_from_slice(params);
    let vc = vendor_class.as_bytes();
    let vc = &vc[..vc.len().min(255)];
    if !vc.is_empty() {
        p.extend_from_slice(&[60, vc.len() as u8]);
        p.extend_from_slice(vc);
    }
    p.push(255); // end
    if p.len() < MIN_PACKET_LEN {
        p.resize(MIN_PACKET_LEN, 0);
    }
    p
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub op: u8,
    pub xid: u32,
    pub ciaddr: Ipv4Addr,
    pub yiaddr: Ipv4Addr,
    pub siaddr: Ipv4Addr,
    pub giaddr: Ipv4Addr,
    pub chaddr: [u8; 6],
    pub sname: String,
    pub file: String,
    pub options: Vec<(u8, Vec<u8>)>,
}

impl Reply {
    pub fn option(&self, code: u8) -> Option<&[u8]> {
        self.options
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, v)| v.as_slice())
    }

    pub fn message_type(&self) -> Option<u8> {
        self.option(53).and_then(|v| v.first().copied())
    }

    pub fn server_id(&self) -> Option<Ipv4Addr> {
        self.option(54).and_then(ip_at0)
    }
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    TooShort,
    BadCookie,
    BadOption,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ParseError::TooShort => "packet too short",
            ParseError::BadCookie => "no DHCP magic cookie",
            ParseError::BadOption => "malformed option",
        })
    }
}

pub fn parse(buf: &[u8]) -> Result<Reply, ParseError> {
    if buf.len() < BOOTP_FIXED_LEN + 4 {
        return Err(ParseError::TooShort);
    }
    if buf[236..240] != MAGIC_COOKIE {
        return Err(ParseError::BadCookie);
    }
    let ip = |o: usize| Ipv4Addr::new(buf[o], buf[o + 1], buf[o + 2], buf[o + 3]);
    let mut chaddr = [0u8; 6];
    chaddr.copy_from_slice(&buf[28..34]);

    let mut options: Vec<(u8, Vec<u8>)> = Vec::new();
    parse_options(&buf[240..], &mut options)?;

    // Option 52 (overload): more options live in the file and/or sname fields.
    let overload = options
        .iter()
        .find(|(c, _)| *c == 52)
        .and_then(|(_, v)| v.first().copied())
        .unwrap_or(0);
    if overload & 1 != 0 {
        parse_options(&buf[108..236], &mut options)?;
    }
    if overload & 2 != 0 {
        parse_options(&buf[44..108], &mut options)?;
    }

    Ok(Reply {
        op: buf[0],
        xid: u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]),
        ciaddr: ip(12),
        yiaddr: ip(16),
        siaddr: ip(20),
        giaddr: ip(24),
        chaddr,
        sname: if overload & 2 != 0 {
            String::new()
        } else {
            cstr(&buf[44..108])
        },
        file: if overload & 1 != 0 {
            String::new()
        } else {
            cstr(&buf[108..236])
        },
        options,
    })
}

/// Parse a TLV option area. Repeated codes are joined (RFC 3396).
fn parse_options(mut b: &[u8], out: &mut Vec<(u8, Vec<u8>)>) -> Result<(), ParseError> {
    while let Some((&code, rest)) = b.split_first() {
        match code {
            0 => b = rest,
            255 => break,
            _ => {
                let (&len, rest) = rest.split_first().ok_or(ParseError::BadOption)?;
                let len = len as usize;
                if rest.len() < len {
                    return Err(ParseError::BadOption);
                }
                let data = &rest[..len];
                match out.iter_mut().find(|(c, _)| *c == code) {
                    Some((_, v)) => v.extend_from_slice(data),
                    None => out.push((code, data.to_vec())),
                }
                b = &rest[len..];
            }
        }
    }
    Ok(())
}

fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).into_owned()
}

fn ip_at0(v: &[u8]) -> Option<Ipv4Addr> {
    (v.len() >= 4).then(|| Ipv4Addr::new(v[0], v[1], v[2], v[3]))
}

pub fn message_type_name(t: u8) -> &'static str {
    match t {
        1 => "DHCPDISCOVER",
        2 => "DHCPOFFER",
        3 => "DHCPREQUEST",
        4 => "DHCPDECLINE",
        5 => "DHCPACK",
        6 => "DHCPNAK",
        7 => "DHCPRELEASE",
        8 => "DHCPINFORM",
        _ => "UNKNOWN",
    }
}

pub fn option_name(code: u8) -> &'static str {
    match code {
        1 => "subnet-mask",
        2 => "time-offset",
        3 => "router",
        4 => "time-server",
        6 => "dns-server",
        12 => "hostname",
        19 => "ip-forwarding",
        15 => "domain-name",
        26 => "interface-mtu",
        28 => "broadcast-address",
        31 => "router-discovery",
        33 => "static-routes",
        42 => "ntp-server",
        43 => "vendor-specific",
        44 => "netbios-name-server",
        46 => "netbios-node-type",
        47 => "netbios-scope",
        50 => "requested-ip",
        51 => "lease-time",
        52 => "option-overload",
        53 => "message-type",
        54 => "server-id",
        55 => "parameter-list",
        56 => "message",
        57 => "max-message-size",
        58 => "renewal-time",
        59 => "rebinding-time",
        60 => "vendor-class",
        61 => "client-id",
        66 => "tftp-server",
        67 => "bootfile-name",
        81 => "client-fqdn",
        82 => "relay-agent-info",
        108 => "ipv6-only-preferred",
        114 => "captive-portal",
        119 => "domain-search",
        121 => "classless-routes",
        150 => "tftp-server-address",
        249 => "ms-classless-routes",
        252 => "wpad-url",
        _ => "unknown",
    }
}

/// Human-readable value of one option.
pub fn format_option(code: u8, v: &[u8]) -> String {
    let ips = || -> Option<String> {
        if v.is_empty() || !v.len().is_multiple_of(4) {
            return None;
        }
        Some(
            v.chunks(4)
                .map(|c| Ipv4Addr::new(c[0], c[1], c[2], c[3]).to_string())
                .collect::<Vec<_>>()
                .join(", "),
        )
    };
    let secs = || (v.len() == 4).then(|| duration(u32::from_be_bytes([v[0], v[1], v[2], v[3]])));
    let text = || -> Option<String> {
        let s = v.strip_suffix(&[0]).unwrap_or(v);
        (!s.is_empty() && s.iter().all(|&c| (0x20..0x7f).contains(&c)))
            .then(|| String::from_utf8_lossy(s).into_owned())
    };
    let out = match code {
        1 | 3 | 4 | 6 | 28 | 42 | 44 | 50 | 54 | 150 => ips(),
        2 => (v.len() == 4).then(|| format!("{} s", i32::from_be_bytes([v[0], v[1], v[2], v[3]]))),
        51 | 58 | 59 | 108 => secs(),
        26 | 57 => (v.len() == 2).then(|| u16::from_be_bytes([v[0], v[1]]).to_string()),
        53 => v.first().map(|&t| message_type_name(t).to_string()),
        19 | 31 => (v.len() == 1).then(|| if v[0] == 0 { "off" } else { "on" }.to_string()),
        46 => v.first().map(|&t| {
            match t {
                1 => "B-node",
                2 => "P-node",
                4 => "M-node",
                8 => "H-node",
                _ => "?",
            }
            .to_string()
        }),
        33 => static_routes(v),
        55 => Some(
            v.iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(", "),
        ),
        119 => domain_search(v),
        121 | 249 => classless_routes(v),
        12 | 15 | 47 | 56 | 60 | 66 | 67 | 114 | 252 => text(),
        _ => None,
    };
    out.unwrap_or_else(|| hex(v))
}

pub fn hex(v: &[u8]) -> String {
    let mut s = String::with_capacity(v.len() * 3);
    for (i, b) in v.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{b:02x}");
    }
    s
}

pub fn duration(s: u32) -> String {
    if s == u32::MAX {
        return "infinite".into();
    }
    let (d, h, m, sec) = (s / 86400, s / 3600 % 24, s / 60 % 60, s % 60);
    let mut out = format!("{s} s (");
    if d > 0 {
        let _ = write!(out, "{d}d ");
    }
    let _ = write!(out, "{h:02}:{m:02}:{sec:02})");
    out
}

fn static_routes(v: &[u8]) -> Option<String> {
    if v.is_empty() || !v.len().is_multiple_of(8) {
        return None;
    }
    Some(
        v.chunks(8)
            .map(|c| {
                format!(
                    "{} via {}",
                    Ipv4Addr::new(c[0], c[1], c[2], c[3]),
                    Ipv4Addr::new(c[4], c[5], c[6], c[7])
                )
            })
            .collect::<Vec<_>>()
            .join(", "),
    )
}

/// RFC 3442: <width><significant octets of dest><router>.
fn classless_routes(mut v: &[u8]) -> Option<String> {
    let mut routes = Vec::new();
    while let Some((&width, rest)) = v.split_first() {
        if width > 32 {
            return None;
        }
        let n = (width as usize).div_ceil(8);
        if rest.len() < n + 4 {
            return None;
        }
        let mut dst = [0u8; 4];
        dst[..n].copy_from_slice(&rest[..n]);
        let gw = &rest[n..n + 4];
        routes.push(format!(
            "{}/{} via {}",
            Ipv4Addr::from(dst),
            width,
            Ipv4Addr::new(gw[0], gw[1], gw[2], gw[3])
        ));
        v = &rest[n + 4..];
    }
    (!routes.is_empty()).then(|| routes.join(", "))
}

/// RFC 3397: DNS names with compression pointers.
fn domain_search(v: &[u8]) -> Option<String> {
    let mut names = Vec::new();
    let mut pos = 0;
    while pos < v.len() {
        let mut name = String::new();
        let mut p = pos;
        let mut jumped = false;
        let mut hops = 0;
        loop {
            let len = *v.get(p)? as usize;
            if len == 0 {
                if !jumped {
                    pos = p + 1;
                }
                break;
            }
            if len & 0xc0 == 0xc0 {
                let ptr = ((len & 0x3f) << 8) | *v.get(p + 1)? as usize;
                if !jumped {
                    pos = p + 2;
                }
                jumped = true;
                hops += 1;
                if hops > 32 || ptr >= v.len() {
                    return None;
                }
                p = ptr;
                continue;
            }
            let label = v.get(p + 1..p + 1 + len)?;
            if !name.is_empty() {
                name.push('.');
            }
            name.push_str(&String::from_utf8_lossy(label));
            p += 1 + len;
        }
        names.push(name);
    }
    (!names.is_empty()).then(|| names.join(", "))
}

pub fn format_mac(m: &[u8; 6]) -> String {
    m.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(":")
}

pub fn parse_mac(s: &str) -> Option<[u8; 6]> {
    let parts: Vec<&str> = s.split([':', '-']).collect();
    if parts.len() != 6 {
        return None;
    }
    let mut m = [0u8; 6];
    for (i, p) in parts.iter().enumerate() {
        if p.len() != 2 {
            return None;
        }
        m[i] = u8::from_str_radix(p, 16).ok()?;
    }
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAC: [u8; 6] = [0x02, 0x11, 0x22, 0x33, 0x44, 0x55];

    fn offer() -> Vec<u8> {
        let mut p = vec![0u8; 236];
        p[0] = 2;
        p[1] = 1;
        p[2] = 6;
        p[4..8].copy_from_slice(&0xdeadbeefu32.to_be_bytes());
        p[16..20].copy_from_slice(&[10, 2, 0, 99]);
        p[28..34].copy_from_slice(&MAC);
        p.extend_from_slice(&MAGIC_COOKIE);
        p.extend_from_slice(&[53, 1, 2, 54, 4, 10, 2, 0, 1, 51, 4, 0, 1, 81, 128]);
        p.extend_from_slice(&[1, 4, 255, 255, 255, 0, 3, 4, 10, 2, 0, 1]);
        p.extend_from_slice(&[6, 8, 1, 1, 1, 1, 8, 8, 8, 8, 0, 255]);
        p
    }

    #[test]
    fn discover_layout() {
        let p = build_discover(0x01020304, MAC, DEFAULT_PARAMS, "x");
        assert!(p.len() >= MIN_PACKET_LEN);
        assert_eq!(&p[0..3], &[1, 1, 6]);
        assert_eq!(&p[4..8], &[1, 2, 3, 4]);
        assert_eq!(p[10], 0x80);
        assert_eq!(&p[28..34], &MAC);
        assert_eq!(&p[236..240], &MAGIC_COOKIE);
        assert_eq!(&p[240..243], &[53, 1, 1]);
        let r = parse(&p).unwrap();
        assert_eq!(r.message_type(), Some(1));
        assert_eq!(r.option(55).unwrap(), DEFAULT_PARAMS);
        assert_eq!(r.option(60).unwrap(), b"x");
    }

    #[test]
    fn parse_offer() {
        let r = parse(&offer()).unwrap();
        assert_eq!(r.op, 2);
        assert_eq!(r.xid, 0xdeadbeef);
        assert_eq!(r.yiaddr, Ipv4Addr::new(10, 2, 0, 99));
        assert_eq!(r.chaddr, MAC);
        assert_eq!(r.message_type(), Some(2));
        assert_eq!(r.server_id(), Some(Ipv4Addr::new(10, 2, 0, 1)));
        assert_eq!(format_option(6, r.option(6).unwrap()), "1.1.1.1, 8.8.8.8");
        assert_eq!(
            format_option(51, r.option(51).unwrap()),
            "86400 s (1d 00:00:00)"
        );
    }

    #[test]
    fn reject_garbage() {
        assert_eq!(parse(&[0; 10]), Err(ParseError::TooShort));
        assert_eq!(parse(&[0; 300]), Err(ParseError::BadCookie));
        let mut p = offer();
        p.truncate(p.len() - 3);
        p.extend_from_slice(&[6, 50, 1]);
        assert_eq!(parse(&p), Err(ParseError::BadOption));
    }

    #[test]
    fn rfc3396_concat() {
        let mut p = offer();
        p.pop();
        p.extend_from_slice(&[15, 3, b'a', b'b', b'c', 15, 2, b'.', b'd', 255]);
        assert_eq!(parse(&p).unwrap().option(15).unwrap(), b"abc.d");
    }

    #[test]
    fn overload_in_file() {
        let mut p = offer();
        p.pop();
        p.extend_from_slice(&[52, 1, 1, 255]);
        p[108..112].copy_from_slice(&[66, 2, b'h', b'i']);
        p[112] = 255;
        let r = parse(&p).unwrap();
        assert_eq!(r.option(66).unwrap(), b"hi");
        assert_eq!(r.file, "");
    }

    #[test]
    fn classless() {
        let v = [24, 192, 168, 5, 10, 2, 0, 1, 0, 10, 2, 0, 254];
        assert_eq!(
            format_option(121, &v),
            "192.168.5.0/24 via 10.2.0.1, 0.0.0.0/0 via 10.2.0.254"
        );
    }

    #[test]
    fn search_list_with_pointer() {
        // "eng.ex.com" then "corp" + pointer to "ex.com" (offset 4)
        let v = [
            3, b'e', b'n', b'g', 2, b'e', b'x', 3, b'c', b'o', b'm', 0, 4, b'c', b'o', b'r', b'p',
            0xc0, 4,
        ];
        assert_eq!(format_option(119, &v), "eng.ex.com, corp.ex.com");
    }

    #[test]
    fn mac_roundtrip() {
        assert_eq!(parse_mac("02:11:22:33:44:55"), Some(MAC));
        assert_eq!(parse_mac("02-11-22-33-44-55"), Some(MAC));
        assert_eq!(parse_mac("zz:11:22:33:44:55"), None);
        assert_eq!(format_mac(&MAC), "02:11:22:33:44:55");
    }
}
