> [!WARNING]
> **Draft, not in force.** dhcp-client is not signed by SignPath yet. This text is published
> (copied to the repo root and linked from the README) only after SignPath Foundation
> approves the project.

# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io),
certificate by [SignPath Foundation](https://signpath.org).

## Team roles

- Committers and reviewers: [Oriol Rius (@oriolrius)](https://github.com/oriolrius)
- Approvers: [Oriol Rius (@oriolrius)](https://github.com/oriolrius)

Every signed release is built from this repository by the GitHub Actions workflow
[`release.yml`](.github/workflows/release.yml) and is approved manually before signing.

## Privacy policy

This program will not transfer any information to other networked systems unless
specifically requested by the user or the person installing or operating it. See
[PRIVACY.md](PRIVACY.md): running dhcp-client sends one DHCPDISCOVER on the local network
and shows the replies; nothing else is sent or stored.
