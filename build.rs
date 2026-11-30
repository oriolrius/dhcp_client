//! Windows only: embed the icon, the application manifest (asInvoker, UTF-8) and the
//! VERSIONINFO (publisher, description, version) into the .exe. No crates: it calls
//! `windres` (MinGW binutils or llvm-windres). Set WINDRES to choose the tool.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=windows/dhcp-client.ico");
    println!("cargo:rerun-if-env-changed=WINDRES");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let desc = env::var("CARGO_PKG_DESCRIPTION").unwrap_or_default();
    let repo = env::var("CARGO_PKG_REPOSITORY").unwrap_or_default();
    let nums: Vec<u16> = version
        .split(['.', '-', '+'])
        .take(3)
        .map(|p| p.parse().unwrap_or(0))
        .collect();
    let (a, b, c) = (nums[0], nums[1], nums[2]);
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "amd64",
        Ok("aarch64") => "arm64",
        Ok("x86") => "x86",
        _ => "*",
    };

    let manifest = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="oriolrius.dhcp-client" version="{a}.{b}.{c}.0" processorArchitecture="{arch}"/>
  <description>dhcp-client</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
    </windowsSettings>
  </application>
</assembly>
"#
    );
    let manifest_path = out.join("dhcp-client.manifest");
    fs::write(&manifest_path, manifest).unwrap();

    let path = |p: &PathBuf| p.display().to_string().replace('\\', "/");
    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{icon}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {a},{b},{c},0
PRODUCTVERSION {a},{b},{c},0
FILEFLAGSMASK 0x3f
FILEFLAGS 0x0
FILEOS 0x40004
FILETYPE 0x1
FILESUBTYPE 0x0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Oriol Rius"
      VALUE "FileDescription", "{desc}"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "dhcp-client"
      VALUE "LegalCopyright", "Copyright (c) 2023-2026 Oriol Rius"
      VALUE "OriginalFilename", "dhcp-client.exe"
      VALUE "ProductName", "dhcp-client"
      VALUE "ProductVersion", "{version}"
      VALUE "Comments", "{repo}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = path(&root.join("windows").join("dhcp-client.ico")),
        manifest = path(&manifest_path),
        desc = desc.replace('"', "'"),
    );
    let rc_path = out.join("dhcp-client.rc");
    fs::write(&rc_path, rc).unwrap();

    // MSVC links .res files; GNU ld wants a COFF object.
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let (fmt, obj) = if msvc {
        ("res", out.join("dhcp-client.res"))
    } else {
        ("coff", out.join("dhcp-client-res.o"))
    };
    let tools: Vec<String> = match env::var("WINDRES") {
        Ok(t) => vec![t],
        Err(_) => ["x86_64-w64-mingw32-windres", "llvm-windres", "windres"]
            .map(String::from)
            .to_vec(),
    };
    for tool in &tools {
        let status = Command::new(tool)
            .arg("-i")
            .arg(&rc_path)
            .args(["-O", fmt, "-o"])
            .arg(&obj)
            .status();
        match status {
            Ok(s) if s.success() => {
                println!("cargo:rustc-link-arg-bins={}", obj.display());
                return;
            }
            Ok(s) => println!("cargo:warning={tool} failed ({s})"),
            Err(_) => continue,
        }
    }
    println!(
        "cargo:warning=no windres found: the .exe has no icon, manifest or version info \
         (install MinGW binutils or llvm, or set WINDRES)"
    );
}
