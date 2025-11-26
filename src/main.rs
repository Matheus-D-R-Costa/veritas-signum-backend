mod application;
mod config;
mod domain;
mod infrastructure;
mod interface;
mod worker;

use axum::extract::DefaultBodyLimit;
use dotenvy::dotenv;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;
use crate::infrastructure::persistence::database::Db;
use crate::infrastructure::persistence::mongo_proof_repository::MongoProofRepository;
use crate::infrastructure::persistence::mongo_user_repository::MongoUserRepository;
use crate::interface::routes::create_router;
use crate::interface::state::AppState;

use axum::middleware::from_fn;

async fn log_middleware(
    req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> impl axum::response::IntoResponse {
    tracing::info!("Incoming request → {} {}", req.method(), req.uri().path());
    next.run(req).await
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "veritas_signum_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Veritas Signum: Initializing Backend...");

    let config = Config::from_env();

    let db = Db::new(&config.mongodb_uri, &config.db_name).await;

    db.ensure_indexes().await;

    let user_repo = Arc::new(MongoUserRepository::new(&db.database));
    let proof_repo = Arc::new(MongoProofRepository::new(&db.database));

    let state = AppState {
        user_repo: user_repo.clone(),
        proof_repo: proof_repo.clone(),
        config: config.clone(),
    };

    let worker_proof_repo = proof_repo.clone();
    let worker_config = config.clone();

    let (shutdown_tx, _) = tokio::sync::broadcast::channel(1);
    let worker_rx = shutdown_tx.subscribe();

    let worker_handle = tokio::spawn(async move {
        let worker = crate::worker::Worker::new(worker_proof_repo, worker_config);
        worker.run(worker_rx).await;
    });

    let cors = CorsLayer::permissive();

    let app = create_router(state)
        .layer(from_fn(log_middleware))
        .layer(DefaultBodyLimit::max(100 * 1024 * 1024))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(TimeoutLayer::new(Duration::from_secs(10)))
                .layer(cors)
        );

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("API listening on {}", addr);
    let listener = TcpListener::bind(addr).await.unwrap();
    tracing::info!("Starting Axum server");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();

    tracing::info!("Backend received shutdown signal. Stopping Worker...");
    let _ = shutdown_tx.send(());
    let _ = worker_handle.await;
    tracing::info!("Backend shutdown complete.");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
