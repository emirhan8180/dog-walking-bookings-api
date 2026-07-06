mod app_error;

pub mod bookings;
pub mod dogs;
pub mod owners;

use std::sync::Arc;

use axum::{Json, extract::State};
use mongodb::bson::Bson;
use serde::Serialize;

use crate::{handlers::app_error::AppError, state::AppState};

type SharedState = State<Arc<AppState>>;

#[derive(Serialize)]
pub struct InsertionResponse {
    id: String,
}

type AppResult<T> = Result<T, AppError>;

type InsertionResult = AppResult<Json<InsertionResponse>>;

async fn insert_data<T>(
    State(state): SharedState,
    Json(data): Json<T>,
    collection_name: &str,
) -> InsertionResult
where
    T: Serialize + Send + Sync,
{
    let collection = state.db.collection(collection_name);
    let result = collection.insert_one(data).await?;
    let id = match result.inserted_id {
        Bson::ObjectId(oid) => oid.to_hex(),
        other => other.to_string(),
    };
    Ok(Json(InsertionResponse { id }))
}
