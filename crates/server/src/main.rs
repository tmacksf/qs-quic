//! Server of the sort of quic thing

use std::process::ExitCode;
// use std::thread;

use server::server;
use shared::Address;

fn main() -> ExitCode {
    let serv = match server::Server::new(Address::new_v4(&[0, 0, 0, 0], 8080)) {
        Ok(s) => s,
        Err(e) => {
            println!("Some error: {e}");
            return ExitCode::FAILURE;
        }
    };

    match server::run(serv) {
        Ok(_) => {}
        Err(e) => println!("serving error {e}"),
    }

    todo!()
}
