## v1.0.0 (2026-11-30)

**dhcp-client is now one small Rust binary for Linux and Windows, with zero dependencies.**

### ⚠️ Breaking changes

- The Python scripts (`dhcp_client_v2.py`, `dhcp_client_dry.py`) and the uv project are removed.
- The tool is now the `dhcp-client` binary, with new command-line options (see `--help`).

### Features

- **Zero dependencies**: Rust `std` only, no crates. Sockets use direct FFI to libc / Winsock.
- **Static binaries**: Linux x86_64 (musl, `static-pie`) and Windows x86_64 (static CRT; uses only DLLs that ship with Windows).
- **No packet driver**: a plain UDP socket. No libpcap, no Npcap, no admin rights on Windows.
- **Windows, ready to use**: double-click the `.exe`. It probes **every active IPv4 interface**, labels each offer with its interface, and waits for Enter before it closes the window.
- **Windows metadata**: icon, version and publisher details, manifest with `asInvoker` (no UAC prompt) and UTF-8.
- **Full DISCOVER**: broadcast flag, client identifier, and a parameter request list (option 55), so servers send all their options.
- **Decodes the options**: router, DNS, NTP, domain, lease/T1/T2, boot file / TFTP (PXE, iPXE), classless static routes (121/249), domain search (119), captive portal (114), WPAD (252), and more. Unknown options print as hex.
- **Rogue DHCP warning** when more than one server answers on the same interface.
- Options: `--iface`, `--bind`, `--timeout`, `--mac`, `--raw`, `--verbose`. Exit code `0` offer, `1` no offer, `2` error.
- It never sends `DHCPREQUEST`, so it never takes a lease.

### Tested on a real LAN

- Linux: LAN and VLAN 99, from an isolated network namespace with no IP (DISCOVER from `0.0.0.0`).
- Windows: Ethernet LAN and a WiFi network, with an independent capture by another host on the same LAN.
- Anonymized captures and logs in `captures/`.

### Known limits

- The Windows `.exe` has no code signature. SmartScreen can ask for confirmation on the first run (**More info → Run anyway**). Check the SHA256 against `SHA256SUMS`.
- Hosts with a firewall that drops broadcasts (for example Proxmox `nosmurfs`) do not receive the offers. Run the probe from a VM or a network namespace.
- Some servers ignore the broadcast flag and answer by unicast to the client MAC: use `--mac <MAC of your network card>`.
- WSL2 does not reach the LAN at layer 2: use the Windows `.exe`.
- Linux, interface with no IP address: strict `rp_filter` drops the offer; set it to 0 on that interface for the test.

## v0.2.0 (2026-11-26)

First public release on GitHub.

### Features

- `dhcp_client_v2.py`: starts the sniffer in a thread before it sends the Discover, so fast DHCP servers are not missed.
- `dhcp_client_dry.py`: the original send-then-sniff probe.
- Both scripts broadcast a `DHCPDISCOVER` and print every `DHCPOFFER` they get in 30 seconds.

### Docs

- New README: what the tool does, quick start with `uv`, the two scripts compared, example output, and a safety note.

### Build

- Commitizen manages versions (`pyproject.toml`, `v$version` tags, changelog on bump).
- Project description in `pyproject.toml`.
