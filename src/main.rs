//! A simple multithreaded web server.
//! 
//! The server checks the first line of incoming http requests and serves either a "hello"
//! or "404 Not Found" page depending on the GET portion of the request. 

use std::{
    fs,
    net::{TcpListener, TcpStream},
    io::{BufReader, prelude::*},
};

use web_server::ThreadPool;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);

    // The take method on the iterator returned by incoming will only allow two connections to be processed before the server shuts down.
    // For testing purposes.
    for stream in listener.incoming() {
        let stream = stream.unwrap();

        // Remember that we initialized our ThreadPool with 4 threads
        pool.execute(|| {
            handle_connection(stream);
        });
    }

    println!("Shutting down.");
}

fn handle_connection(mut stream: TcpStream) {
    
    // A function to read a request received by listener.
    // 
    // In this simple form, handle_connection reads the first line of the http request to determine which
    // file to send back.
    //
    // It then loads the file into contents as a string, reads the length of contents, then formats the http response.
    //
    // Finally, the response is converted to bytes and written to the stream.
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let (status_line, filename) = 
        if request_line == "GET / HTTP/1.1" {
            ("HTTP/1.1 200 OK", "hello.html")
        } else {
            ("HTTP/1.1 404 NOT FOUND", "404.html")
        };

    let contents = fs::read_to_string(filename).unwrap();
    let length = contents.len();

    let response =
        format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

    stream.write_all(response.as_bytes()).unwrap();
}

#[cfg(test)]
mod tests {

use std::thread;
use std::net::Shutdown;


use super::*;


    #[test]

    // 1. Bind the listener.
    // 2. Connect the client.
    // 3. Accept the connection on the server side.
    // 4. Pass the server-side stream to handle_connection() on another thread.
    // 5. Send the HTTP request through the client-side stream.
    // 6. Read the response through the client-side stream.
    // 7. Assert the response contains what you expect.
    fn test_handle_connection_200() {
        let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

        let thread = thread::spawn(|| {
            let mut requester = TcpStream::connect("127.0.0.1:7878").unwrap();

            // http request. b is the string as bytes which is required for write_all()
            let request = b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n";
            requester.write_all(request).unwrap();

            // shuts down the tcp connection which is separate from the thread.
            // necessary in case handle_connection upgrades to read the entire request instead of just the first line.
            requester.shutdown(Shutdown::Write).unwrap();

            requester
        });

        // accept() blocks until a connection is made so it goes below the thread::spawn
        // accept() returns a (TcpStream, SocketAddr) so we ignore the SocketAddr
        let (stream, _) = listener.accept().unwrap();
        handle_connection(stream);

        // closing the thread after the listener accepts the request and then handle_connection is called.
        let result = thread.join().unwrap();

        // process result to get only first line
        let buf_read = BufReader::new(&result);
        let response_line = buf_read.lines().next().unwrap().unwrap();

        assert_eq!(response_line, "HTTP/1.1 200 OK");

    }

    #[test]
    // literal copy of test_handle_connection_200 but with GET /test in the http request and updated assert_eq!
    fn test_handle_connection_404() {
        let listener = TcpListener::bind("127.0.0.1:7879").unwrap();

        let thread = thread::spawn(|| {
            let mut requester = TcpStream::connect("127.0.0.1:7879").unwrap();

            // http request. b is the string as bytes which is required for write_all()
            let request = b"GET /test HTTP/1.1\r\nHost: localhost\r\n\r\n";
            requester.write_all(request).unwrap();

            // shuts down the tcp connection which is separate from the thread.
            // necessary in case handle_connection upgrades to read the entire request instead of just the first line.
            requester.shutdown(Shutdown::Write).unwrap();

            requester
        });

        // accept() blocks until a connection is made so it goes below the thread::spawn
        // accept() returns a (TcpStream, SocketAddr) so we ignore the SocketAddr
        let (stream, _) = listener.accept().unwrap();
        handle_connection(stream);

        // closing the thread after the listener accepts the request and then handle_connection is called.
        let result = thread.join().unwrap();

        // process result to get only first line
        let buf_read = BufReader::new(&result);
        let response_line = buf_read.lines().next().unwrap().unwrap();

        assert_eq!(response_line, "HTTP/1.1 404 NOT FOUND");

    }
}