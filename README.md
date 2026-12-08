<div align="center">

# 📡 dhcp-client

**Shout into the LAN, see who answers.**

One small static binary that broadcasts a `DHCPDISCOVER` and prints every `DHCPOFFER`
it hears: offered IP, router, DNS, NTP, boot file, every option decoded.

![Rust](https://img.shields.io/badge/rust-std%20only-B7410E?logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-Apache--2.0-blue)
![Dependencies](https://img.shields.io/badge/dependencies-0-2E7D32)
![Linux](https://img.shields.io/badge/Linux-static%20musl-FCC624?logo=linux&logoColor=black)
![Windows](https://img.shields.io/badge/Windows-no%20Npcap%2C%20no%20admin-0078D6?logo=windows&logoColor=white)
[![Microsoft Store](https://img.shields.io/badge/Microsoft%20Store-dhcp--client-0078D6?logo=microsoftstore&logoColor=white)](https://apps.microsoft.com/detail/9N18W1DNJX1S)

</div>

---

## Why

- 🕵️ **Find rogue DHCP servers**: more than one server answers → you get a warning.
- 🔍 **See the real options** a server hands out, without touching your network config.
- 🧪 **Debug DHCP** on a lab network, a VLAN, a PXE setup or a fresh router.

It only asks and listens. It never sends `DHCPREQUEST`, so it never takes a lease.

## Zero dependencies

- **No crates**: Rust `std` only. Sockets use direct FFI to libc / Winsock.
- **No runtime**: Linux is a static musl binary; Windows is a static-CRT `.exe` that uses
  only DLLs that ship with Windows.
- **No packet driver**: a plain UDP socket, so no libpcap and no Npcap.

## Install

### Windows: Microsoft Store (recommended)

<a href="https://apps.microsoft.com/detail/9N18W1DNJX1S?mode=direct">
  <img src="https://get.microsoft.com/images/en-us%20dark.svg" width="200" alt="Get it from Microsoft"/>
</a>

Or from a terminal (same Store package, through winget):

```powershell
winget install 9N18W1DNJX1S --source msstore
```

Then open a terminal and run `dhcp-client`. The Store version:

- is **signed by Microsoft**: no "Windows protected your PC", and it also runs on PCs with
  **Smart App Control** on;
- updates itself with the Store;
- adds the `dhcp-client` command and a Start menu entry (it probes all interfaces and
  waits for Enter).

### Windows: winget community catalog

> [!NOTE]
> The winget package `OriolRius.DhcpClient` is waiting for review in the winget catalog
> ([microsoft/winget-pkgs#500047](https://github.com/microsoft/winget-pkgs/pull/500047)).
> Until it is merged, use the Microsoft Store or the [direct download](#windows-direct-download).

```powershell
winget install OriolRius.DhcpClient
```

Then open a **new** terminal and run `dhcp-client`.

Why winget is a good way on Windows:

- winget checks the SHA256 of the download against its manifest, and Microsoft Defender
  scans the package when it enters the winget catalog.
- winget marks the file as coming from a trusted source, not as "downloaded from the
  Internet". So **SmartScreen does not show "Windows protected your PC"**.
- One command to update or remove it:

```powershell
winget upgrade OriolRius.DhcpClient
winget uninstall OriolRius.DhcpClient
```

### Windows: direct download

Download `dhcp-client-x86_64-windows.exe` from the
[latest release](https://github.com/oriolrius/dhcp_client/releases/latest).
No installer, no admin rights, no Npcap.

The `.exe` has no code signature. A browser marks it as "downloaded from the Internet",
so on the first double-click **SmartScreen** can show *"Windows protected your PC"*:
click **More info → Run anyway** once. Or check the file and remove the mark yourself:

```powershell
Get-FileHash .\dhcp-client-x86_64-windows.exe   # must match SHA256SUMS of the release
Unblock-File .\dhcp-client-x86_64-windows.exe
```

### Linux

```bash
curl -LO https://github.com/oriolrius/dhcp_client/releases/latest/download/dhcp-client-x86_64-linux
curl -LO https://github.com/oriolrius/dhcp_client/releases/latest/download/SHA256SUMS
sha256sum -c SHA256SUMS --ignore-missing
chmod +x dhcp-client-x86_64-linux
sudo install dhcp-client-x86_64-linux /usr/local/bin/dhcp-client
```

It is a static musl binary: it runs on any x86_64 distro.

### Build it yourself

```bash
cargo build --release
```

## Use

### Windows

- In a terminal: `dhcp-client`. It probes **every active network interface**.
  Add `--bind 192.168.1.50` to probe only one interface.
- **Double-click** the `.exe` (direct download): the same probe, and the window waits for
  Enter before it closes.
- First run: the **Windows Firewall** asks whether the program may receive network
  traffic. Click **Allow**: it needs this to receive the DHCP offers.

> [!NOTE]
> The `.exe` has version and publisher details, a manifest with no admin request, and no
> packer. Microsoft Defender scans it as clean. On Windows 11 with **Smart App Control**
> on, Windows blocks unsigned programs from any source, winget included: use the
> **Microsoft Store** version, which Microsoft signs.

### Linux

```bash
# Port 68 needs root. Pick the interface (default: the interface of the default route).
sudo dhcp-client --iface eth0
```

### Output

```text
dhcp-client 1.0.0 · DHCPDISCOVER xid=0x0c442f46 chaddr=e2:7a:3d:d1:d7:4d
  sent 302 bytes via interface eth0
  listening 10.0 s ...

#1 DHCPOFFER from 192.168.10.1:67 on interface eth0 after 251.4 ms
  offered-ip       192.168.10.203
  next-server      192.168.10.1
  options:
     53  message-type         DHCPOFFER
     54  server-id            192.168.10.1
     51  lease-time           86400 s (1d 00:00:00)
     67  bootfile-name        http://netboot.example.com/menu.ipxe
      1  subnet-mask          255.255.255.0
     15  domain-name          example.lan
     42  ntp-server           192.168.20.8
      6  dns-server           192.168.20.27
      3  router               192.168.10.1

summary: 1 offer(s) from 1 server(s): 192.168.10.1
```

| Option | What it does |
|---|---|
| `-i, --iface <NAME>` | Linux: send and listen on this interface |
| `-b, --bind <IPV4>` | Probe only the interface with this IPv4 (default on Windows: all interfaces) |
| `-t, --timeout <SECS>` | How long to listen (default 10) |
| `-m, --mac <MAC>` | Client MAC in the request (default: random) |
| `-r, --raw` | Also print a hex dump of each offer |
| `-v, --verbose` | Show ignored packets (other clients' traffic) |

Exit code: `0` at least one offer, `1` no offer, `2` error.

## Troubleshooting

- **No offer, but Wireshark/tcpdump shows one** → a host firewall drops broadcasts.
  Proxmox does this by default (`nosmurfs`). Run the probe from a VM or a network namespace.
- **Linux, interface with no IP address**: strict reverse-path filtering drops the offer.
  Set `sysctl -w net.ipv4.conf.all.rp_filter=0 net.ipv4.conf.<iface>.rp_filter=0` for the test.
- **Some servers reply by unicast** to the client MAC and ignore the broadcast flag.
  Retry with `--mac <MAC of your network card>`.
- **WSL2** does not reach the LAN at layer 2 (NAT, mirrored or `consomme` mode):
  run the Windows `.exe` instead.
- **Windows: no offer at all** → you clicked *Cancel* in the firewall prompt. Allow
  `dhcp-client` in *Windows Security → Firewall → Allow an app through firewall*.

## Tested

On a real LAN with real captures, Linux and Windows, two networks and a VLAN:
see [`captures/`](captures/).

## ⚠️ Heads-up

This sends **real broadcast packets** on your network. Use it on networks you own
or are allowed to test.

## License

[Apache-2.0](LICENSE)

## Author

Made by [Oriol Rius](https://oriolrius.cat). Notes and write-ups at
[oriolrius.blog](https://oriolrius.blog).
