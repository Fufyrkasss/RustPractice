use axum::response::Html;

pub async fn requests_handler() -> Html<&'static str> {
    Html(include_str!("../private_html/requests/requests.html"))
}