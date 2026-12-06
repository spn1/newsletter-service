use env_logger::Env;
use sqlx::PgPool;
use std::net::TcpListener;

use ns_lib::configuration::get_configuration;
use ns_lib::startup::run;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    // Initialize logger
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    // Set up database connection. We use a PgPool so that we can have multiple connections
    // at the same time, so the DB is not blocked by slow calls.
    let configuration = get_configuration().expect("Failed to read configuration.yaml...");
    let connection_pool = PgPool::connect(&configuration.database.connection_string())
        .await
        .expect("Failed to connect to postgres");

    // Set up web server
    let address = format!("127.0.0.1:{}", configuration.application_port);
    let listener = TcpListener::bind(address).expect("Failed to start server");

    print!("Listening...");

    run(listener, connection_pool)?.await
}
