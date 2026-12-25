use serde::Serialize;

#[derive(Debug, Serialize)]
pub enum StatusEnum {
    Done,
    UnDone,
    InProgress,
}
impl StatusEnum {
    pub fn text_to(ctx: String) -> Result<Self, String> {
        match ctx.as_str() {
            "done" => Ok(Self::Done),
            "undone" => Ok(Self::UnDone),
            "in progress" => Ok(Self::InProgress),
            _ => Err("this state dont exists".to_string())
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Status {
    pub name: StatusEnum
}