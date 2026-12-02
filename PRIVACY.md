# Privacy policy — dhcp-client

Last updated: 2026-12-02

dhcp-client is a network diagnostic tool made by Oriol Rius. This policy applies to all
versions of dhcp-client, including the Microsoft Store app and the GitHub releases.

## What the app does on your network

When you run it, dhcp-client sends one DHCPDISCOVER message on each active network
interface of your computer and shows the DHCPOFFER replies of the DHCP servers on your
local network. The DHCPDISCOVER contains a random client hardware address (MAC) made up
by the app (or the one you give with `--mac`), a random transaction number, and the
list of DHCP options it asks for. These messages stay on your local network.

## Data we collect

None. dhcp-client:

- does not collect, store or send personal information;
- does not send any data to the developer or to any Internet service;
- has no telemetry, analytics, advertising or crash reporting;
- does not create accounts and does not save files.

The DHCP replies are only shown on your screen and are not saved.

## Third parties

dhcp-client does not share data with third parties. The DHCP servers on your network
receive the DHCPDISCOVER message as described above, as with any DHCP client.

## Changes and contact

Changes to this policy are published in this file, in the public repository
https://github.com/oriolrius/dhcp_client. Questions: open an issue at
https://github.com/oriolrius/dhcp_client/issues.
