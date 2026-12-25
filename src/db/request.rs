use rusqlite::Connection;
use crate::models::request::Request;
use super::{
    user::get_user_by_id,
    equipment::{
        EquipmentDB,
        EquipmentTrait
    },
    status::{
        StatusDB,
        StatusTrait
    }
};

pub trait RequestTrait {
    fn get_all_requests(conn: &Connection) -> Result<Vec<Request>, rusqlite::Error>;
    fn create_request(conn: &Connection, equipment_id: i32, reason: String, description: String, status_id: i32, performer_id: Option<i32>, comment: Option<String>) -> Result<(), rusqlite::Error>;
    fn change_status(conn: &Connection, id: i32, status_id: i32) -> Result<(), rusqlite::Error>;
    fn add_comment(conn: &Connection, id: i32, comment: String) -> Result<(), rusqlite::Error>;
    fn change_performer(conn: &Connection, id: i32, performer_id: i32) -> Result<(), rusqlite::Error>;
}

pub struct RequestDB;

impl RequestTrait for RequestDB {
    fn get_all_requests(conn: &Connection) -> Result<Vec<Request>, rusqlite::Error> {
        let mut stmt = conn
        .prepare("SELECT * FROM request")?;
        let rows = stmt
        .query_map([], |row| {
            let equipment = EquipmentDB::get_equipment_by_id(conn, row.get(1)?)?;
            let status = StatusDB::get_status_by_id(conn, row.get(4)?)?;
            let performer_id: Option<i32> = row.get(5)?;

            let user = performer_id
                .map(|id| get_user_by_id(conn, id))
                .transpose()?;
            Ok(Request{
                id: row.get(0)?,
                equipment: equipment,
                reason: row.get(2)?,
                description: row.get(3)?,
                status: status,
                performer: user,
                comment: row.get(6)?,
                date: row.get(7)?
            })
        })?;
        let mut request_vec = Vec::new();
        for row in rows {
            request_vec.push(row?);
        }
        Ok(request_vec)
    }
    fn add_comment(conn: &Connection, id: i32, comment: String) -> Result<(), rusqlite::Error> {
        conn.execute(
            "UPDATE request
            SET comment = ?1
            WHERE id = ?2", (comment, id))?;
        Ok(())
    }
    fn change_performer(conn: &Connection, id: i32, performer_id: i32) -> Result<(), rusqlite::Error> {
        conn.execute(
            "UPDATE request
            SET performer = ?1
            WHERE id = ?2", (performer_id, id))?;
        Ok(())
    }
    fn change_status(conn: &Connection, id: i32, status_id: i32) -> Result<(), rusqlite::Error> {
        conn.execute(
            "UPDATE request
            SET status = ?1
            WHERE id = ?2", (status_id, id))?;
        Ok(())
    }
    fn create_request(conn: &Connection, equipment_id: i32, reason: String, description: String, status_id: i32, performer_id: Option<i32>, comment: Option<String>) -> Result<(), rusqlite::Error> {
        conn.execute(
            "INSERT INTO request(equipment, reason, description, status, performer, comment)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)", 
            (equipment_id, reason, description, status_id, performer_id, comment)
        )?;
        Ok(())
    }
}