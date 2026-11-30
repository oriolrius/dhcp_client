# winget manifests

Package: **`OriolRius.DhcpClient`** (portable, x64). Schema: `ManifestVersion 1.28.0`.

The folder `manifests/` has the same layout as
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs), so a version folder copies
over without changes.

## Check a manifest (Windows)

```powershell
winget validate --manifest .\manifests\o\OriolRius\DhcpClient\1.0.0
```

## Submit a new version

1. Make the release on GitHub (with `dhcp-client-x86_64-windows.exe`).
2. Copy the last version folder and change `PackageVersion`, `InstallerUrl`,
   `InstallerSha256` (upper case, from `SHA256SUMS`), `ReleaseDate` and `ReleaseNotesUrl`.
   Or let a tool do it: `wingetcreate update OriolRius.DhcpClient -v <ver> -u <url> --submit`
   (or `komac update`).
3. Run `winget validate`.
4. Open a PR to `microsoft/winget-pkgs` with the folder under
   `manifests/o/OriolRius/DhcpClient/<version>/`.

## Note for the winget-pkgs validation

With no arguments, `dhcp-client` sends a DHCP probe and returns exit code `1` when no
server answers (as in a sandbox). For the executable check, use **`dhcp-client --version`**
(exit code `0`).
