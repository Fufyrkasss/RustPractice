#[derive(Debug, serde::Serialize)]
pub enum StateEnum {
    Ok,
    Broken,
    Dead,
}
impl StateEnum {
    pub fn to_text(&self) -> String {
        match self {
            Self::Ok => "ok".to_string(),
            Self::Broken => "broken".to_string(),
            Self::Dead => "dead".to_string()
        }
    }
    pub fn text_to(ctx: String) -> Result<Self, String> {
        match ctx.as_str() {
            "ok" => Ok(Self::Ok),
            "broken" => Ok(Self::Broken),
            "dead" => Ok(Self::Dead),
            _ => Err("this state dont exists".to_string())
        }
    }
}

#[derive(Debug, serde::Serialize)]
pub struct State {
    pub id: i32,
    pub name: StateEnum
}