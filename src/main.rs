#![allow(unused_imports)]
use std::net::TcpListener;
use std::net::Write;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").expect("Failed to bind to port");
    for stream in listener.incoming(){
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");
                _stream.write(b"thank you");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

}
