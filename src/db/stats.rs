use rusqlite::Connection;
use crate::models::statistics::DashboardStatistics;

pub trait StatisticsTrait {
    fn get_dashboard_statistics(
        conn: &Connection
    ) -> Result<DashboardStatistics, rusqlite::Error>;
}

pub struct StatisticsDB;

impl StatisticsTrait for StatisticsDB {
    fn get_dashboard_statistics(
        conn: &Connection
    ) -> Result<DashboardStatistics, rusqlite::Error> {
        conn.query_row(
            "SELECT
                (SELECT COUNT(*) FROM equipment),
                (SELECT COUNT(*) FROM request WHERE status = 2),
                (SELECT COUNT(*) FROM request WHERE status = 1),
                (SELECT COUNT(*) FROM request WHERE status = 3)",
            [],
            |row| {
                Ok(DashboardStatistics {
                    total_equipment: row.get(0)?,
                    open_requests: row.get(1)?,
                    completed_requests: row.get(2)?,
                    in_progress_requests: row.get(3)?,
                })
            },
        )
    }
}