use env_logger::Env;
use sqlx::PgPool;
use std::net::TcpListener;
use tracing::subscriber::set_global_default;
use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_subscriber::{EnvFilter, Registry, layer::SubscriberExt};

use ns_lib::configuration::get_configuration;
use ns_lib::startup::run;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    // Initialize tracing
    // Tracing "Layers" can be used to create a processing pipeline - a series of small functions
    // that process spans in different ways.
    // A Layer to discard spans based on thier log level
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    // A Layer to format the logs in the Bunyan styles.
    let formatting_layer = BunyanFormattingLayer::new("ns-lib".into(), std::io::stdout);
    // Subscriber is the trait responsible for managing spans. Subscriber implementations are
    // provided by other libraries, like tracing-subscriber.
    let subscriber = Registry::default()
        .with(env_filter)
        .with(JsonStorageLayer)
        .with(formatting_layer);
    set_global_default(subscriber).expect("Failed to set subscriber");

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
