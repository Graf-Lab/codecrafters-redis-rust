#![allow(unused_imports)]
use bytes::buf;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut buf = [0; 512];
                loop {
                    let bytes_read = stream.read(&mut buf).unwrap();
                    if bytes_read == 0 {
                        return;
                    }
                    stream.write_all(b"+PONG\r\n").unwrap();
                    println!("Ping Received");
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
