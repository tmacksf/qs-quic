//! Server implementation

use std::io;

use connection::{Connection, ConnectionConfig, MAX_BUF_SIZE};
use shared::Address;

pub struct Server {
    /// holds a connection
    conn: Connection,
}

impl Server {
    pub fn new(address: Address) -> Result<Self, io::Error> {
        let cfg = ConnectionConfig::new(address, None);

        let conn = Connection::new_unconnected(cfg)?;
        Ok(Self { conn })
    }
}

// so we need three channels right?
//

pub fn run(srv: Server) -> io::Result<()> {
    let mut buf: [u8; MAX_BUF_SIZE] = [0; MAX_BUF_SIZE];
    loop {
        match srv.conn.recv(&mut buf) {
            Ok((read, from)) => {
                println!("{:?}, {:?}", &buf[0..read], from);
                match srv.conn.send("ack".as_bytes()) {
                    Ok(sent) => println!("Sent {sent}"),
                    Err(e) => println!("error in send: {e}"),
                }
            }
            Err(e) => {
                println!("Error in serve loop: {e}")
            }
        }
    }
}
