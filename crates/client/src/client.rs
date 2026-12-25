//! Client implementation
//! Client lib

use std::io;
use std::io::Read;
use std::thread;
use std::time::Duration;

use connection::{Connection, ConnectionConfig, MAX_BUF_SIZE};
use shared::Address;

pub struct Client {
    /// holds a connection
    conn: Connection,
}

impl Client {
    pub fn new(address: Address, connected_address: Address) -> Result<Self, io::Error> {
        let cfg = ConnectionConfig::new(address, Some(connected_address));

        let mut conn = Connection::new_unconnected(cfg)?;
        conn.connect()?;
        Ok(Self { conn })
    }
}

pub fn run(srv: Client) -> io::Result<()> {
    let mut buf: [u8; MAX_BUF_SIZE] = [0; MAX_BUF_SIZE];
    loop {
        match srv.conn.send("sending data".as_bytes()) {
            Ok(sent) => {
                println!("Sent: {sent}");
                match srv.conn.recv(&mut buf) {
                    Ok((read, _)) => {
                        let mut res = String::with_capacity(read);
                        let _ = (&buf[0..read]).read_to_string(&mut res);
                        println!("Reading data from srv: {}", res);
                    }
                    Err(e) => println!("error in recv: {e}"),
                }
            }
            Err(e) => {
                println!("Error in send: {e}")
            }
        }
        thread::sleep(Duration::new(1, 0));
    }
}
