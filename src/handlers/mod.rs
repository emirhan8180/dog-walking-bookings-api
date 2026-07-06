use std::sync::Arc;

use axum::extract::State;

use crate::state::AppState;

pub mod dogs;
pub mod owners;

type SharedState = State<Arc<AppState>>;
