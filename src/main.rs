use clap::Parser;
use tracing_subscriber::EnvFilter;

mod lawapi;
mod lawapi_model;
mod mcp;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// MCPサーバをstdioで起動
    #[arg(long, default_value_t = true)]
    server: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ログ初期化
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let args = Args::parse();

    if args.server {
        return mcp::run_stdio_server().await;
    }

    Ok(())
}
