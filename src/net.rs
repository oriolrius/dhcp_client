//! UDP socket on port 68 with SO_REUSEADDR + SO_BROADCAST, via direct FFI
//! (libc on Linux, ws2_32 on Windows). std cannot set options before bind.

use std::io;
use std::net::{Ipv4Addr, UdpSocket};

#[repr(C)]
#[allow(non_camel_case_types)]
struct sockaddr_in {
    sin_family: u16,
    sin_port: u16,
    sin_addr: u32,
    sin_zero: [u8; 8],
}

fn sockaddr(ip: Ipv4Addr, port: u16) -> sockaddr_in {
    sockaddr_in {
        sin_family: 2, // AF_INET
        sin_port: port.to_be(),
        sin_addr: u32::from_ne_bytes(ip.octets()),
        sin_zero: [0; 8],
    }
}

/// Open a broadcast UDP socket on `bind:port`. On Linux, `iface` pins it to one device.
pub fn open(bind: Ipv4Addr, port: u16, iface: Option<&str>) -> io::Result<UdpSocket> {
    sys::open(bind, port, iface)
}

/// Windows: the IPv4 of every connected interface (no loopback, no APIPA).
/// Other systems: empty (the kernel picks the interface of the default route).
pub fn local_ipv4s() -> io::Result<Vec<Ipv4Addr>> {
    #[cfg(windows)]
    {
        win_extra::local_ipv4s()
    }
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
}

/// True when the program owns its console window (Windows: started from Explorer).
pub fn own_console() -> bool {
    #[cfg(windows)]
    {
        win_extra::own_console()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(windows)]
mod win_extra {
    use std::io;
    use std::net::Ipv4Addr;

    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
    const MIB_IPADDR_DISCONNECTED: u32 = 0x0008;
    const MIB_IPADDR_DELETED: u32 = 0x0040;
    const MIB_IPADDR_TRANSIENT: u32 = 0x0080;
    const ROW_WORDS: usize = 6; // MIB_IPADDRROW: 5 x DWORD + 2 x WORD

    #[link(name = "iphlpapi")]
    unsafe extern "system" {
        fn GetIpAddrTable(table: *mut u32, size: *mut u32, order: i32) -> u32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
    }

    pub fn local_ipv4s() -> io::Result<Vec<Ipv4Addr>> {
        let mut size: u32 = 0;
        let r = unsafe { GetIpAddrTable(std::ptr::null_mut(), &mut size, 1) };
        if r != ERROR_INSUFFICIENT_BUFFER && r != 0 {
            return Err(io::Error::from_raw_os_error(r as i32));
        }
        let mut buf = vec![0u32; (size as usize).div_ceil(4) + 1];
        let r = unsafe { GetIpAddrTable(buf.as_mut_ptr(), &mut size, 1) };
        if r != 0 {
            return Err(io::Error::from_raw_os_error(r as i32));
        }
        let n = buf[0] as usize;
        let mut out = Vec::new();
        for row in buf[1..].as_chunks::<ROW_WORDS>().0.iter().take(n) {
            let ip = Ipv4Addr::from(row[0].to_ne_bytes());
            let kind = row[5] >> 16; // wType is the high WORD of the last DWORD
            let skip = MIB_IPADDR_DISCONNECTED | MIB_IPADDR_DELETED | MIB_IPADDR_TRANSIENT;
            if ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() || kind & skip != 0 {
                continue;
            }
            if !out.contains(&ip) {
                out.push(ip);
            }
        }
        Ok(out)
    }

    pub fn own_console() -> bool {
        let mut ids = [0u32; 4];
        unsafe { GetConsoleProcessList(ids.as_mut_ptr(), ids.len() as u32) == 1 }
    }
}

#[cfg(target_os = "linux")]
mod sys {
    use super::*;
    use std::os::fd::FromRawFd;
    use std::os::raw::{c_int, c_void};

    const AF_INET: c_int = 2;
    #[cfg(not(any(target_arch = "mips", target_arch = "mips64")))]
    const SOCK_DGRAM: c_int = 2;
    #[cfg(any(target_arch = "mips", target_arch = "mips64"))]
    const SOCK_DGRAM: c_int = 1;
    const SOCK_CLOEXEC: c_int = 0o2000000;
    const SOL_SOCKET: c_int = 1;
    const SO_REUSEADDR: c_int = 2;
    const SO_BROADCAST: c_int = 6;
    const SO_BINDTODEVICE: c_int = 25;

    unsafe extern "C" {
        fn socket(domain: c_int, ty: c_int, protocol: c_int) -> c_int;
        fn setsockopt(fd: c_int, level: c_int, name: c_int, val: *const c_void, len: u32) -> c_int;
        fn bind(fd: c_int, addr: *const sockaddr_in, len: u32) -> c_int;
        fn close(fd: c_int) -> c_int;
    }

    fn check(fd: c_int, r: c_int, what: &str) -> io::Result<()> {
        if r < 0 {
            let e = io::Error::last_os_error();
            unsafe { close(fd) };
            return Err(io::Error::new(e.kind(), format!("{what}: {e}")));
        }
        Ok(())
    }

    pub fn open(bind_ip: Ipv4Addr, port: u16, iface: Option<&str>) -> io::Result<UdpSocket> {
        unsafe {
            let fd = socket(AF_INET, SOCK_DGRAM | SOCK_CLOEXEC, 0);
            if fd < 0 {
                return Err(io::Error::last_os_error());
            }
            let one: c_int = 1;
            let p = &one as *const c_int as *const c_void;
            let n = size_of::<c_int>() as u32;
            check(
                fd,
                setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, p, n),
                "SO_REUSEADDR",
            )?;
            check(
                fd,
                setsockopt(fd, SOL_SOCKET, SO_BROADCAST, p, n),
                "SO_BROADCAST",
            )?;
            if let Some(name) = iface {
                let mut buf = name.as_bytes().to_vec();
                buf.push(0);
                let r = setsockopt(
                    fd,
                    SOL_SOCKET,
                    SO_BINDTODEVICE,
                    buf.as_ptr() as *const c_void,
                    buf.len() as u32,
                );
                check(fd, r, &format!("SO_BINDTODEVICE {name}"))?;
            }
            let sa = sockaddr(bind_ip, port);
            let r = bind(fd, &sa, size_of::<sockaddr_in>() as u32);
            check(fd, r, &format!("bind {bind_ip}:{port}"))?;
            Ok(UdpSocket::from_raw_fd(fd))
        }
    }
}

#[cfg(windows)]
mod sys {
    use super::*;
    use std::os::windows::io::FromRawSocket;

    type Socket = usize;
    const INVALID_SOCKET: Socket = !0;
    const AF_INET: i32 = 2;
    const SOCK_DGRAM: i32 = 2;
    const IPPROTO_UDP: i32 = 17;
    const SOL_SOCKET: i32 = 0xffff;
    const SO_REUSEADDR: i32 = 0x0004;
    const SO_BROADCAST: i32 = 0x0020;

    #[link(name = "ws2_32")]
    unsafe extern "system" {
        fn WSAStartup(version: u16, data: *mut u8) -> i32;
        fn WSAGetLastError() -> i32;
        fn socket(af: i32, ty: i32, protocol: i32) -> Socket;
        fn setsockopt(s: Socket, level: i32, name: i32, val: *const u8, len: i32) -> i32;
        fn bind(s: Socket, addr: *const sockaddr_in, len: i32) -> i32;
        fn closesocket(s: Socket) -> i32;
    }

    fn last() -> io::Error {
        io::Error::from_raw_os_error(unsafe { WSAGetLastError() })
    }

    fn check(s: Socket, r: i32, what: &str) -> io::Result<()> {
        if r != 0 {
            let e = last();
            unsafe { closesocket(s) };
            return Err(io::Error::new(e.kind(), format!("{what}: {e}")));
        }
        Ok(())
    }

    pub fn open(bind_ip: Ipv4Addr, port: u16, iface: Option<&str>) -> io::Result<UdpSocket> {
        if iface.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--iface is Linux only; on Windows use --bind <interface IPv4>",
            ));
        }
        unsafe {
            // WSADATA is ~408 bytes on x64; WSAStartup is ref-counted, so this is safe
            // even if std already started Winsock.
            let mut wsa = [0u64; 128];
            let r = WSAStartup(0x0202, wsa.as_mut_ptr() as *mut u8);
            if r != 0 {
                return Err(io::Error::from_raw_os_error(r));
            }
            let s = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
            if s == INVALID_SOCKET {
                return Err(last());
            }
            let one: i32 = 1;
            let p = &one as *const i32 as *const u8;
            check(
                s,
                setsockopt(s, SOL_SOCKET, SO_REUSEADDR, p, 4),
                "SO_REUSEADDR",
            )?;
            check(
                s,
                setsockopt(s, SOL_SOCKET, SO_BROADCAST, p, 4),
                "SO_BROADCAST",
            )?;
            let sa = sockaddr(bind_ip, port);
            let r = bind(s, &sa, size_of::<sockaddr_in>() as i32);
            check(s, r, &format!("bind {bind_ip}:{port}"))?;
            Ok(UdpSocket::from_raw_socket(s as u64))
        }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod sys {
    use super::*;

    pub fn open(bind_ip: Ipv4Addr, port: u16, iface: Option<&str>) -> io::Result<UdpSocket> {
        if iface.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "--iface is Linux only",
            ));
        }
        let s = UdpSocket::bind((bind_ip, port))?;
        s.set_broadcast(true)?;
        Ok(s)
    }
}
