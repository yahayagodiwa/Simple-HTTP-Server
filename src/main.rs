use std::io::BufReader;
use std::io::BufRead;
use std::io::Write;
use std::net::{TcpListener, TcpStream};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    for stream in listener.incoming() {
        let stream = stream.unwrap();
       std::thread::spawn(move || {
    handle_connection(stream);
});
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&mut stream);
    
    let request = buf_reader
        .lines()           
        .next()            
        .unwrap()         
        .unwrap();    
    if request.starts_with("GET / HTTP") {
        let body = "<h1>Hello from my Rust server. This is a simple HTTP server written in Rust.</h1>";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(response.as_bytes()).unwrap();
    } else {
        let body = "<h1>404 Not Found</h1>";
        let response = format!(
            "HTTP/1.1 404 Not Found\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(response.as_bytes()).unwrap();
    }
}