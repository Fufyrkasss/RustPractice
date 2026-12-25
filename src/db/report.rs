use rusqlite::Connection;

pub trait ReportTrait {
    fn get_popular_reasons(
        conn: &Connection,
    ) -> Result<Vec<(String, i32, f64)>, rusqlite::Error>;

    fn get_status_percentile(
        conn: &Connection,
    ) -> Result<Vec<(String, i32, f64)>, rusqlite::Error>;
}

pub struct ReportDB;

impl ReportTrait for ReportDB {
    fn get_popular_reasons(
        conn: &Connection,
    ) -> Result<Vec<(String, i32, f64)>, rusqlite::Error> {
        let mut stmt = conn.prepare("
            SELECT
                reason,
                COUNT(*) AS frequency,
                ROUND(
                    COUNT(*) * 100.0 /
                    (SELECT COUNT(*) FROM request),
                    2
                ) AS percentage
            FROM request
            WHERE reason IS NOT NULL AND TRIM(reason) != ''
            GROUP BY reason
            ORDER BY frequency DESC
            LIMIT 3
        ")?;

        let rows = stmt.query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?
            ))
        })?;

        let mut result = Vec::new();

        for row in rows {
            result.push(row?);
        }

        Ok(result)
    }

    fn get_status_percentile(
        conn: &Connection,
    ) -> Result<Vec<(String, i32, f64)>, rusqlite::Error> {
        let mut stmt = conn.prepare("
            SELECT
                status.name,
                COUNT(request.id) AS amount,
                CASE
                    WHEN (SELECT COUNT(*) FROM request) = 0 THEN 0.0
                    ELSE ROUND(
                        COUNT(request.id) * 100.0 /
                        (SELECT COUNT(*) FROM request),
                        2
                    )
                END AS percentage
            FROM status
            LEFT JOIN request ON request.status = status.id
            GROUP BY status.id, status.name
            ORDER BY status.id
        ")?;

        let rows = stmt.query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?
            ))
        })?;

        let mut result = Vec::new();

        for row in rows {
            result.push(row?);
        }

        Ok(result)
    }
}