use crate::{
    db::room::{
        RoomDB,
        RoomTrait,
    },
    models::{state::AppState, room::Room},
};

use axum::{extract::State, http::StatusCode, Json};

pub async fn get_all_rooms_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<Room>>, StatusCode> {
    let conn = state.conn.lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rooms = RoomDB::get_all_rooms(&conn)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(rooms))
}