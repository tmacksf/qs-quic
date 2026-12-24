//! Sort of quic client

use std::process::ExitCode;

use client::client;
use shared::Address;

fn main() -> ExitCode {
    let serv = match client::Client::new(
        Address::new_v4(&[0, 0, 0, 0], 8081),
        Address::new_v4(&[0, 0, 0, 0], 8080),
    ) {
        Ok(s) => s,
        Err(e) => {
            println!("Some error: {e}");
            return ExitCode::FAILURE;
        }
    };

    match client::run(serv) {
        Ok(_) => {}
        Err(e) => println!("serving error {e}"),
    }
    // let serve_thread = thread::spawn(|| server::run(serv));

    todo!()
}
