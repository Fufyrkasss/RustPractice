#[derive(Debug, serde::Serialize)]
pub enum Role {
    Admin,
    User,
    None,
}

#[derive(Debug, serde::Serialize)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub role: Role,
}