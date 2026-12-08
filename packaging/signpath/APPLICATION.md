# SignPath Foundation application — draft (not sent)

Apply at: https://signpath.org/apply (the project owner fills and sends the form).
Terms checked 2026-12-08: https://signpath.org/terms

## Project

- **Name**: dhcp-client
- **Repository**: https://github.com/oriolrius/dhcp_client
- **Home / download page**: https://github.com/oriolrius/dhcp_client (README) and
  https://github.com/oriolrius/dhcp_client/releases
- **License**: Apache-2.0 (OSI-approved), all components. No dual licensing.
- **Dependencies**: none (Rust standard library only, no crates). Only Windows system DLLs.
- **Released**: yes — v1.0.0 (2026-11-30) on GitHub; also on the Microsoft Store
  (https://apps.microsoft.com/detail/9N18W1DNJX1S) and submitted to winget.
- **Maintained**: yes, active.
- **Artifacts to sign**: `dhcp-client-x86_64-windows.exe` (single portable console exe).
- **Build**: GitHub Actions workflow `.github/workflows/release.yml`, from source, on tags
  `v*`; build provenance attested with `actions/attest-build-provenance`.
- **File metadata** (VERSIONINFO, set by `build.rs`): ProductName `dhcp-client`,
  ProductVersion = the release version (same for every file of a build).

## What the program does

dhcp-client is a read-only network diagnostic tool. It sends one DHCPDISCOVER on each
active IPv4 interface and prints the DHCPOFFER replies of the DHCP servers on the local
network, with the options decoded (offered IP, router, DNS, NTP, PXE boot file...). It
never sends DHCPREQUEST, so it never takes a lease and never changes the system or network
configuration. It sends no data to any Internet service and collects no data.

### About the "No hacking tools" clause

dhcp-client does not scan for, identify or exploit vulnerabilities, and it does not bypass
security measures. It shows the normal answers of DHCP servers to a standard DHCP request,
like the DHCP client of the operating system does. When two different DHCP servers answer
on the same network it prints a warning: this points to a real misconfiguration (an
"actual" problem, explicitly allowed by the clause), not to an exploitable vulnerability.

## Team and roles

Single-maintainer project:

- **Committers / authors**: Oriol Rius (@oriolrius)
- **Reviewers**: Oriol Rius (@oriolrius) — external pull requests are reviewed before merge.
- **Approvers** (signing requests): Oriol Rius (@oriolrius)

MFA: enabled on GitHub and to be enabled on SignPath (required).

## Privacy

https://github.com/oriolrius/dhcp_client/blob/main/PRIVACY.md — the program transfers no
information to other networked systems except the DHCPDISCOVER that the user asks for by
running it.
