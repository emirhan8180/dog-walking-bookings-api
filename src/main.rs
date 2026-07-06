use std::sync::Arc;

use axum::Router;
use mongodb::{
    Client, Database,
    options::{ClientOptions, ServerApi, ServerApiVersion},
};

struct AppState {
    db: Database,
}

#[tokio::main]
async fn main() {
    let mongodb_url = std::env::var("MONGODB_URL").unwrap();
    let mut client_options = ClientOptions::parse(mongodb_url).await.unwrap();

    client_options.server_api = Some(ServerApi::builder().version(ServerApiVersion::V1).build());

    let client = Client::with_options(client_options).unwrap();

    let app_state = Arc::new(AppState {
        db: client.database("dog_walking_bookings"),
    });

    let app = Router::new().with_state(app_state);

    let server_addr = std::env::var("SERVER_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());
    let listener = tokio::net::TcpListener::bind(server_addr).await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
