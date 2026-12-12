#![allow(unused_imports)]
use std::net::TcpListener;
use std::io::Write;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").expect("Failed to bind to port");
    for stream in listener.incoming(){
        match stream {
            Ok(mut stream) => {
                println!("accepted new connection");
                let _= stream.write_all(b"thank you");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

}
