use axum::response::Html;

pub async fn dashboard_handler() -> Html<&'static str> {
    Html(include_str!("../private_html/dashboard/dashboard.html"))
}