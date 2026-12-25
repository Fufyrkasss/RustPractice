use crate::{
    db::state::{
        StateDB,
        StateTrait,
    },
    models::{state::AppState, equipment_state::State as es},
};

use axum::{extract::State, http::StatusCode, Json};

pub async fn get_all_states_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<es>>, StatusCode> {
    let conn = state.conn.lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let states = StateDB::get_all_state(&conn)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(states))
}