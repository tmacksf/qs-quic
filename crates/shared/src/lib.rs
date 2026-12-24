//! Shared things

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, SocketAddrV6};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Address {
    V4(SocketAddrV4),
    V6(SocketAddrV6),
}

impl Address {
    pub fn new_v4(a: &[u8; 4], port: u16) -> Self {
        Self::V4(SocketAddrV4::new(
            Ipv4Addr::new(a[0], a[0], a[0], a[0]),
            port,
        ))
    }

    pub fn new_v6(_address: &str, _port: u16) -> Self {
        todo!()
    }

    pub fn to_socket_addrs_v4(&self) -> SocketAddr {
        match self {
            Address::V4(v4) => SocketAddr::V4(*v4),
            Address::V6(v6) => SocketAddr::V6(*v6),
        }
    }
}
