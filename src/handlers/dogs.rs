use axum::{Json, extract::State, http::StatusCode};
use mongodb::bson::{Bson, oid::ObjectId};
use serde::{Deserialize, Serialize};

use crate::handlers::SharedState;

#[derive(Serialize, Deserialize)]
pub struct Dog {
    name: String,
    owner_id: ObjectId,
}

#[derive(Serialize)]
pub struct AddDogResponse {
    id: String,
}

pub async fn add_dog(
    State(state): SharedState,
    Json(dog): Json<Dog>,
) -> Result<Json<AddDogResponse>, StatusCode> {
    let result = state
        .db
        .collection("dogs")
        .insert_one(dog)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let id = match result.inserted_id {
        Bson::ObjectId(oid) => oid.to_hex(),
        other => other.to_string(),
    };
    Ok(Json(AddDogResponse { id }))
}
