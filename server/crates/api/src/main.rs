use anyhow::Context;
use api::{AppEnv, AppState, Config};
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if std::env::args().any(|a| a == "--print-openapi") {
        println!("{}", api::openapi::spec_json());
        return Ok(());
    }

    let config = Config::from_env()?;
    init_tracing(config.env);

    let db = db::connect(&config.database_url)
        .await
        .context("connecting to database")?;
    db::MIGRATOR.run(&db).await.context("running migrations")?;

    let listener = tokio::net::TcpListener::bind(&config.bind_addr).await?;
    tracing::info!(addr = %config.bind_addr, env = ?config.env, "listening");

    let state = AppState::from_config(db, config)?;
    spawn_media_gc(state.clone());
    spawn_push_dispatcher(state.clone());
    axum::serve(
        listener,
        api::app(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}

/// Hourly: delete uploads nothing references (plan 06.5).
fn spawn_media_gc(state: AppState) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match api::routes::media::collect_garbage(&state).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(removed = n, "media garbage collected"),
                Err(e) => tracing::error!(error = %e, "media garbage collection failed"),
            }
        }
    });
}

/// Every 2 s: push new notifications (plan 13.2).
fn spawn_push_dispatcher(state: AppState) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(2));
        loop {
            tick.tick().await;
            if let Err(e) = api::push::dispatch_once(&state).await {
                tracing::error!(error = %e, "push dispatch failed");
            }
        }
    });
}

fn init_tracing(env: AppEnv) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into());
    if env == AppEnv::Dev {
        fmt().with_env_filter(filter).init();
    } else {
        fmt().json().with_env_filter(filter).init();
    }
}

async fn shutdown_signal() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.expect("ctrl-c handler") };
    #[cfg(unix)]
    let term = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
    tracing::info!("shutting down");
}
