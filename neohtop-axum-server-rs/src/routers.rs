
use axum::{Router, routing::{get, post}};
use tower_http::cors::CorsLayer;
use tower_http::cors::{AllowOrigin, AllowMethods, AllowHeaders};
use crate::{handlers::{get_processes_entry_handler,post_kill_process_handler,get_platform_handler}, state::AppState};

pub fn create_global_router(state:AppState) -> Router {
    Router::new()
    .nest("/v1", 
        Router::new()
            .route("/process/info",get(get_processes_entry_handler) )
            .route("/process/kill",post(post_kill_process_handler) )
            .route("/platform", get(get_platform_handler))
            
    )
    .layer(
        CorsLayer::new()
        .allow_origin(AllowOrigin::any())
        .allow_methods(AllowMethods::any())
        .allow_headers(AllowHeaders::any())
    )
    .with_state(state)
}