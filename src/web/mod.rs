use std::sync::Arc;
use anyhow::Result;
use axum::{
    Router,
    routing::{get, post},
    response::Html,
    Json,
    extract::State,
};
use serde::Serialize;
use tracing::info;

use crate::core::config::Config;
use crate::core::database::Database;
use crate::core::dispatcher::Dispatcher;
use crate::core::loader::ModuleLoader;

pub struct AppState {
    pub config: Config,
    pub db: Database,
    pub dispatcher: Arc<Dispatcher>,
    pub loader: Arc<tokio::sync::RwLock<ModuleLoader>>,
}

pub struct WebServer {
    enabled: bool,
    port: u16,
    state: Arc<AppState>,
}

#[derive(Serialize)]
struct StatusResponse {
    status: String,
    version: String,
    modules_count: usize,
    commands_count: usize,
}

#[derive(Serialize)]
struct ModuleInfo {
    name: String,
    version: String,
    author: String,
    commands: Vec<String>,
}

impl WebServer {
    pub fn new(
        config: Config,
        db: Database,
        dispatcher: Arc<Dispatcher>,
        loader: Arc<tokio::sync::RwLock<ModuleLoader>>,
    ) -> Self {
        Self {
            enabled: config.web_enabled,
            port: config.web_port,
            state: Arc::new(AppState { config, db, dispatcher, loader }),
        }
    }

    pub async fn start(&self) -> Result<()> {
        if !self.enabled {
            info!("Web interface is disabled");
            return Ok(());
        }

        let app = Router::new()
            .route("/", get(Self::index_handler))
            .route("/api/status", get(Self::status_handler))
            .route("/api/modules", get(Self::modules_handler))
            .route("/api/commands", get(Self::commands_handler))
            .route("/api/restart", post(Self::restart_handler))
            .with_state(self.state.clone());

        let addr = format!("0.0.0.0:{}", self.port);
        info!("Web interface starting on http://{}", addr);

        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(listener, app).await?;

        Ok(())
    }

    async fn index_handler() -> Html<&'static str> {
        Html(include_str!("../templates/index.html"))
    }

    async fn status_handler(
        State(state): State<Arc<AppState>>,
    ) -> Json<StatusResponse> {
        let loader = state.loader.read().await;
        let cmds = state.dispatcher.list_commands().await;
        
        Json(StatusResponse {
            status: "running".into(),
            version: "3.0.0".into(),
            modules_count: loader.list_modules().len(),
            commands_count: cmds.len(),
        })
    }

    async fn modules_handler(
        State(state): State<Arc<AppState>>,
    ) -> Json<Vec<ModuleInfo>> {
        let loader = state.loader.read().await;
        let result: Vec<ModuleInfo> = loader.list_modules().iter().map(|m| {
            ModuleInfo {
                name: m.name.clone(),
                version: m.version.clone(),
                author: m.author.clone(),
                commands: m.commands.clone(),
            }
        }).collect();
        Json(result)
    }

    async fn commands_handler(
        State(state): State<Arc<AppState>>,
    ) -> Json<Vec<crate::core::dispatcher::CommandMeta>> {
        let cmds = state.dispatcher.list_commands().await;
        Json(cmds)
    }

    async fn restart_handler() -> Json<serde_json::Value> {
        Json(serde_json::json!({"status": "restarting"}))
    }
}
