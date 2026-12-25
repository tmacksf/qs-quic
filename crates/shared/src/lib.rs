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

// 1 bit, header form
// 1 bit, fixed bit
//
// Long:
// 2 bits: long type
// 4 bits: Type specific bits
// 32 bits: Version id
// 8 bits: DCID len
// 0-160 bits: DCID
// 8 bits: SCID len
// 0-160 buts: SCID

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LongType {
    Initial,
    ZeroRtt,
    Handshake,
    Retry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderLong {
    pub long_type: LongType,
    // todo: type specific stuff
    pub version_id: u32,
    // scid len
    pub scid_len: u8,
    // dcid
    pub scid: [u8; 20],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderShort {
    pub spin: bool,
    pub key: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    // shared fields
    // dcid len
    pub dcid_len: u8,
    /// dcid
    pub dcid: [u8; 20],
    ///

    /// long or short
    head: Head,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Head {
    Long(HeaderLong),
    Short(HeaderShort),
}
