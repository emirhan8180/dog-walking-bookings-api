use axum::{Json, extract::Path};
use futures::TryStreamExt;
use mongodb::bson::{
    self, doc,
    oid::ObjectId,
    serde_helpers::{
        bson_datetime_as_rfc3339_string, rfc3339_string_as_bson_datetime,
        serialize_object_id_as_hex_string,
    },
};
use serde::{Deserialize, Serialize};

use crate::handlers::{AppResult, InsertionResult, SharedState, insert_data};

#[derive(Serialize, Deserialize)]
pub struct Booking {
    owner_id: ObjectId,
    #[serde(serialize_with = "rfc3339_string_as_bson_datetime::serialize")]
    date: String,
}

pub async fn schedule_booking(state: SharedState, booking: Json<Booking>) -> InsertionResult {
    insert_data(state, booking, "bookings").await
}

#[derive(Serialize, Deserialize)]
pub struct UpcomingBookingsResponse {
    #[serde(
        rename(serialize = "id"),
        serialize_with = "serialize_object_id_as_hex_string"
    )]
    _id: ObjectId,
    #[serde(serialize_with = "serialize_object_id_as_hex_string")]
    owner_id: ObjectId,
    #[serde(serialize_with = "bson_datetime_as_rfc3339_string::serialize")]
    date: bson::DateTime,
}

pub async fn list_upcoming_bookings(
    state: SharedState,
) -> AppResult<Json<Vec<UpcomingBookingsResponse>>> {
    let collection = state.db.collection("bookings");
    let filter = doc! { "date": { "$gt": bson::DateTime::now() } };
    let results = collection.find(filter).await?.try_collect().await?;

    Ok(Json(results))
}

pub async fn cancel_booking(state: SharedState, Path(id): Path<ObjectId>) -> AppResult<()> {
    let collection = state.db.collection::<()>("bookings");
    collection.delete_one(doc! { "_id": id }).await?;
    Ok(())
}
