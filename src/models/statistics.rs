#[derive(Debug, serde::Serialize)]
pub struct DashboardStatistics {
    pub total_equipment: i32,
    pub open_requests: i32,
    pub completed_requests: i32,
    pub in_progress_requests: i32,
}