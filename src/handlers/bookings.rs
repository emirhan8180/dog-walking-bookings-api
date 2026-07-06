use axum::Json;
use chrono::Utc;
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

use crate::handlers::{InsertionResult, SharedState, insert_data};

#[derive(Serialize, Deserialize)]
pub struct Booking {
    owner_id: ObjectId,
    date: chrono::DateTime<Utc>,
}

pub async fn schedule_booking(state: SharedState, booking: Json<Booking>) -> InsertionResult {
    insert_data(state, booking, "bookings").await
}
