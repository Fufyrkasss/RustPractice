use rusqlite::Connection;

use crate::models::{
    equipment::Equipment,
    equipment_state::StateEnum
};
use super::{
    room::{
        RoomDB,
        RoomTrait,
    },
    user::get_user_by_id,
    state::{
        StateDB,
        StateTrait
    }
};

pub trait EquipmentTrait {
    fn get_all_equipment(conn: &Connection) -> Result<Vec<Equipment>, rusqlite::Error>;
    fn get_equipment_by_id(conn: &Connection, id: i32) -> Result<Equipment, rusqlite::Error>;
    fn create_equipment(conn: &Connection, model: String, room: i32, bailee: i32, state: i32) -> Result<(), rusqlite::Error>;
    fn update_equipment_state(conn: &Connection, id: i32, state: StateEnum) -> Result<(), rusqlite::Error>;
}
pub struct EquipmentDB;

impl EquipmentTrait for EquipmentDB {
    fn get_all_equipment(conn: &Connection) -> Result<Vec<Equipment>, rusqlite::Error> {
        let mut stmt = conn
            .prepare("SELECT * FROM equipment")?;
        let rows = stmt
            .query_map([], |row| {
                    let room = RoomDB::get_room_by_id(&conn, row.get(2)?)?;

                let user = get_user_by_id(&conn, row.get(3)?)?;

                let state = StateDB::get_state_by_id(&conn, row.get(4)?)?;
                Ok(Equipment {
                    id: row.get(0)?,
                    model: row.get(1)?,
                    room: room,
                    bailee: user,
                    state: state,
                })
            })?;
        let mut equipment_vec = Vec::new();
        for row in rows {
            equipment_vec.push(row?);
        }
        Ok(equipment_vec)
    }

    fn get_equipment_by_id(conn: &Connection, id: i32) -> Result<Equipment, rusqlite::Error> {
        let equipment = conn.query_row(
        "SELECT * FROM equipment WHERE id = ?1",
             [id], |row| {
                let room = RoomDB::get_room_by_id(&conn, row.get(2)?)?;

                let user = get_user_by_id(&conn, row.get(3)?)?;

                let state = StateDB::get_state_by_id(&conn, row.get(4)?)?;
                Ok(Equipment {
                    id: row.get(0)?,
                    model: row.get(1)?,
                    room: room,
                    bailee: user,
                    state: state,
                })
        });
        equipment
    }
    
    fn create_equipment(conn: &Connection, model: String, room: i32, bailee: i32, state: i32) -> Result<(), rusqlite::Error> {
        conn.execute(
            "INSERT INTO equipment(model, room, bailee, state)
            VALUES (?1, ?2, ?3, ?4)", 
            (model, room, bailee, state)
        )?;
        Ok(())
    }
    fn update_equipment_state(conn: &Connection, id: i32, state: StateEnum) -> Result<(), rusqlite::Error> {
        let state_text = state.to_text();

        let state_id: i32 = conn.query_row(
            "SELECT id FROM state WHERE name = ?1",
            [&state_text],
            |row| row.get(0),
        )?;

        conn.execute(
            "UPDATE equipment SET state = ?1 WHERE id = ?2",
            (state_id, id),
        )?;

        Ok(())
    }
}