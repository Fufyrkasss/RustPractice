use crate::models::request_status::{Status, StatusEnum};
use rusqlite::Connection;
pub trait StatusTrait {
    fn get_status_by_id(conn: &Connection, id: i32) -> Result<Status, rusqlite::Error>;
}

pub struct StatusDB;

impl StatusTrait for StatusDB {
    fn get_status_by_id(conn: &Connection, id: i32) -> Result<Status, rusqlite::Error> {
        let status = conn
        .query_row("SELECT * FROM status WHERE id = ?1",
        [id], |row| {
            let status_name = match StatusEnum::text_to(row.get(1)?) {
                Ok(status) => status,
                Err(err) => {
                    println!("{}", err);
                    return Err(rusqlite::Error::Empty)
                }
            };
            Ok(
                Status{
                    name: status_name
                }
            )
        });
        status
    }
}