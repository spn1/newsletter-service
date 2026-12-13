use actix_web::{HttpResponse, web};
use chrono::Utc;
use serde::Deserialize;
use sqlx::PgPool;
use tracing;
use tracing::Instrument;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct FormData {
    name: String,
    email: String,
}

pub async fn subscribe(form: web::Form<FormData>, pool: web::Data<PgPool>) -> HttpResponse {
    // Create a trace id
    let request_id = Uuid::new_v4();
    // Create a "request" span to track the request e2e
    let request_span = tracing::info_span!(
        "Adding a new subscriber",
        %request_id,
        subscriber_name = %form.name,
        subscriber_email = %form.email
    );
    // "Entering" a span ensures that, while this guard variable is not gropped, all downstreams
    // spans and log events are registered as children of the request_span
    let _request_span_guard = request_span.enter();

    // We may want specific span to collect information about ceratin Futures. However, we would need
    // to enter / exit specific spans when the Future is polled. Instrument is an extension of Future
    // that enters the specified span whenever the future is polled.
    let query_span = tracing::info_span!("Saving subscriber in the database");

    // Do the INSERT query
    match sqlx::query!(
        r#"
        INSERT INTO subscriptions (id, email, name, subscribed_at)
        VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        form.email,
        form.name,
        Utc::now()
    )
    .execute(pool.get_ref())
    .instrument(query_span)
    .await
    {
        Ok(_) => {
            tracing::info!("[{}] New subscriber details have been saved", request_id);
            HttpResponse::Ok().finish()
        }
        Err(e) => {
            tracing::error!("[{}] Failed to execute query: {:?}", request_id, e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
