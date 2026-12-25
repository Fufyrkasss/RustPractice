use rusqlite::Connection;

use crate::models::equipment_state::{
    State,
    StateEnum
};

pub trait StateTrait {
    fn get_state_by_id(conn: &Connection, id: i32) -> Result<State, rusqlite::Error>;
    fn get_all_state(conn: &Connection) -> Result<Vec<State>, rusqlite::Error>;
}
pub struct StateDB;

impl StateTrait for StateDB {
    fn get_state_by_id(conn: &Connection, id: i32) -> Result<State, rusqlite::Error> {
        let state = conn
        .query_row("SELECT id, name FROM state WHERE id = ?1",
         [id], |row| {
            let state_name = match StateEnum::text_to(row.get(1)?) {
                Ok(name) => name,
                Err(err) => {
                    println!("{}", err);
                    return Err(rusqlite::Error::Empty)
                }
            };
            Ok(State {
                id: row.get(0)?,
                name: state_name
            })
        });
        state
    }
    fn get_all_state(conn: &Connection) -> Result<Vec<State>, rusqlite::Error> {
        let mut stmt = conn.prepare(
            "SELECT id, name
            FROM state",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(State{
                id: row.get(0)?,
                name: match StateEnum::text_to(row.get(1)?) {
                    Ok(state) => state,
                    Err(err) => {
                        println!("{}", err);
                        return Err(rusqlite::Error::Empty);
                    }
                }
            })
        })?;
        let mut state_vec = Vec::new();
        for row in rows {
            state_vec.push(row?);
        }
        Ok(state_vec)
    }
}