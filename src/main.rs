use num_cpus;
use server::ThreadPool;
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, atomic::AtomicUsize},
};

static VISIT_COUNT: AtomicUsize = AtomicUsize::new(0);

// macro to allow a print in debug build only
macro_rules! debug_print {
    ($($arg:tt)*) => (#[cfg(debug_assertions)] println!($($arg)*));
}

fn main() {
    let listener = TcpListener::bind("localhost:8080").unwrap();

    let num_threads = num_cpus::get();

    debug_print!("Creating threadpool with {} threads.", num_threads);
    let pool = ThreadPool::new(num_threads);

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        let count = Arc::new(&VISIT_COUNT);

        let count_copy = Arc::clone(&count);
        pool.execute(move || {
            handle_connection(
                stream,
                count_copy.fetch_add(1, std::sync::atomic::Ordering::SeqCst),
            )
        });
    }
}

fn handle_connection(mut stream: TcpStream, visit_count: usize) {
    debug_print!("Connection {visit_count} established.");

    let buf_reader = BufReader::new(&stream);
    let mut lines = buf_reader.lines();
    let request_line = lines.next().unwrap().unwrap();

    let (status_line, contents): (String, String) = if request_line == "GET / HTTP/1.1" {
        (
            "HTTP/1.1 200 OK".to_owned(),
            "Welcome to the Rust-powered web server!\n".to_owned(),
        )
    } else if request_line == "GET /count HTTP/1.1" {
        (
            "HTTP/1.1 200 OK".to_owned(),
            format!("Visit count: {visit_count}\n"),
        )
        //} else if request_line == "" {
    } else {
        debug_print!("Recieved 404: \n {request_line} \n");
        for line in lines {
            debug_print!("{}", line.unwrap());
        }
        (
            "HTTP/1.1 404 NOT FOUND".to_owned(),
            "Error 404, Not Found!\n".to_owned(),
        )
    };

    let length = contents.len();

    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    stream.write_all(response.as_bytes()).unwrap();
}
