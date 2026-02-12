use std::net::TcpListener;
use std::net::TcpStream;
use std::io::prelude::*;
use std::fs;

// TCP is Transport Layer Protocol describing how data is transferred from one computer to another
// HTTP is Application Level Protocol defining how the data is structured

fn main() {
    // 127.0.0.1 is the local loopback address (your own machine)
    // 7878 is an arbitrary port often used for Rust web examples
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    // Unwrap generally panics the system when any error is encountered
    
    println!("Server listening on port 7878...");

    for stream in listener.incoming() {
        // stream is a Result<TcpStream, Error>
        let stream = stream.unwrap(); 
        
        handle_connection(stream);
    }
}

// fn handle_connection(mut stream: TcpStream) {
//     // BUFFER: Create a place to store the incoming bytes. 
//     // [0; 1024] initializes an array of 1024 zeros.
//     let mut buffer = [0; 1024]; 

//     // READ: Pull bytes from the TCP stream and put them into our buffer.
//     stream.read(&mut buffer).unwrap();

//     // PRINT: Convert those raw bytes into a readable string.
//     // from_utf8_lossy replaces invalid UTF-8 characters with  so the app doesn't crash.
    
//     // println!(
//     //     "Request: {}",
//     //     String::from_utf8_lossy(&buffer[..])
//     // );
    
    
//     //Typical Response

//     // HttpVersion StatusCode ReasonPhrase CRLF
//     // headers CRLF
//     // MessageBody
//     // ex: Http/1.1 200 Ok\r\n\r\n
    
    
//     let response="HTTP/1.1 200 Ok\r\n\r\n";
//     stream.write(response.as_bytes()).unwrap();
//     stream.flush().unwrap();
// }

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0; 1024]; 
    stream.read(&mut buffer).unwrap();

    // 1. Read the HTML file into a string
    // This looks for "index.html" in your project root (next to Cargo.toml)
    let contents = fs::read_to_string("index.html").unwrap();

    // 2. Format the response
    // We include Content-Length so the browser knows when the file ends
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}",
        contents.len(),
        contents
    );

    // 3. Write the response to the stream
    stream.write(response.as_bytes()).unwrap();
    
    // 4. Flush ensures all bytes are actually sent over the wire
    stream.flush().unwrap();
}