use axum::{
    extract::State,
    http::StatusCode,
    Json,
};

use serde::Deserialize;

use crate::{
    db::request::{
        RequestDB,
        RequestTrait,
    },
    models::{
        request::{
            Request,
            CreateRequest,
            UpdateRequestComment,
            UpdateRequestPerformer
        },
        state::AppState,
    },
};

pub async fn create_request_handler(
    State(state): State<AppState>,
    Json(payload): Json<CreateRequest>,
) -> Result<StatusCode, StatusCode> {
    let conn = state.conn.lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    RequestDB::create_request(
        &conn,
        payload.equipment,
        payload.reason,
        payload.description,
        2,
        None,
        None,
    )
    .map_err(|error| {
        eprintln!("Ошибка создания заявки: {}", error);
        StatusCode::BAD_REQUEST
    })?;

    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
pub struct UpdateRequestStatus {
    pub id: i32,
    pub status: i32,
}

pub async fn get_all_requests_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<Request>>, StatusCode> {
    let conn = state.conn.lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let requests = RequestDB::get_all_requests(&conn)
        .map_err(|error| {
            eprintln!("Ошибка получения заявок: {}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(requests))
}

pub async fn update_request_status_handler(
    State(state): State<AppState>,
    Json(payload): Json<UpdateRequestStatus>,
) -> Result<StatusCode, StatusCode> {
    let conn = state.conn.lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    RequestDB::change_status(
        &conn,
        payload.id,
        payload.status,
    )
    .map_err(|error| {
        eprintln!("Ошибка изменения статуса заявки: {}", error);
        StatusCode::BAD_REQUEST
    })?;

    Ok(StatusCode::OK)
}

pub async fn update_request_performer_handler(
    State(state): State<AppState>,
    Json(payload): Json<UpdateRequestPerformer>,
) -> Result<StatusCode, (StatusCode, String)> {
    let conn = state.conn.lock()
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database lock error".to_string(),
            )
        })?;

    RequestDB::change_performer(
        &conn,
        payload.id,
        payload.performer_id,
    )
    .map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            err.to_string(),
        )
    })?;

    Ok(StatusCode::OK)
}

pub async fn update_request_comment_handler(
    State(state): State<AppState>,
    Json(payload): Json<UpdateRequestComment>,
) -> Result<StatusCode, (StatusCode, String)> {
    let conn = state.conn.lock()
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database lock error".to_string(),
            )
        })?;

    RequestDB::add_comment(
        &conn,
        payload.id,
        payload.comment,
    )
    .map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            err.to_string(),
        )
    })?;

    Ok(StatusCode::OK)
}