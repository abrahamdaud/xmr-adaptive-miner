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
#[command(
    name = "xmr-adaptive-miner",
    author = "abrahamdaud",
    version,
    about = "Adaptive Monero RandomX miner with anti-freeze and multi-pool support"
)]
struct Args {
    /// Path to configuration file
    #[arg(short, long, default_value = "config.toml")]
    config: String,

    /// Override wallet address (takes precedence over config file)
    #[arg(long)]
    wallet: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize structured logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let args = Args::parse();
    info!("XMR Adaptive Miner starting");

    // -------------------------------------------------------
    // 1. Load configuration
    // -------------------------------------------------------
    let mut cfg = config::load(&args.config)?;
    if let Some(w) = args.wallet {
        cfg.wallet.address = w;
    }

    // -------------------------------------------------------
    // 2. Strict wallet validation (fail fast)
    // -------------------------------------------------------
    wallet::validate_strict(&cfg.wallet.address)?;
    info!("Wallet address cryptographically validated");

    // -------------------------------------------------------
    // 3. Hardware auto-profiling
    // -------------------------------------------------------
    let profile = hardware::detect_and_profile(&cfg.hardware)?;
    info!(
        "Hardware profile selected: {:?} | threads={} | huge_pages={} | numa_nodes={}",
        profile.profile,
        profile.recommended_threads,
        profile.use_huge_pages,
        profile.numa_nodes
    );

    // -------------------------------------------------------
    // 4. Shared control state (used by anti-freeze + workers)
    // -------------------------------------------------------
    let control = Arc::new(anti_freeze::MinerControlState::new());

    // -------------------------------------------------------
    // 5. Start anti-freeze watchdog (Control Plane)
    // -------------------------------------------------------
    let watchdog_handle = tokio::spawn(anti_freeze::run_watchdog(
        Arc::clone(&control),
        cfg.anti_freeze.clone(),
        profile.clone(),
    ));

    // -------------------------------------------------------
    // 6. Multi-pool manager (Control Plane)
    // -------------------------------------------------------
    let pool_mgr = pool::manager::PoolManager::new(cfg.pools.clone()).await?;
    info!("Pool manager initialized with {} configured nodes", cfg.pools.nodes.len());

    // -------------------------------------------------------
    // 7. Launch Compute Plane workers
    // -------------------------------------------------------
    let worker_handles = randomx::spawn_workers(
        profile,
        Arc::clone(&control),
        pool_mgr.job_receiver(),
    )?;
    info!("Spawned {} compute workers", worker_handles.len());

    // -------------------------------------------------------
    // 8. Wait for Ctrl-C then shut down cleanly
    // -------------------------------------------------------
    tokio::signal::ctrl_c().await?;
    info!("Shutdown signal received — stopping workers");

    control.running.store(false, std::sync::atomic::Ordering::SeqCst);

    // Give workers a moment to exit their loops
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    watchdog_handle.abort();

    info!("XMR Adaptive Miner stopped cleanly");
    Ok(())
}
