# Microsoft Store listing — dhcp-client (9N18W1DNJX1S)

Language: English (United States)

## Description

dhcp-client shows you every DHCP server on your networks, and what each one offers.

It sends one DHCPDISCOVER on every active network interface and prints each DHCPOFFER it
receives, with all options decoded: offered IP address, router, DNS servers, NTP servers,
domain name, lease, renewal and rebinding times, PXE / iPXE boot file and TFTP server,
classless static routes, domain search list, captive portal, WPAD and more.

When more than one DHCP server answers on the same network, it shows a warning: a
second (rogue) DHCP server is a common cause of network problems.

It only asks and listens. It never sends DHCPREQUEST, so it never takes an IP address and
does not change your network configuration.

- One small program, no runtime, no packet driver (no Npcap), no admin rights.
- Use it from a terminal: type `dhcp-client` (options: `--help`).
- Or start it from the Start menu: it probes all interfaces and waits for Enter.
- Open source (Apache-2.0): https://github.com/oriolrius/dhcp_client

## What's new in this version

First Microsoft Store release (1.0.0).

## Product features (max 20, 200 chars each)

- Shows every DHCPOFFER on every active network interface
- Decodes all common DHCP options: router, DNS, NTP, domain, lease, PXE boot file, routes
- Warns when more than one DHCP server answers (rogue DHCP)
- Never takes a lease: only DHCPDISCOVER, no DHCPREQUEST
- No admin rights and no packet driver needed
- Command-line tool: type dhcp-client in any terminal

## Search terms (max 7)

dhcp, network, diagnostics, rogue dhcp, pxe, ip address, router

## Copyright and trademark info

Copyright (c) 2023-2026 Oriol Rius. Licensed under Apache-2.0.

## Screenshots

At least one, 1366x768 or larger: Windows Terminal with `dhcp-client` output
(anonymized addresses).

---

## Submission options → restricted capability justification (runFullTrust)

dhcp-client is a command-line network diagnostic tool (console subsystem, started through
an app execution alias). It is a classic Win32 executable that opens a UDP socket on
port 68 with SO_BROADCAST to send a DHCPDISCOVER and receive DHCPOFFER replies on every
local IPv4 interface (it enumerates them with GetIpAddrTable). This needs a full-trust
desktop process. It does not elevate, does not install services or drivers, and does not
change any system or network settings.

## Notes for certification

dhcp-client is a read-only DHCP diagnostic tool (open source:
https://github.com/oriolrius/dhcp_client).

How to test:
1. Open Windows Terminal (or cmd) and run: `dhcp-client --version` → prints the version.
2. Run: `dhcp-client` → it sends one DHCPDISCOVER on each active IPv4 interface and lists
   the DHCPOFFER replies for 10 seconds. On a network with a DHCP server you see the offer
   (offered IP, router, DNS...). Exit code 0 = offer received, 1 = no offer.
3. The Start menu tile runs the same probe and waits for Enter before it closes.

On the first run, Windows Firewall can ask to allow inbound network traffic: the program
needs it to receive the DHCP replies (UDP port 68).

The tool never sends DHCPREQUEST, so it never obtains a lease and never changes the
network configuration. It sends no data to the developer or to any Internet service. It
collects no personal information.
