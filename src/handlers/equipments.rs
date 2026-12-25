use axum::response::Html;

pub async fn equipments_handler() -> Html<&'static str> {
    Html(include_str!("../private_html/equipments/equipments.html"))
}