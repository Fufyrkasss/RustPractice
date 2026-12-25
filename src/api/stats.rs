use crate::{
    db::stats::{StatisticsDB, StatisticsTrait},
    models::{state::AppState, statistics::DashboardStatistics},
};

use axum::{extract::State, http::StatusCode, Json};

pub async fn get_dashboard_statistics_handler(
    State(state): State<AppState>,
) -> Result<Json<DashboardStatistics>, StatusCode> {
    let conn = state
        .conn
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let statistics = StatisticsDB::get_dashboard_statistics(&conn)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(statistics))
}
