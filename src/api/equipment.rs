use axum::{
    extract::State,
    http::StatusCode,
    Json,
};

use crate::{
    db::{
        equipment::{
            EquipmentDB,
            EquipmentTrait,
        },
        user::get_all_users,
    },
    models::{
        user::User,
        equipment_state::StateEnum,
        equipment::{
            Equipment,
            CreateEquipmentRequest,
            UpdateEquipmentStateRequest
        },
        state::AppState,
    },
};

pub async fn get_all_equipment_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<Equipment>>, StatusCode> {
    let conn = state.conn
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let equipment = EquipmentDB::get_all_equipment(&conn)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(equipment))
}

pub async fn create_equipment_handler(
    State(state): State<AppState>,
    Json(payload): Json<CreateEquipmentRequest>,
) -> Result<StatusCode, StatusCode> {
    if payload.model.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let conn = state.conn
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    EquipmentDB::create_equipment(
        &conn,
        payload.model.trim().to_string(),
        payload.room,
        payload.bailee,
        payload.state,
    )
    .map_err(|_| StatusCode::BAD_REQUEST)?;

    Ok(StatusCode::CREATED)
}
pub async fn get_all_equipment_users_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<User>>, StatusCode> {
    let conn = state.conn.lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let users = get_all_users(&conn)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(users))
}

pub async fn update_equipment_state_handler(
    State(state): State<AppState>,
    Json(payload): Json<UpdateEquipmentStateRequest>,
) -> Result<StatusCode, StatusCode> {
    let state_enum = StateEnum::text_to(payload.state)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let conn = state.conn
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    EquipmentDB::update_equipment_state(
        &conn,
        payload.id,
        state_enum,
    )
    .map_err(|_| StatusCode::BAD_REQUEST)?;

    Ok(StatusCode::OK)
}