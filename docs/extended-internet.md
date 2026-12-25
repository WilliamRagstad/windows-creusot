# Winsock, IP Helper and HTTP time contracts

`proof-internet` enables 70 additional free functions with 84 preconditions
and 104 postconditions. These specifications target the Microsoft
[Win32 projection at 0.101.0][projection]. They complement the
[existing Winsock calls](extended-com-network.md). They are assumptions in
a downstream proof. Checking their attachment requires no live network.

| Area | APIs | Guarantees |
| --- | ---: | --- |
| [Sockets](../specs/src/windows/Win32/Networking/WinSock/socket.rs) | 12 | Startup error values, call status, peer and leaf socket sentinels |
| [Transfers](../specs/src/windows/Win32/Networking/WinSock/transfer.rs) | 9 | Datagram length bounds, disconnect and provider byte-order status |
| [Events](../specs/src/windows/Win32/Networking/WinSock/events.rs) | 6 | Ready count bounds, event wait outcome and notification status |
| [Lookup](../specs/src/windows/Win32/Networking/WinSock/lookup.rs) | 6 | Enumeration counts and successful host-name termination |
| [Presentation](../specs/src/windows/Win32/Networking/WinSock/presentation.rs) | 8 | IPv4 and IPv6 text parsing, formatting and socket address conversions |
| [RTL parsers](../specs/src/windows/Win32/Networking/WinSock/parse.rs) | 10 | Ethernet, IPv4 and IPv6 status codes |
| [RTL formatters](../specs/src/windows/Win32/Networking/WinSock/format.rs) | 10 | Terminators in fixed-size buffers and status of extended formatters |
| [IP Helper](../specs/src/windows/Win32/NetworkManagement/IpHelper/interfaces.rs) | 6 | Prefix and mask errors, successful interface-name and alias termination |
| [WinHTTP](../specs/src/windows/Win32/Networking/WinHttp/winhttp.rs) and [WinINet](../specs/src/windows/Win32/Networking/WinInet/wininet.rs) | 3 | Successful HTTP date string termination |

## Reading the contracts

- [WSAStartup][startup] returns its own status. A successful call requires
  matching cleanup. The caller must track initialization, negotiated version
  and resource lifetimes. Success of [WSAJoinLeaf][join] on a nonblocking
  socket can describe a pending join. A successful join excludes `INVALID_SOCKET` for both the input and result.
- [WSAPoll][poll] counts entries with reported events. A negative timeout excludes a timeout result. [select][select]
  ignores its first argument on Windows. A call with no timeout can return
  readiness or failure. The raw pointer carries no verified upper bound on
  the capacity of a caller-defined descriptor set. [WSAWaitForMultipleEvents][wait] needs 1–64 live
  Winsock events, distinct when waiting for all. The contract separates finite timeouts and alertable
  completions from event indices and failure. It provides no progress guarantee.
- The [receive][recv] and [send][send] contracts admit partial transfers
  and failure. Receiving with no source-address output avoids promising
  initialization through a raw pointer. An error can coexist with modified
  output. Provider-specific [byte-order calls][order] constrain only status.
- [InetPton][pton] distinguishes valid presentation, invalid text and errors.
  [InetNtop][ntop] and [getnameinfo][name] provide termination facts on success.
  No contract vouches for DNS freshness or mandates a particular rendering of
  a numeric address. Basic [RTL parsers][parse] can leave a suffix. Their
  NTSTATUS results describe conversion only. [Extended parsing][extended]
  and [formatting][format] leave port, scope and output-pointer contents
  to a future memory model.
- [IPv4 prefix lengths][length] above 32 are outside the valid range.
  [Mask conversion][mask] may fail. [Interface names][interface] can change
  between calls. [WinHTTP][http] and [WinINet][inet] time formatting requires
  valid time input. The WinINet subset selects RFC 1123 and at least 30 bytes.

For every unsafe call, the client retains the obligations of the original
binding and provider. A non-null pointer alone establishes no allocation,
alignment, range, initialization or aliasing fact. The client must provide
valid arguments, including terminated strings, paired lengths, backing storage
for the selected address family, and event objects that stay valid through
the wait. The logical predicates do not model thread-local errors,
callbacks, queued data, addresses observed remotely or socket state transitions.

[projection]: https://github.com/microsoft/windows-rs/tree/ac9f713f12ba61f08ad93636c7b5d602988b8320/crates/libs/windows/src/Windows/Win32
[startup]: https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsastartup
[join]: https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsajoinleaf
[poll]: https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsapoll
[select]: https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-select
[wait]: https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsawaitformultipleevents
[recv]: https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-recvfrom
[send]: https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-sendto
[order]: https://learn.microsoft.com/windows/win32/api/winsock2/nf-winsock2-wsahtons
[pton]: https://learn.microsoft.com/windows/win32/api/ws2tcpip/nf-ws2tcpip-inet_pton
[ntop]: https://learn.microsoft.com/windows/win32/api/ws2tcpip/nf-ws2tcpip-inet_ntop
[name]: https://learn.microsoft.com/windows/win32/api/ws2tcpip/nf-ws2tcpip-getnameinfo
[parse]: https://learn.microsoft.com/windows/win32/api/ip2string/nf-ip2string-rtlipv4stringtoaddressa
[extended]: https://learn.microsoft.com/windows/win32/api/ip2string/nf-ip2string-rtlipv6stringtoaddressexa
[format]: https://learn.microsoft.com/windows/win32/api/ip2string/nf-ip2string-rtlipv6addresstostringexa
[length]: https://learn.microsoft.com/windows/win32/api/netioapi/nf-netioapi-convertlengthtoipv4mask
[mask]: https://learn.microsoft.com/windows/win32/api/netioapi/nf-netioapi-convertipv4masktolength
[interface]: https://learn.microsoft.com/windows/win32/api/netioapi/nf-netioapi-if_indextoname
[http]: https://learn.microsoft.com/windows/win32/api/winhttp/nf-winhttp-winhttptimefromsystemtime
[inet]: https://learn.microsoft.com/windows/win32/api/wininet/nf-wininet-internettimefromsystemtimea
