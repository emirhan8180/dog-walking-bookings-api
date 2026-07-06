use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use mongodb::bson::Bson;
use serde::Serialize;

use crate::state::AppState;

pub mod bookings;
pub mod dogs;
pub mod owners;

type SharedState = State<Arc<AppState>>;

#[derive(Serialize)]
pub struct InsertionResponse {
    id: String,
}

type InsertionResult = Result<Json<InsertionResponse>, StatusCode>;

async fn insert_data<T>(
    State(state): SharedState,
    Json(data): Json<T>,
    collection_name: &str,
) -> InsertionResult
where
    T: Serialize + Send + Sync,
{
    let result = state
        .db
        .collection(collection_name)
        .insert_one(data)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let id = match result.inserted_id {
        Bson::ObjectId(oid) => oid.to_hex(),
        other => other.to_string(),
    };
    Ok(Json(InsertionResponse { id }))
}
