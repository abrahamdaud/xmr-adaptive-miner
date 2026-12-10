mod config;
mod hardware;
mod anti_freeze;
mod pool;
mod wallet;
mod randomx;
mod tui;

use clap::Parser;
use std::sync::Arc;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[derive(Parser, Debug)]
#[command(author, version, about = "Adaptive Monero RandomX miner")]
struct Args {
    /// Path to configuration file
    #[arg(short, long, default_value = "config.toml")]
    config: String,

    /// Override wallet address (takes precedence over config)
    #[arg(long)]
    wallet: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let args = Args::parse();
    info!("Starting XMR Adaptive Miner");

    // 1. Load & validate configuration + wallet
    let mut cfg = config::load(&args.config)?;
    if let Some(w) = args.wallet {
        cfg.wallet.address = w;
    }
    wallet::validate_strict(&cfg.wallet.address)?;
    info!("Wallet address validated successfully");

    // 2. Hardware auto-profiling (most critical for stability)
    let profile = hardware::detect_and_profile(&cfg.hardware)?;
    info!("Selected hardware profile: {:?}", profile);

    // 3. Shared control state for anti-freeze
    let control = Arc::new(anti_freeze::MinerControlState::new());

    // 4. Spawn anti-freeze watchdog (Control Plane)
    let watchdog = tokio::spawn(anti_freeze::run_watchdog(
        Arc::clone(&control),
        cfg.anti_freeze.clone(),
        profile.clone(),
    ));

    // 5. Multi-pool manager (Control Plane)
    let pool_mgr = pool::manager::PoolManager::new(cfg.pools.clone()).await?;

    // 6. Launch Compute Plane workers (native threads)
    //    (RandomX bridge still stubbed — production FFI comes next)
    let workers = randomx::spawn_workers(
        profile,
        Arc::clone(&control),
        pool_mgr.job_receiver(),
    )?;

    // 7. Optional TUI (non-blocking)
    // tui::run(...).await?;

    // Keep running until Ctrl-C
    tokio::signal::ctrl_c().await?;
    info!("Shutting down gracefully...");
    control.running.store(false, std::sync::atomic::Ordering::SeqCst);

    watchdog.abort();
    // join workers...

    Ok(())
}
