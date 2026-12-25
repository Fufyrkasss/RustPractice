use rusqlite::{Connection, Result};
use std::env;

use crate::hash::password_hashing::hash_password;

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS role (
            id    INTEGER PRIMARY KEY,
            name  TEXT NOT NULL
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS status (
            id       INTEGER PRIMARY KEY,
            name     TEXT NOT NULL
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS state (
            id       INTEGER PRIMARY KEY,
            name     TEXT NOT NULL
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS room (
            number   INTEGER PRIMARY KEY
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user (
            id       INTEGER PRIMARY KEY,
            name     TEXT UNIQUE,
            email    TEXT UNIQUE,
            password TEXT NOT NULL,
            role     INTEGER,
            FOREIGN KEY (role) REFERENCES role(id)
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS equipment (
            id       INTEGER PRIMARY KEY,
            model    TEXT NOT NULL,
            room     INTEGER NOT NULL,
            bailee   INTEGER NOT NULL,
            state    INTEGER NOT NULL,
            FOREIGN KEY (room) REFERENCES room(number),
            FOREIGN KEY (bailee) REFERENCES user(id),
            FOREIGN KEY (state) REFERENCES state(id)
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS request (
            id          INTEGER PRIMARY KEY,
            equipment   INTEGER NOT NULL,
            reason      TEXT NOT NULL,
            description TEXT NOT NULL,
            status      INTEGER NOT NULL,
            performer   INTEGER,
            comment     TEXT,
            date        DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (status)    REFERENCES status(id),
            FOREIGN KEY (performer) REFERENCES user(id),
            FOREIGN KEY (equipment) REFERENCES equipment(id)
        )",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO status(id, name)
        VALUES (1, 'done')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO status(id, name)
        VALUES (2, 'undone')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO status(id, name)
        VALUES (3, 'in progress')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO state(id, name)
        VALUES (1, 'ok')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO state(id, name)
        VALUES (2, 'broken')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO state(id, name)
        VALUES (3, 'dead')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO role(id, name)
        VALUES (1, 'admin')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO role(id, name)
        VALUES (2, 'user')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO room(number)
        VALUES (101)",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO room(number)
        VALUES (102)",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO room(number)
        VALUES (103)",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO room(number)
        VALUES (104)",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO room(number)
        VALUES (105)",
        (),
    )?;
    let password_from_env = env::var("ADMIN_PASSWORD").expect("ADMIN_PASSWORD not founded");
    let admin_password = hash_password(&password_from_env).unwrap();
    let admin_login = env::var("ADMIN_LOGIN").expect("ADMIN_LOGIN not founded");
    conn.execute(
        "INSERT OR IGNORE INTO user (id, name, email, password, role)
        VALUES (1, ?1, 'Admin@gg.com', ?2, 1)",
        [&admin_login ,&admin_password],
    )?;
    Ok(())
}