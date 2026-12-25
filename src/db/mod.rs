pub mod init;
pub mod role;
pub mod status;
pub mod user;
pub mod request;
pub mod report;
pub mod room;
pub mod state;
pub mod equipment;
pub mod stats;

use rusqlite::{Connection, Result};

pub fn connect() -> Result<Connection> {
    let conn = Connection::open("todo.db")?;
    conn.execute("PRAGMA foreign_keys = ON", [])?;
    Ok(conn)
}
