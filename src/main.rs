use std::net::TcpListener;

use ns_lib::configuration::get_configuration;
use ns_lib::startup::run;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let configuration = get_configuration().expect("Failed to read configuration.yaml...");

    let address = format!("127.0.0.1:{}", configuration.application_port);
    let listener = TcpListener::bind(address).expect("Failed to start server");

    print!("Listening...");

    run(listener)?.await
}
