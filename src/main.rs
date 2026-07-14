use std::net::TcpListener;

use ns_lib::startup::run;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let listener = TcpListener::bind("http://127.0.0.1:8000").expect("Failed to start server");
    run(listener)?.await
}
