use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use clap::Parser;
use std::{net::SocketAddr, path::PathBuf};
use uuid::Uuid;
use anyhow::Result;

use pwman_sync_core::EventLog;
use pwman_sync_filelog::FileEventLog;
use pwman_sync_proto::{PullQuery, PullResponse, PushRequest, PushResponse, WireEvent, API_VERSION};

#[derive(Clone)]
pub struct ServerState {
    base_dir: PathBuf,
}

#[derive(Parser, Debug)]
#[command(name="pwman-sync-server", about="Minimaler pwman Sync-Server (FileEventLog-basiert)")]
struct Args {
    #[arg(long, default_value = "/tmp/pwlog")]
    base: PathBuf,

    #[arg(long, default_value = "127.0.0.1:8080")]
    addr: SocketAddr,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let state = ServerState {
        base_dir: args.base.clone(),
    };

    let app = Router::new()
        .route("/v1/vaults/{vault}/events", get(pull_events))
        .route("/v1/vaults/{vault}/events", post(push_events))
        .with_state(state);

    println!("pwman-sync-server listening on http://{}", args.addr);

    let listener = tokio::net::TcpListener::bind(args.addr).await?;

    axum::serve(listener, app.into_make_service())
        .await?;

    Ok(())
}

#[axum::debug_handler]
async fn pull_events(
    State(st): State<ServerState>,
    Path(vault): Path<Uuid>,
    Query(q): Query<PullQuery>,
) -> Result<Json<PullResponse>, StatusCode> {
    let since = q.since;
    let limit = q.limit.unwrap_or(500) as usize;

    let log = FileEventLog::new(&st.base_dir);
    let mut evs = log.read_since(vault, since);
    if evs.len() > limit {
        evs.truncate(limit);
    }

    let wire: Vec<WireEvent> = evs.into_iter().map(Into::into).collect();
    let server_last = log.last_version(vault);
    let has_more = server_last > wire.last().map(|e| e.version).unwrap_or(since);

    Ok(Json(PullResponse::new(vault, wire, server_last, has_more)))
}

#[axum::debug_handler]
async fn push_events(
    State(st): State<ServerState>,
    Path(vault): Path<Uuid>,
    Json(body): Json<PushRequest>,
) -> Result<Json<PushResponse>, StatusCode> {
    if body.api_version.as_str() != API_VERSION {
        return Err(StatusCode::BAD_REQUEST);
    }
    if body.vault_id != vault {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut log = FileEventLog::new(&st.base_dir);
    for w in body.events {
        let ev = w.into(); // WireEvent -> core::Event
        log.append(ev).map_err(|_| StatusCode::CONFLICT)?;
    }

    Ok(Json(PushResponse {
        accepted_up_to: log.last_version(vault),
    }))
}
