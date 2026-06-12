use crate::connection::handle_connection;
use std::net::TcpListener;
use std::thread;
mod connection;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    loop {
        match listener.accept() {
            Ok((mut stream, addr)) => {
                println!("Connection established!");
                println!("Peer: {}", addr);

                thread::spawn(move || {
                    handle_connection(&mut stream);
                });
            }
            Err(err) => {
                println!("Couldn't get client: {err:?}");
            }
        }
    }
}
