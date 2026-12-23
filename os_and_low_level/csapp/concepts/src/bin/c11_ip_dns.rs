use std::net::{Ipv4Addr, ToSocketAddrs};

/// Dotted-decimal to a host-order u32 (like inet_pton plus ntohl).
fn parse_ipv4(s: &str) -> Option<u32> {
    let mut parts = s.split('.');
    let mut ip = 0u32;
    for _ in 0..4 {
        let octet: u8 = parts.next()?.parse().ok()?;
        ip = (ip << 8) | u32::from(octet);
    }
    parts.next().is_none().then_some(ip)
}

fn parse_ipv4_std(s: &str) -> Option<u32> {
    s.parse::<Ipv4Addr>().ok().map(u32::from)
}

fn main() {
    let ip = parse_ipv4("128.2.194.242").unwrap();
    println!("host order = {ip:#x}");
    assert_eq!(Some(ip), parse_ipv4_std("128.2.194.242"));
    // Network byte order is big-endian, which is the same as to_be_bytes.
    println!("wire bytes = {:?}", ip.to_be_bytes());

    // to_socket_addrs wraps getaddrinfo. It can return both IPv4 and IPv6.
    for addr in "localhost:80".to_socket_addrs().unwrap() {
        println!("localhost:80 -> {addr}");
    }
}
