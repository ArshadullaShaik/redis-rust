#![allow(unused_imports)]
use std::net::TcpListener;
use std::io::Write;
use std::io::prelude::*;
use std::thread;

fn main() {
   let listener = TcpListener::bind("127.0.0.1:6379").expect("Failed to bind to port");
    for stream in listener.incoming(){
        match stream {
            Ok(mut stream) => {
                thread::spawn(move ||{

                println!("accepted new connection");
                let mut buffer = [0; 1024];
                loop{
                    match stream.read(&mut buffer){
                        Ok(0) => break,
                        Ok(_)=>{
                            let _= stream.write_all(b"+PONG\r\n");
                        }
                     
                    Err(e) => {
                            println!("error: {}", e);
                            break;
                        }
                    }}});
            
        
                    
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

}}
