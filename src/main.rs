use std::sync::Arc;

use axum::{
    Router,
    routing::{delete, get, post},
};
use dog_walking_bookings_api::{
    handlers::{
        bookings::{cancel_booking, list_upcoming_bookings, schedule_booking},
        dogs::add_dog,
        owners::add_owner,
    },
    state::AppState,
};
use mongodb::options::{ClientOptions, ServerApi, ServerApiVersion};

#[tokio::main]
async fn main() {
    let mongodb_url = std::env::var("MONGODB_URL").unwrap();
    let mut client_options = ClientOptions::parse(mongodb_url).await.unwrap();
    client_options.server_api = Some(ServerApi::builder().version(ServerApiVersion::V1).build());

    let app_state = Arc::new(AppState::new(client_options));

    let app = Router::new()
        .route("/owner", post(add_owner))
        .route("/dog", post(add_dog))
        .route("/bookings", post(schedule_booking))
        .route("/bookings", get(list_upcoming_bookings))
        .route("/bookings/{id}", delete(cancel_booking))
        .with_state(app_state);

    let server_addr = std::env::var("SERVER_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    let listener = tokio::net::TcpListener::bind(server_addr).await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
