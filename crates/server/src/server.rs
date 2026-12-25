//! Server implementation

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use connection::{Connection, ConnectionConfig, MAX_BUF_SIZE};
use shared::Address;

pub struct Server {
    /// holds an unconnected conn
    conn: Connection,
    /// all sessions that have not timed out
    /// session id -> conn
    sessions: HashMap<u64, SingleConnection>,
}

impl Server {
    pub fn new(address: Address) -> Result<Self, io::Error> {
        let cfg = ConnectionConfig::new(address, None);

        let conn = Connection::new_unconnected(cfg)?;
        Ok(Self {
            conn,
            sessions: HashMap::new(),
        })
    }
}

pub fn run(srv: Server) -> io::Result<()> {
    let mut buf: [u8; MAX_BUF_SIZE] = [0; MAX_BUF_SIZE];
    loop {
        match srv.conn.recv(&mut buf) {
            Ok((read, from)) => match update(&srv, &buf, read, &from) {
                Ok(_) => println!("nothing"),
                Err(e) => println!("Error in state update: {e}"),
            },
            Err(e) => {
                println!("Error in serve loop: {e}")
            }
        }
    }
}

// Possible states for server
// 1. new state when client initiates a connection and we send response
// 2. active connection begins

enum State {
    Operational,
}

struct SingleConnection {
    ttl: Duration,
    conn: Option<Connection>,
    state: State,
}

fn update(srv: &Server, buf: &[u8], read: usize, from: &SocketAddr) -> io::Result<()> {
    println!("{:?}, {:?}", &buf[0..read], from);
    match srv.conn.send("ack".as_bytes()) {
        Ok(sent) => println!("Sent {sent}"),
        Err(e) => println!("error in send: {e}"),
    }
    todo!()
}
