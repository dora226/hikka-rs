use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use tokio::sync::RwLock;
use tracing::{info, error};

use hikka::core::config::Config;
use hikka::core::client::HikkaClient;
use hikka::core::database::Database;
use hikka::core::dispatcher::Dispatcher;
use hikka::core::loader::ModuleLoader;
use hikka::core::inline::InlineManager;
use hikka::modules;
use hikka::web::WebServer;

#[derive(Parser, Debug)]
#[command(name = "hikka", version = "3.0.0", about = "Modern Telegram Userbot")]
struct Args {
    #[arg(long, default_value = "config.json")]
    config: String,

    #[arg(long)]
    bot_token: Option<String>,

    #[arg(long)]
    phone: Option<String>,

    #[arg(long, default_value_t = false)]
    no_web: bool,

    #[arg(long, default_value_t = false)]
    root: bool,

    #[arg(long)]
    api_id: Option<i32>,

    #[arg(long)]
    api_hash: Option<String>,

    #[arg(long, default_value_t = false)]
    env: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(true)
        .init();

    let args = Args::parse();
    print_banner();

    let config_path = PathBuf::from(&args.config);
    let mut config = Config::load(&config_path)?;

    // CLI overrides
    if let Some(token) = args.bot_token { config.bot_token = Some(token); }
    if let Some(phone) = args.phone { config.phone = Some(phone); }
    if let Some(api_id) = args.api_id { config.api_id = api_id; }
    if let Some(api_hash) = args.api_hash { config.api_hash = api_hash; }
    if args.no_web { config.web_enabled = false; }
    if args.root { config.data_dir = PathBuf::from("."); }

    // Env var overrides
    if args.env {
        if let Ok(v) = std::env::var("API_ID") { config.api_id = v.parse()?; }
        if let Ok(v) = std::env::var("API_HASH") { config.api_hash = v; }
        if let Ok(v) = std::env::var("BOT_TOKEN") { config.bot_token = Some(v); }
        if let Ok(v) = std::env::var("PHONE") { config.phone = Some(v); }
    }

    config.validate()?;
    config.save(&config_path)?;

    info!("Config loaded from {:?}", config_path);
    info!("Data directory: {:?}", config.data_dir);

    // Initialize database
    let db_path = config.data_dir.join("hikka.db");
    let db = Arc::new(Database::open(&db_path)?);

    // Initialize dispatcher
    let dispatcher = Arc::new(Dispatcher::new(db.clone()));

    // Initialize module loader
    let loader = Arc::new(RwLock::new(
        ModuleLoader::new(db.clone(), dispatcher.clone())
    ));

    // Initialize inline bot
    let inline = InlineManager::new(&config);
    inline.start().await?;

    // Register built-in modules
    modules::register_builtins(
        &config,
        db.clone(),
        dispatcher.clone(),
        loader.clone(),
    ).await?;

    info!("Bot is ready! 🚀");
    info!("Commands loaded: {}", dispatcher.list_commands().await.len());

    // Start web server
    if config.web_enabled {
        let web = WebServer::new(
            config.clone(),
            (*db).clone(),
            dispatcher.clone(),
            loader.clone(),
        );
        tokio::spawn(async move {
            if let Err(e) = web.start().await {
                error!("Web server error: {}", e);
            }
        });
    }

    // Start the Telegram client
    let mut client = HikkaClient::new(config.clone(), db.clone());

    match client.start().await {
        Ok(()) => {
            info!("Connected and listening for messages");
            client.listen().await?;
        }
        Err(e) => {
            error!("Failed to start client: {}", e);
            info!("Running in headless mode (web + inline bot only)");
            loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
            }
        }
    }

    Ok(())
}

fn print_banner() {
    println!(r#"
                          _   _ _ _
                         | | | (_) |
  _ __   __ _ _ __   __ _| |_| |_| | ____
 | '_ \ / _` | '_ \ / _` | __| | | |/ /
 | | | | (_| | | | | (_| | |_| | |   <
 |_| |_|\__,_|_| |_|\__,_|\__|_|_|_|\_\

    • Version: 3.0.0
    • Rust rewrite with modern architecture
    • 🔒 WASM plugin system ready
    "#);
}
