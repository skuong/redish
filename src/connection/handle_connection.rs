use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;

pub fn handle_connection(stream: &mut TcpStream) -> bool {
    let mut store = HashMap::<String, String>::new();

    let mut buf = [0; 512];

    loop {
        if let Ok(cursor) = stream.read(&mut buf) {
            let message = String::from_utf8_lossy(&buf[0..cursor]);
            let args: Vec<&str> = message.split("\r\n").collect();
            if args.contains(&"PING") {
                let _ = stream.write_all("+PONG\r\n".as_bytes());
                continue;
            }

            if args[2] == "GET" {
                if let Some(v) = store.get(args[4]) {
                    let _ = stream.write_all(format!("+{}\r\n", v).as_bytes());
                    continue;
                }
            }

            if args[2] == "SET" {
                store.insert(args[4].to_string(), args[6].to_string());
            }

            let _ = stream.write_all("+OK\r\n".as_bytes());
        }
    }
}
