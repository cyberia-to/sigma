mod app;
mod data;
mod db;
mod event;
mod history;
mod movement;
mod price;
mod refresh;
mod ui;
mod web;

use anyhow::Result;
use crossterm::{
    execute,
    event::{EnableBracketedPaste, DisableBracketedPaste},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::stdout;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc;

use app::App;
use data::position::load_positions;
use price::cache::PriceCache;
use price::{coingecko, eth, lighter, nock};
use refresh::Targets;

/// `sigma [--db dir] [csv]` is the terminal; `sigma serve [--port N] [--db dir]
/// [csv]` is the same portfolio as a page on localhost. The database is a
/// directory of the owner, `~/my-sigma` when none is named.
#[tokio::main]
async fn main() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("serve") {
        args.remove(0);
        let data_path = db::from_args(&mut args).map_err(anyhow::Error::msg)?;
        return web::serve(args, data_path).await;
    }
    let data_path = db::from_args(&mut args).map_err(anyhow::Error::msg)?;
    tui(data_path).await
}

async fn tui(data_path: PathBuf) -> Result<()> {
    let positions = load_positions(&data_path)?;
    let price_cache = PriceCache::load_from_disk();

    let mut app = App::new(positions, price_cache, data_path);
    let targets = Targets::from_positions(&app.positions);

    // Fetch lighter balances at startup (fast, ~0.5s)
    match lighter::fetch_lighter_balances(&targets.lighter).await {
        Ok(overrides) if !overrides.is_empty() => {
            app.apply_balance_overrides(overrides);
        }
        Err(e) => app.status_message = format!("Lighter: {}", e),
        _ => {}
    }
    // Fetch NOCK on-chain balances at startup
    match nock::fetch_nock_balances(&targets.nock).await {
        Ok(overrides) if !overrides.is_empty() => {
            app.apply_balance_overrides(overrides);
        }
        Err(e) => app.status_message = format!("NOCK: {}", e),
        _ => {}
    }
    // Fetch ETH + ERC-20 balances at startup (one batched RPC call)
    match eth::fetch_eth_balances(&targets.eth).await {
        Ok(overrides) if !overrides.is_empty() => {
            app.apply_balance_overrides(overrides);
        }
        Err(e) => app.status_message = format!("ETH: {}", e),
        _ => {}
    }

    // Price update channel (capacity 32 to never block)
    let (price_tx, mut price_rx) = mpsc::channel::<Result<Vec<coingecko::PriceData>, String>>(32);
    // Balance channel
    let (bal_tx, mut bal_rx) = mpsc::channel::<Vec<lighter::BalanceOverride>>(16);

    // Background refresh every three hours
    let bg_targets = targets.clone();
    let price_tx_bg = price_tx.clone();
    let bal_tx_bg = bal_tx.clone();
    tokio::spawn(async move {
        loop {
            refresh::prices(&bg_targets, &price_tx_bg).await;
            refresh::balances(&bg_targets, &price_tx_bg, &bal_tx_bg, false).await;
            tokio::time::sleep(Duration::from_secs(3 * 3600)).await;
        }
    });

    // Terminal setup
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, EnableBracketedPaste)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Main loop
    let tick_rate = Duration::from_millis(250);

    loop {
        terminal.draw(|frame| ui::render(frame, &mut app))?;

        match event::poll_event(tick_rate)? {
            event::AppEvent::Keys(keys) => {
                for key in keys {
                    app.handle_key(key);
                }
            }
            event::AppEvent::Paste(text) => app.handle_paste(&text),
            event::AppEvent::Tick => {}
        }

        // Check for price updates (drain all pending)
        while let Ok(result) = price_rx.try_recv() {
            match result {
                Ok(prices) => app.update_prices(prices),
                Err(e) => app.status_message = format!("Error: {}", e),
            }
        }

        // Check for balance updates
        while let Ok(overrides) = bal_rx.try_recv() {
            app.apply_balance_overrides(overrides);
        }

        // Manual refresh (p): prices, then balances
        if app.price_refresh_requested {
            app.price_refresh_requested = false;
            let t = targets.clone();
            let tx = price_tx.clone();
            let btx = bal_tx.clone();
            tokio::spawn(async move {
                refresh::prices(&t, &tx).await;
                refresh::balances(&t, &tx, &btx, false).await;
            });
        }

        // Manual balance-only refresh (b): lighter / NOCK / ETH / KAS / TAO / L1 / GNK / QTC / ICP / NOID / ERGO / BTC, no price fetch
        if app.balance_refresh_requested {
            app.balance_refresh_requested = false;
            let t = targets.clone();
            let tx = price_tx.clone();
            let btx = bal_tx.clone();
            tokio::spawn(async move {
                refresh::balances(&t, &tx, &btx, true).await;
            });
        }

        if !app.running {
            break;
        }
    }

    // Cleanup
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), DisableBracketedPaste, LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
