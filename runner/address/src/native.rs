//! Numeric literals, local storage and private event handles only.
use crate::model::spelling;
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Networking::WinSock::*;
use windows::core::{PCSTR, PCWSTR, PSTR, PWSTR};

type Calls = BTreeMap<&'static str, u64>;
macro_rules! call {
    ($counts:ident, $name:ident($($arg:expr),* $(,)?)) => {{
        let value = unsafe { $name($($arg),*) };
        *$counts.entry(concat!("windows::Win32::Networking::WinSock::",stringify!($name))).or_default() += 1;
        value
    }};
}

struct Started;
impl Drop for Started {
    fn drop(&mut self) {
        unsafe { WSACleanup() };
    }
}

struct Event(WSAEVENT);
impl Drop for Event {
    fn drop(&mut self) {
        // On unwinding, preserve the original failure.
        let result = unsafe { WSACloseEvent(self.0) };
        if !std::thread::panicking() {
            result.unwrap();
        }
    }
}

pub(super) fn exercise() -> Calls {
    let mut c = Calls::new();
    let mut data = WSADATA::default();
    assert_eq!(call!(c, WSAStartup(0x0202, &mut data)), 0);
    let started = Started;
    assert_eq!(data.wVersion, 0x0202);
    order(&mut c);
    events(&mut c);
    ethernet(&mut c);
    for value in [
        Ipv4Addr::UNSPECIFIED,
        Ipv4Addr::new(192, 0, 2, 1),
        Ipv4Addr::BROADCAST,
    ] {
        ipv4(&mut c, value);
        inet(&mut c, value.into());
    }
    for value in [
        Ipv6Addr::UNSPECIFIED,
        Ipv6Addr::LOCALHOST,
        Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0xabcd, 0xfffe),
    ] {
        ipv6(&mut c, value);
        inet(&mut c, value.into());
    }
    provider(&mut c);
    let result = call!(c, WSACleanup());
    std::mem::forget(started);
    assert_eq!(result, 0);
    c
}

fn events(c: &mut Calls) {
    // All waits are nonblocking, with distinct live manual-reset events.
    let first = Event(call!(c, WSACreateEvent()).unwrap());
    let last = Event(call!(c, WSACreateEvent()).unwrap());
    assert_ne!(first.0, WSA_INVALID_EVENT);
    assert_ne!(last.0, WSA_INVALID_EVENT);
    assert_ne!(first.0, last.0);
    let handles = [first.0, last.0].map(|event| HANDLE(event.0 as *mut _));
    let mut wait = |all| call!(c, WSAWaitForMultipleEvents(&handles, all, 0, false)).0;
    assert_eq!(wait(false), WSA_WAIT_TIMEOUT);
    unsafe { WSASetEvent(last.0) }.unwrap();
    assert_eq!(wait(false), 1);
    assert_eq!(wait(true), WSA_WAIT_TIMEOUT);
    unsafe { WSASetEvent(first.0) }.unwrap();
    assert_eq!(wait(true), 0);
    unsafe { WSAResetEvent(last.0) }.unwrap();
    assert_eq!(wait(false), 0);
    unsafe { WSAResetEvent(first.0) }.unwrap();
    assert_eq!(wait(false), WSA_WAIT_TIMEOUT);
}

fn order(c: &mut Calls) {
    for n in 0..=u16::MAX {
        assert_eq!(call!(c, htons(n)), n.swap_bytes());
        assert_eq!(call!(c, ntohs(n)), n.swap_bytes());
        let v = u32::from(n);
        for x in [v, v << 16, (v << 16) | (!v & 65535)] {
            assert_eq!(call!(c, htonl(x)), x.swap_bytes());
            assert_eq!(call!(c, ntohl(x)), x.swap_bytes());
        }
    }
}

fn ethernet(c: &mut Calls) {
    for octets in [[0; 6], [0xff; 6], [2, 0xfe, 1, 0x10, 0x72, 0xaf]] {
        let mac = DL_EUI48 { Byte: octets };
        let mut a = [0xff; 18];
        let mut w = [0xffff; 18];
        let end = call!(c, RtlEthernetAddressToStringA(&mac, &mut a));
        let end_w = call!(c, RtlEthernetAddressToStringW(&mac, &mut w));
        let text = spelling(&a, &w);
        assert_eq!(
            text.to_ascii_uppercase(),
            octets.map(|x| format!("{x:02X}")).join("-")
        );
        assert_eq!(end.0, a.as_mut_ptr().wrapping_add(text.len()));
        assert_eq!(end_w.0, w.as_mut_ptr().wrapping_add(text.len()));
        let mut parsed = DL_EUI48::default();
        let mut parsed_w = DL_EUI48::default();
        let (mut stop, mut stop_w) = (PCSTR::null(), PCWSTR::null());
        assert_eq!(
            call!(
                c,
                RtlEthernetStringToAddressA(PCSTR(a.as_ptr()), &mut stop, &mut parsed)
            ),
            0
        );
        assert_eq!(
            call!(
                c,
                RtlEthernetStringToAddressW(PCWSTR(w.as_ptr()), &mut stop_w, &mut parsed_w)
            ),
            0
        );
        assert_eq!(stop.0, end.0);
        assert_eq!(stop_w.0, end_w.0);
        assert_eq!(unsafe { parsed.Byte }, octets);
        assert_eq!(unsafe { parsed_w.Byte }, octets);
    }
}

fn ipv4(c: &mut Calls, ip: Ipv4Addr) {
    let raw = u32::from_ne_bytes(ip.octets());
    let addr = IN_ADDR {
        S_un: IN_ADDR_0 { S_addr: raw },
    };
    let mut a = [0xff; 16];
    let mut w = [0xffff; 16];
    let end = call!(c, RtlIpv4AddressToStringA(&addr, &mut a));
    let end_w = call!(c, RtlIpv4AddressToStringW(&addr, &mut w));
    let text = spelling(&a, &w);
    assert_eq!(text, ip.to_string());
    assert_eq!(end.0, a.as_mut_ptr().wrapping_add(text.len()));
    assert_eq!(end_w.0, w.as_mut_ptr().wrapping_add(text.len()));
    for strict in [0, 1] {
        let (mut stop, mut stop_w) = (PCSTR::null(), PCWSTR::null());
        let (mut x, mut y) = (IN_ADDR::default(), IN_ADDR::default());
        assert_eq!(
            call!(
                c,
                RtlIpv4StringToAddressA(PCSTR(a.as_ptr()), strict, &mut stop, &mut x)
            ),
            0
        );
        assert_eq!(
            call!(
                c,
                RtlIpv4StringToAddressW(PCWSTR(w.as_ptr()), strict, &mut stop_w, &mut y)
            ),
            0
        );
        assert_eq!(stop.0, end.0);
        assert_eq!(stop_w.0, end_w.0);
        assert_eq!(unsafe { (x.S_un.S_addr, y.S_un.S_addr) }, (raw, raw));
    }
    for port in [1u16, 443, 65535] {
        let mut a = [0xff; 32];
        let mut w = [0xffff; 32];
        let (mut n, mut m) = (32, 32);
        assert_eq!(
            call!(
                c,
                RtlIpv4AddressToStringExA(&addr, port.to_be(), PSTR(a.as_mut_ptr()), &mut n)
            ),
            0
        );
        assert_eq!(
            call!(
                c,
                RtlIpv4AddressToStringExW(&addr, port.to_be(), PWSTR(w.as_mut_ptr()), &mut m)
            ),
            0
        );
        assert_eq!(spelling(&a, &w), format!("{ip}:{port}"));
        let (mut p, mut q) = (0, 0);
        let (mut x, mut y) = (IN_ADDR::default(), IN_ADDR::default());
        assert_eq!(
            call!(
                c,
                RtlIpv4StringToAddressExA(PCSTR(a.as_ptr()), 1, &mut x, &mut p)
            ),
            0
        );
        assert_eq!(
            call!(
                c,
                RtlIpv4StringToAddressExW(PCWSTR(w.as_ptr()), 1, &mut y, &mut q)
            ),
            0
        );
        assert_eq!((p, q), (port.to_be(), port.to_be()));
        assert_eq!(unsafe { (x.S_un.S_addr, y.S_un.S_addr) }, (raw, raw));
    }
}

fn ipv6(c: &mut Calls, ip: Ipv6Addr) {
    let raw = ip.octets();
    let addr = IN6_ADDR {
        u: IN6_ADDR_0 { Byte: raw },
    };
    let mut a = [0xff; 46];
    let mut w = [0xffff; 46];
    let end = call!(c, RtlIpv6AddressToStringA(&addr, &mut a));
    let end_w = call!(c, RtlIpv6AddressToStringW(&addr, &mut w));
    let text = spelling(&a, &w);
    assert_eq!(text.parse::<Ipv6Addr>().unwrap(), ip);
    assert_eq!(end.0, a.as_mut_ptr().wrapping_add(text.len()));
    assert_eq!(end_w.0, w.as_mut_ptr().wrapping_add(text.len()));
    let (mut stop, mut stop_w) = (PCSTR::null(), PCWSTR::null());
    let (mut x, mut y) = (IN6_ADDR::default(), IN6_ADDR::default());
    assert_eq!(
        call!(
            c,
            RtlIpv6StringToAddressA(PCSTR(a.as_ptr()), &mut stop, &mut x)
        ),
        0
    );
    assert_eq!(
        call!(
            c,
            RtlIpv6StringToAddressW(PCWSTR(w.as_ptr()), &mut stop_w, &mut y)
        ),
        0
    );
    assert_eq!(stop.0, end.0);
    assert_eq!(stop_w.0, end_w.0);
    assert_eq!(unsafe { (x.u.Byte, y.u.Byte) }, (raw, raw));
    for port in [1u16, 443, 65535] {
        let mut a = [0xff; 64];
        let mut w = [0xffff; 64];
        let (mut n, mut m) = (64, 64);
        assert_eq!(
            call!(
                c,
                RtlIpv6AddressToStringExA(&addr, 0, port.to_be(), PSTR(a.as_mut_ptr()), &mut n)
            ),
            0
        );
        assert_eq!(
            call!(
                c,
                RtlIpv6AddressToStringExW(&addr, 0, port.to_be(), PWSTR(w.as_mut_ptr()), &mut m)
            ),
            0
        );
        assert_eq!(
            spelling(&a, &w).parse::<SocketAddr>().unwrap(),
            SocketAddr::new(ip.into(), port)
        );
        let (mut p, mut q) = (0, 0);
        let (mut s, mut t) = (0, 0);
        let (mut x, mut y) = (IN6_ADDR::default(), IN6_ADDR::default());
        assert_eq!(
            call!(
                c,
                RtlIpv6StringToAddressExA(PCSTR(a.as_ptr()), &mut x, &mut s, &mut p)
            ),
            0
        );
        assert_eq!(
            call!(
                c,
                RtlIpv6StringToAddressExW(PCWSTR(w.as_ptr()), &mut y, &mut t, &mut q)
            ),
            0
        );
        assert_eq!((s, t), (0, 0));
        assert_eq!((p, q), (port.to_be(), port.to_be()));
        assert_eq!(unsafe { (x.u.Byte, y.u.Byte) }, (raw, raw));
    }
}

fn inet(c: &mut Calls, ip: IpAddr) {
    // At least the required size and alignment of either address type.
    #[repr(C, align(16))]
    struct Aligned([u8; 16]);
    let (family, raw) = match ip {
        IpAddr::V4(v) => {
            let mut raw = [0; 16];
            raw[..4].copy_from_slice(&v.octets());
            (AF_INET.0 as i32, raw)
        }
        IpAddr::V6(v) => (AF_INET6.0 as i32, v.octets()),
    };
    let addr = Aligned(raw);
    let src = addr.0.as_ptr().cast();
    let mut a = [0xff; 64];
    let mut w = [0xffff; 64];
    let pa = call!(c, inet_ntop(family, src, &mut a));
    let pw = call!(c, InetNtopW(family, src, &mut w));
    assert_eq!(pa.0, a.as_ptr());
    assert_eq!(pw.0, w.as_ptr());
    assert_eq!(spelling(&a, &w).parse::<IpAddr>().unwrap(), ip);
    let mut x = Aligned([0; 16]);
    let mut y = Aligned([0; 16]);
    assert_eq!(call!(c, inet_pton(family, pa, x.0.as_mut_ptr().cast())), 1);
    assert_eq!(call!(c, InetPtonW(family, pw, y.0.as_mut_ptr().cast())), 1);
    assert_eq!((x.0, y.0), (raw, raw));
    let invalid = [b'?' as u16, 0];
    assert_eq!(
        call!(
            c,
            inet_pton(family, PCSTR(c"?".as_ptr().cast()), x.0.as_mut_ptr().cast())
        ),
        0
    );
    assert_eq!(
        call!(
            c,
            InetPtonW(family, PCWSTR(invalid.as_ptr()), y.0.as_mut_ptr().cast())
        ),
        0
    );
}

fn provider(c: &mut Calls) {
    // A numeric documentation address and a numeric port. No host names,
    // service names, sockets, name resolution or queries of machine state.
    let raw = u32::from_ne_bytes([192, 0, 2, 1]);
    let family = AF_INET.0 as i32;
    for port in [1u16, 443, 65535] {
        let src = SOCKADDR_IN {
            sin_family: AF_INET,
            sin_port: port.to_be(),
            sin_addr: IN_ADDR {
                S_un: IN_ADDR_0 { S_addr: raw },
            },
            ..Default::default()
        };
        let addr = (&raw const src).cast();
        let size = size_of::<SOCKADDR_IN>() as u32;
        let mut a = [0xff; 64];
        let mut w = [0xffff; 64];
        let (mut n, mut m) = (64, 64);
        assert_eq!(
            call!(
                c,
                WSAAddressToStringA(addr, size, None, PSTR(a.as_mut_ptr()), &mut n)
            ),
            0
        );
        assert_eq!(
            call!(
                c,
                WSAAddressToStringW(addr, size, None, PWSTR(w.as_mut_ptr()), &mut m)
            ),
            0
        );
        assert_eq!(spelling(&a, &w), format!("192.0.2.1:{port}"));
        let (mut x, mut y) = (SOCKADDR_IN::default(), SOCKADDR_IN::default());
        let (mut nx, mut ny) = (size as i32, size as i32);
        assert_eq!(
            call!(
                c,
                WSAStringToAddressA(
                    PCSTR(a.as_mut_ptr()),
                    family,
                    None,
                    (&raw mut x).cast(),
                    &mut nx
                )
            ),
            0
        );
        assert_eq!(
            call!(
                c,
                WSAStringToAddressW(
                    PCWSTR(w.as_mut_ptr()),
                    family,
                    None,
                    (&raw mut y).cast(),
                    &mut ny
                )
            ),
            0
        );
        for out in [x, y] {
            assert_eq!(out.sin_family, AF_INET);
            assert_eq!(out.sin_port, port.to_be());
            assert_eq!(unsafe { out.sin_addr.S_un.S_addr }, raw);
        }
    }
}
