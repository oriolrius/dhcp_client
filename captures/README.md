# Test captures

Real tests on my own LAN, 2026-11-26 and 2026-11-30. Open the `.pcap` files with Wireshark
or `tcpdump -nn -e -v -r <file>`.

The DHCP server under test is the LAN router `192.168.10.1` (MAC `02:00:00:00:00:01`). It also
serves VLAN 99 as `192.168.99.1`.

## ✅ Linux — static musl binary, real LAN

The Linux test runs on a Proxmox host (`p0`), inside an isolated network namespace with a `macvlan`
interface on the LAN bridge. It has no IP address, so the DISCOVER leaves from `0.0.0.0`,
exactly like a real DHCP client.

| File | What it shows |
|---|---|
| `p0-ns-vmbr0.txt` / `.pcap` | LAN `192.168.10.0/24`: DISCOVER `0.0.0.0:68 → 255.255.255.255:67`, OFFER from `192.168.10.1` after 251 ms (IP `192.168.10.203`, iPXE boot file, NTP, DNS, domain) |
| `p0-ns-vmbr0v99.txt` / `.pcap` | VLAN 99: OFFER from `192.168.99.1` after 288 ms (IP `192.168.99.163`) |

## ✅ Windows — static `.exe`, no admin, no Npcap

| File | What it shows |
|---|---|
| `windows-ethernet.txt`, `windows-ethernet-2.txt` | Program output on the Ethernet LAN: OFFER from `192.168.10.1` |
| `p0-sees-windows.pcap` | **Independent witness**: `p0` captures, on the same LAN, the DISCOVER of the Windows PC (MAC `02:00:00:00:00:47`, TTL 128, vendor class `dhcp-client/0.2.0`) and the router's OFFER for the same `chaddr` with `Your-IP 192.168.10.208`, the same IP that `windows-ethernet-2.txt` prints |
| `windows-wifi-realmac.txt` | Second network (WiFi of a solar inverter). This server ignores the broadcast flag and replies by unicast to the `chaddr` MAC, so it answers only with `--mac <real NIC MAC>` |

## ⚠️ Lessons learned (kept as evidence)

| File | What it shows |
|---|---|
| `p0-vmbr0.*`, `p0-vmbr0v99.*` | Run directly on the Proxmox host: the OFFER reaches the NIC (it is in the pcap), but the Proxmox firewall (`nosmurfs`: `meta pkttype broadcast goto log-drop-smurfs`) drops it before the socket. Not a program bug. |
| `wsl-not-valid/` | WSL2 in `consomme` networking mode does not reach the LAN at layer 2: a fake DHCP answers in 1 ms (source MAC `00:11:22:33:44:55`, offers the Windows host IP), and WSL sees nothing of the real LAN broadcast traffic. |
