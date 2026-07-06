use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use mongodb::bson::Bson;
use serde::{Deserialize, Serialize};

use crate::state::AppState;

#[derive(Serialize, Deserialize)]
pub struct Owner {
    name: String,
}

#[derive(Serialize)]
pub struct AddOwnerResponse {
    id: String,
}

pub async fn add_owner(
    State(state): State<Arc<AppState>>,
    Json(owner): Json<Owner>,
) -> Result<Json<AddOwnerResponse>, StatusCode> {
    let result = state
        .db
        .collection("owners")
        .insert_one(owner)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let id = match result.inserted_id {
        Bson::ObjectId(oid) => oid.to_hex(),
        other => other.to_string(),
    };
    Ok(Json(AddOwnerResponse { id }))
}
