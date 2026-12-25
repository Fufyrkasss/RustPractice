use axum::response::Html;

pub async fn reports_handler() -> Html<&'static str> {
    Html(include_str!("../private_html/reports/reports.html"))
}