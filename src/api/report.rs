use axum::{
    extract::State,
    http::StatusCode,
    Json,
};

use crate::{
    db::report::{ReportDB, ReportTrait},
    models::state::AppState,
};

pub async fn get_popular_reasons_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<(String, i32, f64)>>, StatusCode> {
    let conn = state.conn.lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let result = ReportDB::get_popular_reasons(&conn)
        .map_err(|error| {
            eprintln!("Ошибка получения популярных причин: {}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(result))
}

pub async fn get_status_percentile_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<(String, i32, f64)>>, StatusCode> {
    let conn = state.conn.lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let result = ReportDB::get_status_percentile(&conn)
        .map_err(|error| {
            eprintln!("Ошибка получения статистики заявок: {}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(result))
}