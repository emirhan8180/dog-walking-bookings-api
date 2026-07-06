use axum::Json;
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

use crate::handlers::{InsertionResult, SharedState, insert_data};

#[derive(Serialize, Deserialize)]
pub struct Dog {
    name: String,
    owner_id: ObjectId,
}

pub async fn add_dog(state: SharedState, dog: Json<Dog>) -> InsertionResult {
    insert_data(state, dog, "dogs").await
}
