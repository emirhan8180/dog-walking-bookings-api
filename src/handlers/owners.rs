use axum::Json;
use serde::{Deserialize, Serialize};

use crate::handlers::{InsertionResult, SharedState, insert_data};

#[derive(Serialize, Deserialize)]
pub struct Owner {
    name: String,
}

pub async fn add_owner(state: SharedState, owner: Json<Owner>) -> InsertionResult {
    insert_data(state, owner, "owners").await
}
