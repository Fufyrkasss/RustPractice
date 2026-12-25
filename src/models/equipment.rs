use super::{
    user::User,
    room::Room,
    equipment_state::State
};
use serde::Deserialize;

#[derive(Debug, serde::Serialize)]
pub struct Equipment {
    pub id: i32,
    pub model: String,
    pub room: Room,
    pub bailee: User,
    pub state: State
}

#[derive(Deserialize)]
pub struct CreateEquipmentRequest {
    pub model: String,
    pub room: i32,
    pub bailee: i32,
    pub state: i32,
}

#[derive(serde::Deserialize)]
pub struct UpdateEquipmentStateRequest {
    pub id: i32,
    pub state: String,
}