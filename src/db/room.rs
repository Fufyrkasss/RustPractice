use rusqlite::Connection;

use crate::models::room::Room;

pub trait RoomTrait {
    fn get_all_rooms(conn: &Connection) -> Result<Vec<Room>, rusqlite::Error>;
    fn get_room_by_id(conn: &Connection, id: i32) -> Result<Room, rusqlite::Error>;
}
pub struct RoomDB;
impl RoomTrait for RoomDB {
    fn get_all_rooms(conn: &Connection) -> Result<Vec<Room>, rusqlite::Error> {
        let mut stmt = conn.prepare(
            "SELECT number
            FROM room",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Room{
                number: row.get(0)?
            })
        })?;
        let mut room_vec = Vec::new();
        for row in rows {
            room_vec.push(row?);
        }
        Ok(room_vec)
    }

    fn get_room_by_id(conn: &Connection, id: i32) -> Result<Room, rusqlite::Error> {
        let room = conn
        .query_row("SELECT number FROM room WHERE number = ?1",
         [id], |row| {
            Ok(Room {
                number: row.get(0)?
            })
        });
        room
    }
}