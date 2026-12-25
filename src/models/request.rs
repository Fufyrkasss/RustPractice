use super::{
    equipment::Equipment,
    request_status::Status,
    user::User
};
use serde::{
    Serialize,
    Deserialize
};

#[derive(Debug, Serialize)]
pub struct Request {
    pub id: i32,
    pub equipment: Equipment,
    pub reason: String,
    pub description: String,
    pub status: Status,
    pub performer: Option<User>,
    pub comment: Option<String>,
    pub date: String
}

#[derive(serde::Deserialize)]
pub struct CreateRequest {
    pub equipment: i32,
    pub reason: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct UpdateRequestPerformer {
    pub id: i32,
    pub performer_id: i32,
}

#[derive(Deserialize)]
pub struct UpdateRequestComment {
    pub id: i32,
    pub comment: String,
}