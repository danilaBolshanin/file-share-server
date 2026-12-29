mod config;
mod domain;
mod dtos;
mod error;
mod extractors;
mod handlers;
mod repo;
mod router;
mod service;
mod utils;
use std::sync::Arc;

use axum::http::{
    HeaderValue, Method,
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
};
use dotenvy::dotenv;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio_cron_scheduler::{Job, JobScheduler};
use tower_http::cors::CorsLayer;
use tracing_subscriber::filter::LevelFilter;

use crate::{
    config::{Config, RuntimeConfig},
    router::create_router,
};

#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Arc<RuntimeConfig>,
    pub pool: PgPool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::DEBUG)
        .init();

    dotenv().ok();
    let config = Config::init()?;

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    let cors = CorsLayer::new()
        .allow_origin(config.cors_origin.parse::<HeaderValue>()?)
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE])
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::PUT]);

    let app_state = AppState {
        config: Arc::new(config.runtime),
        pool: pool.clone(),
    };

    let mut sched = JobScheduler::new().await.unwrap();
    let cron_pool = pool.clone();
    let job = Job::new_async("0 0 * * * *", {
        move |_, _| {
            let pool = cron_pool.clone();
            Box::pin(async move {
                match repo::files::delete_expired(&pool).await {
                    Ok(count) => println!("Deleted {count} expired file(s)"),
                    Err(err) => eprintln!("Error deleting expired files: {err:?}"),
                }
            })
        }
    })?;

    sched.add(job).await?;
    sched.start().await?;

    let app = create_router(app_state).layer(cors);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port)).await?;
    println!("Server is running on http://0.0.0.0:{}", config.port);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    sched.shutdown().await?;
    pool.close().await;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
