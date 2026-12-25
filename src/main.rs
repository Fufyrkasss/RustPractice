use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, post},
};
use std::sync::{Arc, Mutex};
use tower_http::services::ServeDir;

mod api;
mod db;
mod hash;
mod middleware_auth;
mod models;
mod token_auth;
mod handlers;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let state = models::state::AppState {
        conn: Arc::new(Mutex::new(db::connect().unwrap())),
    };
    db::init::init_db(&state.conn.lock().unwrap()).unwrap();

    let public_api_routes = Router::new()
        .route("/register", post(api::register::register_handler))
        .route("/login", post(api::login::login_handler))
        .route("/logout", post(api::logout::logout_handler));

    let user_api_routes = Router::new()
        .route("/me", get(api::user::get_current_user))
        .route("/dashboard_statistics", get(api::stats::get_dashboard_statistics_handler))
        .route("/get_all_equipment", get(api::equipment::get_all_equipment_handler))
        .route("/get_all_requests", get(api::request::get_all_requests_handler))
        .route("/create_request", post(api::request::create_request_handler))
        .route("/get_popular_reasons",get(api::report::get_popular_reasons_handler))
        .route("/get_status_percentile",get(api::report::get_status_percentile_handler))
        .layer(from_fn_with_state(
            state.clone(),
            middleware_auth::auth_user::user_middleware,
        ));

    let admin_api_routes = Router::new()
        .route("/get_all_users", get(api::user::get_all_users_handler))
        .route("/equipment", post(api::equipment::create_equipment_handler))
        .route("/get_all_rooms", get(api::room::get_all_rooms_handler))
        .route("/get_all_states", get(api::state::get_all_states_handler))
        .route("/get_all_equipment_users", get(api::equipment::get_all_equipment_users_handler))
        .route("/update_equipment_state", post(api::equipment::update_equipment_state_handler))
        .route("/update_request_status", post(api::request::update_request_status_handler))
        .route("/update_request_performer",post(api::request::update_request_performer_handler))
        .route("/update_request_comment",post(api::request::update_request_comment_handler))
        .layer(from_fn_with_state(
            state.clone(),
            middleware_auth::auth_admin::admin_middleware,
        ));
    
    let user_routes = Router::new()
        .route("/dashboard", get(handlers::dashboard::dashboard_handler))
        .route("/requests", get(handlers::requests::requests_handler))
        .route("/reports", get(handlers::reports::reports_handler))
        .route("/equipments", get(handlers::equipments::equipments_handler))
        .layer(from_fn_with_state(
            state.clone(),
            middleware_auth::auth_user::user_middleware,
        ));

    let public_routes = Router::new()
        .route("/sign_up", get(handlers::signup::sign_up_handler))
        .route("/log_in", get(handlers::login::login_handler));

    let app = public_routes
        .merge(user_routes)
        .merge(public_api_routes)
        .merge(user_api_routes)
        .merge(admin_api_routes)
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}