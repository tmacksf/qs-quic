//! A udp stream doing synchronous connection
//! Start a single connection on a new thread
//! to get channels that messages can be
//! written through

use std::io;
use std::net::{SocketAddr, SocketAddrV4, UdpSocket};
use std::str::FromStr;

use shared::Address;

pub const MAX_BUF_SIZE: usize = 66_000;

pub struct ConnectionConfig {
    /// unconnected address to bind to
    address: Address,
    /// connected address to reach out to
    connected_address: Option<Address>,
}

impl ConnectionConfig {
    pub fn new(address: Address, connected_address: Option<Address>) -> Self {
        Self {
            address,
            connected_address,
        }
    }
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        ConnectionConfig::new(
            Address::V4(SocketAddrV4::from_str("0.0.0.0:8080").unwrap()),
            None,
        )
    }
}

pub struct Connection {
    // maybe this shouldn't be owned and it should be built later
    // or maybe this should be and it just takes a socket as an input
    /// Socket address
    sock: UdpSocket,
    /// unconnected address to bind to
    address: Address,
    /// connected address to reach out to
    connected_address: Option<Address>,
}

impl Connection {
    /// Creates a connection
    pub fn new_unconnected(config: ConnectionConfig) -> io::Result<Self> {
        let sock = match &config.address {
            Address::V6(v6) => UdpSocket::bind(v6),
            Address::V4(v4) => UdpSocket::bind(v4),
        }?;
        Ok(Self {
            sock: sock,
            address: config.address,
            connected_address: config.connected_address,
        })
    }

    // pub fn new_connected(config: ConnectionConfig) -> io::Result<Self> {
    //     let sock = match &config.address {
    //         Address::V6(v6) => UdpSocket::bind(v6),
    //         Address::V4(v4) => UdpSocket::bind(v4),
    //     }?;
    //     match &config.connected_address.as_ref().map_or_else(
    //         || {
    //             Err(io::Error::new(
    //                 io::ErrorKind::NotFound,
    //                 "no connected_address supplied",
    //             ))
    //         },
    //         |v| Ok(v),
    //     )? {
    //         Address::V6(v6) => sock.connect(v6),
    //         Address::V4(v4) => sock.connect(v4),
    //     }?;
    //     Ok(Self {
    //         sock: sock,
    //         address: config.address,
    //         connected_address: config.connected_address,
    //     })
    // }

    pub fn connect(&mut self, address: Address) -> io::Result<()> {
        self.connected_address = Some(address);
        self.sock
            .connect(self.connected_address().unwrap().to_socket_addrs_v4())
    }

    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        self.sock.send(&buf)
    }

    pub fn recv(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        self.sock.recv_from(buf)
    }

    pub fn connected_address(&self) -> Option<Address> {
        self.connected_address.clone()
    }

    pub fn address(&self) -> Address {
        self.address.clone()
    }
}
