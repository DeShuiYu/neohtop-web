mod state;
mod routers;
mod handlers;
mod monitoring;

use axum;
use routers::create_global_router;
use tracing::info;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                format!("{}=debug,axum=debug", env!("CARGO_CRATE_NAME")).into()
            }),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(true)
                .with_line_number(true)
                .pretty(),
        )
        .init();

    let app_state = state::AppState::new();
    let app_routers = create_global_router(app_state);
    let app_listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    info!("Server listening on {}", app_listener.local_addr().unwrap());
    axum::serve(app_listener, app_routers).await.unwrap();
}
