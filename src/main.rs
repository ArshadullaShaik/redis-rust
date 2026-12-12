#![allow(unused_imports)]
use std::net::TcpListener;
use std::io::Write;
use std::io::prelude::*;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").expect("Failed to bind to port");
    while stream in listener.incoming(){
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");
                let mut buffer = [0; 1024];
                let _= _stream.read(&mut buffer);
                let _= _stream.write_all(b"+PONG\r\n");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

}
