//! The portfolio as a page on localhost: `sigma serve [--port N] [csv]`.
//!
//! The page is the terminal's screen in a browser: the same rows, the same
//! numbers, the same keys. Everything is computed here, by the code the
//! terminal uses; the page only draws what `/api/state` hands it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use anyhow::{anyhow, Context, Result};
use axum::extract::{Query, Request, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::mpsc;

use crate::app::{explorer_url, App, LiqFilter};
use crate::data::portfolio::{
    aggregate_by_liquidity, aggregate_by_strategy, aggregate_by_token, filter_indices,
    positions_by_source, AggRow, SourceRow,
};
use crate::data::position::{load_positions, normalize_strategies, save_positions, today, Kind, Liquidity, Position, Unlock};
use crate::history;
use crate::movement;
use crate::price::cache::PriceCache;
use crate::price::lighter::BalanceOverride;
use crate::refresh::{self, Targets};
use crate::ui::aggregation::format_number_with_commas;
use crate::ui::{dashboard, table};

pub const DEFAULT_PORT: u16 = 7777;

/// Between repricings: every hour gives the history a point.
const REFRESH_EVERY: chrono::Duration = chrono::Duration::hours(1);
/// Collections of NFTs move slowly and their source is stingy: once a day on
/// the beat, and whenever the owner asks for a refresh.
const NFT_EVERY: chrono::Duration = chrono::Duration::hours(24);
/// When the ETH price did not arrive (no network yet), try again soon.
const RETRY_AFTER: chrono::Duration = chrono::Duration::minutes(5);
/// No refresh may hold the service longer than this.
const REFRESH_LIMIT: Duration = Duration::from_secs(20 * 60);

const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_JS: &str = include_str!("../web/app.js");
const STYLE_CSS: &str = include_str!("../web/style.css");
const SOURCE_HTML: &str = include_str!("../web/source.html");
const SOURCE_JS: &str = include_str!("../web/source.js");

type OverrideKey = (String, String, Option<String>);

struct Inner {
    app: App,
    /// Bumps whenever rows are added, removed, reordered or reloaded: an
    /// operation names a row by its index, and the index is only good for
    /// the list the page last saw.
    rev: u64,
    csv_mtime: Option<SystemTime>,
    /// Balances read from outside, kept to lay over a reloaded file.
    overrides: HashMap<OverrideKey, (Decimal, DateTime<Utc>, Option<String>)>,
    /// Errors of the running or the last refresh.
    errors: Vec<String>,
    busy: Option<&'static str>,
    next_due: DateTime<Utc>,
    /// When the beat next asks for the prices of NFT collections.
    nft_due: DateTime<Utc>,
}

struct Shared {
    inner: Mutex<Inner>,
    port: u16,
}

impl Shared {
    /// A panic elsewhere must not take the page down with it.
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn log(msg: &str) {
    eprintln!("{} {}", Utc::now().format("%Y-%m-%d %H:%M:%S"), msg);
}

/// The file as it stood before the day's first change, in `backup/` of the database:
/// a page makes a delete one key and a `y` away.
fn backup_once_a_day(path: &Path) {
    let dir = crate::db::file("backup");
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("positions");
    let to = dir.join(format!("{}-{}.csv", stem, Utc::now().format("%Y-%m-%d")));
    if to.exists() || !path.exists() {
        return;
    }
    if std::fs::create_dir_all(&dir).is_ok() && std::fs::copy(path, &to).is_ok() {
        log(&format!("kept {}", to.display()));
    }
}

impl Inner {
    /// Write what all positions are worth now as the next point of the history.
    fn keep_history(&mut self) {
        self.read_horizons();
        let Some(path) = history::path_for(&self.app.data_path) else { return };
        let point = history::Point {
            time: Utc::now(),
            usd: self.app.positions.iter().map(|p| p.valuation_usd).sum(),
            eth: self.app.positions.iter().map(|p| p.valuation_eth).sum(),
            btc: None,
        };
        let btc_usd = self.app.price_cache.prices.get("BTC").map(|e| e.usd).unwrap_or(Decimal::ZERO);
        let point = history::Point {
            btc: (btc_usd != Decimal::ZERO).then(|| point.usd / btc_usd),
            ..point
        };
        if let Err(e) = history::append(&path, &point) {
            self.errors.push(format!("History not written: {}", e));
        }
        // The same moment, position by position: the history of a filter.
        if let Some(parts) = history::parts_path_for(&self.app.data_path) {
            // The line of the whole is written to the second: the parts carry that time.
            let time = DateTime::from_timestamp(point.time.timestamp(), 0).unwrap_or(point.time);
            if let Err(e) = history::append_parts(&parts, time, &self.app.positions) {
                self.errors.push(format!("History of the positions not written: {}", e));
            }
        }
    }

    fn mtime(&self) -> Option<SystemTime> {
        std::fs::metadata(&self.app.data_path).and_then(|m| m.modified()).ok()
    }

    fn say(&mut self, msg: String) {
        log(&msg);
        self.app.status_message = msg;
    }

    /// Cached prices onto the rows, where there is an ETH price to value by.
    fn apply_cached_prices(&mut self) {
        let eth_usd = self.app.eth_usd_price;
        if eth_usd == Decimal::ZERO {
            return;
        }
        for p in &mut self.app.positions {
            if let Some(price) = self.app.price_cache.get_price_eth(&p.token) {
                p.price_eth = price;
            }
            p.recalculate(eth_usd);
        }
    }

    /// One change of an amount into the log of movements.
    fn moved(&mut self, source: &str, token: &str, neuron: &str, delta: Decimal, price_eth: Decimal, how: &str) {
        if delta == Decimal::ZERO {
            return;
        }
        let eth = delta * price_eth;
        let movement = movement::Movement {
            time: Utc::now(),
            source: source.to_string(),
            token: token.to_string(),
            neuron: neuron.to_string(),
            delta,
            usd: eth * self.app.eth_usd_price,
            eth,
            how: how.to_string(),
        };
        if let Err(e) = movement::append(&movement::path(), &movement) {
            self.errors.push(format!("Movement not written: {}", e));
        }
    }

    /// The horizon of each position as today reads it off the day of unlock.
    fn read_horizons(&mut self) {
        let today = today();
        for p in &mut self.app.positions {
            p.liquidity = p.unlock.horizon(today);
        }
    }

    fn apply_balances(&mut self, overrides: Vec<BalanceOverride>) {
        let now = Utc::now();
        let before: Vec<Decimal> = self.app.positions.iter().map(|p| p.amount).collect();
        for o in &overrides {
            self.overrides
                .insert((o.strategy.clone(), o.neuron.clone(), o.token.clone()), (o.amount, now, o.note.clone()));
        }
        self.app.apply_balance_overrides(overrides);
        // What a reader saw change is a movement; the first reading of a
        // position this run is compared with the file, so nothing is lost
        // while the service was down.
        let changed: Vec<(String, String, String, Decimal, Decimal)> = self
            .app
            .positions
            .iter()
            .zip(&before)
            .filter(|(p, old)| p.amount != **old)
            .map(|(p, old)| (p.source.clone(), p.token.clone(), p.neuron.clone(), p.amount - *old, p.price_eth))
            .collect();
        for (source, token, neuron, delta, price) in changed {
            self.moved(&source, &token, &neuron, delta, price, "chain");
        }
        log(&self.app.status_message);
    }

    /// Pick up a file another hand changed (the terminal, an editor).
    fn sync_from_disk(&mut self) {
        let seen = self.mtime();
        if seen == self.csv_mtime {
            return;
        }
        self.csv_mtime = seen;
        match load_positions(&self.app.data_path) {
            Ok(positions) => {
                self.app.positions = positions;
                self.apply_cached_prices();
                let known: Vec<BalanceOverride> = self
                    .overrides
                    .iter()
                    .map(|((strategy, neuron, token), (amount, _, note))| BalanceOverride {
                        strategy: strategy.clone(),
                        neuron: neuron.clone(),
                        token: token.clone(),
                        amount: *amount,
                        note: note.clone(),
                    })
                    .collect();
                self.app.apply_balance_overrides(known);
                self.rev += 1;
                self.say("Reloaded from disk".to_string());
            }
            Err(e) => self.say(format!("Reload failed: {:#}", e)),
        }
    }

    fn save(&mut self) -> Result<(), Refusal> {
        backup_once_a_day(&self.app.data_path);
        save_positions(&self.app.data_path, &self.app.positions)
            .map_err(|e| Refusal::server(format!("Save failed: {:#}", e)))?;
        self.csv_mtime = self.mtime();
        Ok(())
    }
}

// ---------------------------------------------------------------- state

fn parse_liq(s: &str) -> LiqFilter {
    match s {
        "liquid" => LiqFilter::Liquid,
        "illiquid" => LiqFilter::Illiquid,
        _ => LiqFilter::All,
    }
}

/// First eight and last six characters of a long address, as the terminal.
fn short(s: &str) -> String {
    let s = s.trim();
    if s.is_empty() || s == "todo" {
        return String::new();
    }
    let n = s.chars().count();
    if n <= 16 {
        return s.to_string();
    }
    let head: String = s.chars().take(8).collect();
    let tail: String = s.chars().skip(n - 6).collect();
    format!("{}..{}", head, tail)
}

fn fmt2(d: Decimal) -> String {
    format_number_with_commas(d.to_string().parse().unwrap_or(0.0), 2)
}

/// What the page counts worth in — `?unit=usd|btc|eth`; dollars when not said.
#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Usd,
    Btc,
    Eth,
}

impl Unit {
    fn parse(s: &str) -> Unit {
        match s.to_lowercase().as_str() {
            "btc" => Unit::Btc,
            "eth" => Unit::Eth,
            _ => Unit::Usd,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Unit::Usd => "usd",
            Unit::Btc => "btc",
            Unit::Eth => "eth",
        }
    }
}

/// Writes a worth in the unit the page asked for. A worth is kept in ETH and
/// USD; bitcoins come of the dollars by the price of BTC in the cache, and
/// are a dash while there is none.
#[derive(Clone, Copy)]
struct Money {
    unit: Unit,
    btc_usd: Decimal,
}

impl Money {
    fn btc(&self, usd: Decimal) -> Option<f64> {
        if self.btc_usd == Decimal::ZERO {
            return None;
        }
        (usd / self.btc_usd).to_string().parse().ok()
    }

    /// The valuation of a row.
    fn worth(&self, eth: Decimal, usd: Decimal) -> String {
        match self.unit {
            Unit::Usd => table::format_usd(usd),
            Unit::Eth => format!("Ξ{}", table::format_eth(eth)),
            Unit::Btc => self.btc(usd).map_or("-".into(), |v| format!("₿{}", format_number_with_commas(v, 4))),
        }
    }

    /// The valuation of a group of rows.
    fn sum(&self, eth: Decimal, usd: Decimal) -> String {
        match self.unit {
            Unit::Usd => format!("${}", fmt2(usd)),
            Unit::Eth => format!("Ξ{}", fmt2(eth)),
            Unit::Btc => self.btc(usd).map_or("-".into(), |v| format!("₿{}", format_number_with_commas(v, 4))),
        }
    }

    /// The price of one token.
    fn price(&self, eth: Decimal, usd: Decimal) -> String {
        match self.unit {
            Unit::Usd => table::format_price_usd(usd),
            Unit::Eth if eth == Decimal::ZERO => "-".into(),
            Unit::Eth => format!("Ξ{}", table::format_price_eth(eth)),
            Unit::Btc if usd == Decimal::ZERO => "-".into(),
            Unit::Btc => self.btc(usd).map_or("-".into(), |v| format!("₿{:.8}", v)),
        }
    }

    /// The worth of everything shown, as each unit names it.
    fn total(&self, unit: Unit, eth: Decimal, usd: Decimal) -> String {
        match unit {
            Unit::Usd => dashboard::format_usd(usd),
            Unit::Eth => format!("{:.2} ETH", eth),
            Unit::Btc => self.btc(usd).map_or("- BTC".into(), |v| format!("{:.4} BTC", v)),
        }
    }
}

/// A part of a whole, in percent, as a number the page draws by.
fn share(part: Decimal, whole: Decimal) -> f64 {
    if whole == Decimal::ZERO {
        return 0.0;
    }
    (part / whole * Decimal::from(100)).round_dp(3).to_string().parse().unwrap_or(0.0)
}

fn agg_json(rows: &[AggRow], money: Money) -> Vec<Value> {
    rows.iter()
        .map(|r| {
            json!({
                "label": r.label,
                "val": money.sum(r.total_eth, r.total_usd),
                "pct": format!("{:.1}%", r.pct),
                "share": r.pct.round_dp(3).to_string().parse::<f64>().unwrap_or(0.0),
                "count": r.count,
            })
        })
        .collect()
}

/// Where a row's amount is read from, when it is read and not typed.
fn tracked(t: &Targets, p: &Position) -> Option<&'static str> {
    let pair = (p.strategy.clone(), p.neuron.clone());
    if t.lighter.contains(&pair) {
        return Some("lighter");
    }
    if p.token == "NOCK" && t.nock.contains(&pair) {
        return Some("nockblocks");
    }
    if p.token == "BTC" && t.btc.contains(&pair) {
        return Some("bitcoin");
    }
    if p.token == "KAS" && t.kas.contains(&pair) {
        return Some("kaspa");
    }
    if p.token == "ICP" && t.icp.contains(&pair) {
        return Some("internet computer");
    }
    if p.token == "NOID" && t.noid.contains(&pair) {
        return Some("parano1d");
    }
    if p.token == "QTC" && t.qtc.contains(&pair) {
        return Some("qubitcoin");
    }
    if p.token == "TAO" && t.tao.contains(&pair) {
        return Some("bittensor");
    }
    let triple = (p.token.clone(), p.strategy.clone(), p.neuron.clone());
    if t.ergo.contains(&triple) {
        return Some("ergo");
    }
    if t.cosmos.contains(&triple) {
        return Some("cosmos");
    }
    if t.eth.contains(&triple) {
        return Some("ethereum");
    }
    None
}

fn state_json(inner: &Inner, q: &str, liq: LiqFilter, unit: Unit) -> Value {
    let app = &inner.app;
    let money = Money {
        unit,
        btc_usd: app.price_cache.prices.get("BTC").map(|e| e.usd).unwrap_or(Decimal::ZERO),
    };
    let now = Utc::now();
    let targets = Targets::from_positions(&app.positions);
    // The page shows the largest valuation first; rows of one valuation keep
    // the order of the file. A row is still addressed by its place in the file.
    let mut indices = filter_indices(&app.positions, q, liq);
    indices.sort_by(|&a, &b| app.positions[b].valuation_usd.cmp(&app.positions[a].valuation_usd));

    // The price of a row as the page shows it, its age, and whether that age
    // is more than a day.
    let price_of = |p: &Position, money: Money| -> (String, String, bool) {
        let cached = app.price_cache.prices.get(&p.token);
        let (price, age) = match cached {
            Some(e) => (money.price(e.eth, e.usd), table::format_age(now, e.updated_at)),
            None if p.price_eth != Decimal::ZERO => {
                (money.price(p.price_eth, p.price_eth * app.eth_usd_price), "-".to_string())
            }
            None => ("-".to_string(), "-".to_string()),
        };
        let stale = cached.is_none_or(|e| now - e.updated_at > chrono::Duration::days(1));
        (price, age, stale)
    };

    // The widest text of each column over the whole file, in characters. The
    // page sizes its columns by these and not by the rows it shows, so a
    // filter does not move them.
    let mut widths: BTreeMap<&str, usize> = BTreeMap::new();
    let mut widen = |column: &'static str, text: &str| {
        let slot = widths.entry(column).or_insert(0);
        *slot = (*slot).max(text.chars().count());
    };
    for p in &app.positions {
        widen("source", &p.source);
        widen("token", &p.token);
        widen("strategy", &p.strategies().collect::<Vec<_>>().join(", "));
        widen("amount", &table::format_amount(p.amount));
        // The price and the valuation are as wide as the widest of the three
        // units: taking another unit moves no column either.
        for unit in [Unit::Usd, Unit::Btc, Unit::Eth] {
            let money = Money { unit, ..money };
            widen("val", &money.worth(p.valuation_eth, p.valuation_usd));
        }
        widen("neuron", &short(&p.neuron));
    }

    // A token has one price, however many positions hold it: the panel of
    // the tokens shows it and its age, the positions do not.
    let mut by_token = agg_json(&aggregate_by_token(&app.positions), money);
    for row in by_token.iter_mut() {
        let label = row["label"].as_str().unwrap_or_default().to_string();
        let Some(p) = app.positions.iter().find(|p| p.token.eq_ignore_ascii_case(&label)) else { continue };
        let (price, age, stale) = price_of(p, money);
        row["price"] = json!(price);
        row["age"] = json!(age);
        row["stale"] = json!(stale);
    }

    let mut total_eth = Decimal::ZERO;
    let mut total_usd = Decimal::ZERO;
    let rows: Vec<Value> = indices
        .iter()
        .map(|&i| {
            let p = &app.positions[i];
            total_eth += p.valuation_eth;
            total_usd += p.valuation_usd;


            let source = tracked(&targets, p);
            let read = inner
                .overrides
                .get(&(p.strategy.clone(), p.neuron.clone(), Some(p.token.clone())))
                .or_else(|| inner.overrides.get(&(p.strategy.clone(), p.neuron.clone(), None)))
                .map(|(_, at, note)| (at.to_rfc3339(), note.clone()));

            json!({
                "i": i,
                "source": p.source,
                "token": p.token,
                "kind": p.kind.as_str(),
                "unlock": p.unlock.as_field(),
                "liquidity": p.liquidity.as_str(),
                "strategies": p.strategies().collect::<Vec<_>>(),
                "amount": table::format_amount(p.amount),
                "amount_raw": p.amount.normalize().to_string(),
                "val": money.worth(p.valuation_eth, p.valuation_usd),
                "usd": p.valuation_usd.round_dp(2).to_string().parse::<f64>().unwrap_or(0.0),
                "neuron": p.neuron,
                "neuron_short": short(&p.neuron),
                "explorer": explorer_url(&p.token, &p.neuron),
                "osx": p.osx,
                "android": p.android,
                "chrome": p.chrome,
                "terminal": p.terminal,
                "tracked": source,
                "read_at": read.as_ref().map(|(at, _)| at),
                "read_note": read.as_ref().and_then(|(_, note)| note.as_ref()),
            })
        })
        .collect();

    let by_source: Vec<Value> = positions_by_source(&app.positions)
        .iter()
        .map(|r| match r {
            SourceRow::Header { source, count, total_eth, total_usd } => json!({
                "head": true,
                "source": source,
                "count": count,
                "val": money.sum(*total_eth, *total_usd),
            }),
            SourceRow::Position { token, neuron, amount, eth_val, usd_val } => json!({
                "head": false,
                "token": token,
                "neuron": neuron,
                "neuron_short": short(neuron),
                "explorer": explorer_url(token, neuron),
                "amount": format_number_with_commas(amount.to_string().parse().unwrap_or(0.0), 4),
                "val": money.sum(*eth_val, *usd_val),
            }),
        })
        .collect();

    // Coins and cards of what is shown.
    let kinds: Vec<Value> = [Kind::Coin, Kind::Card]
        .iter()
        .map(|kind| {
            let of: Vec<&Position> = indices.iter().map(|&i| &app.positions[i]).filter(|p| p.kind == *kind).collect();
            let eth: Decimal = of.iter().map(|p| p.valuation_eth).sum();
            let usd: Decimal = of.iter().map(|p| p.valuation_usd).sum();
            json!({
                "label": kind.as_str(),
                "count": of.len(),
                "val": money.sum(eth, usd),
                "share": share(usd, total_usd),
            })
        })
        .collect();

    // When what is shown unlocks: liquid now, each day ahead, and never.
    let mut days: BTreeMap<String, (Decimal, Decimal, Vec<String>)> = BTreeMap::new();
    let mut horizons: BTreeMap<String, &'static str> = BTreeMap::new();
    for p in indices.iter().map(|&i| &app.positions[i]) {
        let key = p.unlock.key(today());
        horizons.insert(key.clone(), p.unlock.horizon(today()).as_str());
        let slot = days.entry(key).or_default();
        slot.0 += p.valuation_eth;
        slot.1 += p.valuation_usd;
        if !slot.2.contains(&p.token) {
            slot.2.push(p.token.clone());
        }
    }
    let order = |k: &str| match k {
        "now" => 0,
        "never" => 2,
        _ => 1,
    };
    let mut unlocks: Vec<(String, (Decimal, Decimal, Vec<String>))> = days.into_iter().collect();
    unlocks.sort_by(|a, b| order(&a.0).cmp(&order(&b.0)).then(a.0.cmp(&b.0)));
    let unlocks: Vec<Value> = unlocks
        .into_iter()
        .map(|(day, (eth, usd, tokens))| {
            json!({
                "horizon": horizons.get(&day).copied().unwrap_or("now"),
                "day": day,
                "val": money.sum(eth, usd),
                "share": share(usd, total_usd),
                "tokens": tokens,
            })
        })
        .collect();

    // What came in and went out of what is shown, over the window.
    let all = movement::load(&movement::path());
    let shown: std::collections::HashSet<(&str, &str, &str)> = indices
        .iter()
        .map(|&i| &app.positions[i])
        .map(|p| (p.source.as_str(), p.token.as_str(), p.neuron.as_str()))
        .collect();
    let whole = indices.len() == app.positions.len();
    let (came, went) = movement::window(&all, movement::since(now), |m| {
        whole || shown.contains(&(m.source.as_str(), m.token.as_str(), m.neuron.as_str()))
    });
    let side = |s: &movement::Side| -> Value {
        json!({
            "val": money.sum(s.eth, s.usd),
            "usd": s.usd.round_dp(2).to_string().parse::<f64>().unwrap_or(0.0),
            "rows": s.rows.iter().take(12).map(|n| json!({
                "token": n.token,
                "source": n.source,
                "delta": table::format_amount(n.delta.abs()),
                "val": money.sum(n.eth.abs(), n.usd.abs()),
                "at": n.last.to_rfc3339(),
                "how": n.how,
            })).collect::<Vec<_>>(),
            "count": s.rows.len(),
        })
    };
    let committed = movement::committed(&movement::flows_path(), today()).map(|c| {
        let eth_of = |usd: Decimal| if app.eth_usd_price == Decimal::ZERO { Decimal::ZERO } else { usd / app.eth_usd_price };
        json!({
            "in": money.sum(eth_of(c.came), c.came),
            "out": money.sum(eth_of(c.went), c.went),
            "lines": c.lines,
        })
    });
    let flows = json!({
        "window": format!("{} days", movement::WINDOW_DAYS),
        "since": all.first().map(|m| m.time.to_rfc3339()),
        "in": side(&came),
        "out": side(&went),
        "net": money.sum(came.eth - went.eth, came.usd - went.usd),
        "committed": committed,
    });

    // Until the first refresh of this run, the cache says how old the prices are.
    let updated = app
        .last_price_update
        .or_else(|| app.price_cache.prices.values().map(|e| e.updated_at).max());

    json!({
        "rev": inner.rev,
        "unit": unit.as_str(),
        "worth": money.total(unit, total_eth, total_usd),
        "worth_in": {
            "usd": money.total(Unit::Usd, total_eth, total_usd),
            "btc": money.total(Unit::Btc, total_eth, total_usd),
            "eth": money.total(Unit::Eth, total_eth, total_usd),
        },
        "count": rows.len(),
        "total": app.positions.len(),
        "updated": updated.map(|t| t.to_rfc3339()),
        "status": app.status_message,
        "errors": inner.errors,
        "busy": inner.busy,
        "next_refresh": inner.next_due.to_rfc3339(),
        "rows": rows,
        "widths": widths,
        "by_liquidity": agg_json(&aggregate_by_liquidity(&app.positions), money),
        "by_strategy": agg_json(&aggregate_by_strategy(&app.positions), money),
        "by_token": by_token,
        "by_source": by_source,
        "kinds": kinds,
        "unlocks": unlocks,
        "flows": flows,
    })
}

// ------------------------------------------------------------ operations

struct Refusal {
    code: StatusCode,
    msg: String,
}

impl Refusal {
    fn bad(msg: impl Into<String>) -> Self {
        Refusal { code: StatusCode::BAD_REQUEST, msg: msg.into() }
    }
    fn stale() -> Self {
        Refusal { code: StatusCode::CONFLICT, msg: "The list changed — look again and retry".into() }
    }
    fn server(msg: String) -> Self {
        Refusal { code: StatusCode::INTERNAL_SERVER_ERROR, msg }
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        (self.code, Json(json!({ "ok": false, "error": self.msg }))).into_response()
    }
}

#[derive(Deserialize)]
struct Op {
    op: String,
    rev: u64,
    i: Option<usize>,
    after: Option<usize>,
    dir: Option<i64>,
    to: Option<String>,
    amount: Option<String>,
    source: Option<String>,
    token: Option<String>,
    /// The strategies of the row, comma separated (`tags` was their name for a day).
    #[serde(alias = "tags")]
    strategy: Option<String>,
    neuron: Option<String>,
    /// `coin` or `card`.
    kind: Option<String>,
    /// The day the position can be sold, `never`, or nothing for now.
    unlock: Option<String>,
    osx: Option<String>,
    android: Option<String>,
    chrome: Option<String>,
    terminal: Option<String>,
}

/// A typed field: no control characters, no surrounding space.
fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string()
}

fn parse_liquidity(s: &str) -> Option<Liquidity> {
    Some(match s {
        "never" => Liquidity::Never,
        "decade" => Liquidity::Decade,
        "year" => Liquidity::Year,
        "quarter" => Liquidity::Quarter,
        "month" => Liquidity::Month,
        "now" => Liquidity::Now,
        _ => return None,
    })
}

fn parse_amount(s: &str) -> Result<Decimal, Refusal> {
    s.trim().parse::<Decimal>().map_err(|_| Refusal::bad("Invalid amount"))
}

/// One operation of the terminal, addressed by the row's index in the file.
/// Returns the row the cursor should sit on afterwards, when it moved.
fn apply_op(inner: &mut Inner, op: Op) -> Result<Option<usize>, Refusal> {
    inner.sync_from_disk();
    if op.rev != inner.rev {
        return Err(Refusal::stale());
    }
    let len = inner.app.positions.len();
    let row = |i: Option<usize>| -> Result<usize, Refusal> {
        i.filter(|&i| i < len).ok_or_else(|| Refusal::bad("No such row"))
    };
    let eth_usd = inner.app.eth_usd_price;

    match op.op.as_str() {
        "amount" => {
            let i = row(op.i)?;
            let amount = parse_amount(op.amount.as_deref().unwrap_or(""))?;
            let p = &mut inner.app.positions[i];
            let old = p.amount;
            p.amount = amount;
            p.recalculate(eth_usd);
            let msg = format!("{} {} -> {}", p.token, old.normalize(), amount.normalize());
            let (source, token, neuron, price) = (p.source.clone(), p.token.clone(), p.neuron.clone(), p.price_eth);
            inner.save()?;
            inner.moved(&source, &token, &neuron, amount - old, price, "hand");
            inner.say(msg);
            Ok(None)
        }
        "edit" => {
            let i = row(op.i)?;
            let p = &mut inner.app.positions[i];
            if let Some(v) = &op.source { p.source = clean(v); }
            if let Some(v) = &op.strategy { p.strategy = normalize_strategies(&clean(v)); }
            if let Some(v) = &op.neuron { p.neuron = clean(v); }
            if let Some(v) = &op.kind { p.kind = Kind::parse(v); }
            if let Some(v) = &op.unlock {
                let unlock = Unlock::parse(v, today()).ok_or_else(|| Refusal::bad("Unlock is a day, 2027-03-24, the word never, or nothing"))?;
                p.set_unlock(unlock);
            }
            if let Some(v) = &op.osx { p.osx = clean(v); }
            if let Some(v) = &op.android { p.android = clean(v); }
            if let Some(v) = &op.chrome { p.chrome = clean(v); }
            if let Some(v) = &op.terminal { p.terminal = clean(v); }
            let msg = format!("{} updated", p.token);
            inner.save()?;
            inner.say(msg);
            Ok(None)
        }
        "add" => {
            let source = clean(op.source.as_deref().unwrap_or(""));
            let token = clean(op.token.as_deref().unwrap_or("")).to_uppercase();
            if source.is_empty() || token.is_empty() {
                return Err(Refusal::bad("Source and Token are required"));
            }
            let amount = match op.amount.as_deref().map(str::trim) {
                None | Some("") => Decimal::ZERO,
                Some(s) => parse_amount(s)?,
            };
            let unlock = match op.unlock.as_deref() {
                None => Unlock::Now,
                Some(s) => Unlock::parse(s, today()).ok_or_else(|| Refusal::bad("Unlock is a day, 2027-03-24, the word never, or nothing"))?,
            };
            let mut p = Position {
                source,
                token: token.clone(),
                kind: Kind::parse(op.kind.as_deref().unwrap_or("")),
                unlock,
                liquidity: unlock.horizon(today()),
                strategy: normalize_strategies(&clean(op.strategy.as_deref().unwrap_or(""))),
                amount,
                price_eth: inner.app.price_cache.get_price_eth(&token).unwrap_or(Decimal::ZERO),
                valuation_eth: Decimal::ZERO,
                valuation_usd: Decimal::ZERO,
                pieces: None,
                supply: None,
                cap: None,
                osx: String::new(),
                android: String::new(),
                chrome: String::new(),
                terminal: String::new(),
                neuron: clean(op.neuron.as_deref().unwrap_or("")),
            };
            p.recalculate(eth_usd);
            // After the row under the cursor, as the terminal does.
            let at = op.after.filter(|&i| i < len).map(|i| i + 1).unwrap_or(len);
            let (source, neuron, price) = (p.source.clone(), p.neuron.clone(), p.price_eth);
            inner.app.positions.insert(at, p);
            inner.rev += 1;
            inner.save()?;
            inner.moved(&source, &token, &neuron, amount, price, "hand");
            inner.say(format!("Added {}", token));
            Ok(Some(at))
        }
        "delete" => {
            let i = row(op.i)?;
            let gone = inner.app.positions.remove(i);
            inner.rev += 1;
            inner.save()?;
            inner.moved(&gone.source, &gone.token, &gone.neuron, -gone.amount, gone.price_eth, "hand");
            inner.say(format!("Deleted {} {} ({})", gone.source, gone.token, gone.amount.normalize()));
            Ok(None)
        }
        "liq" => {
            let i = row(op.i)?;
            let p = &mut inner.app.positions[i];
            // A horizon by name, or the next one: the day that far from today.
            let horizon = match op.to.as_deref() {
                Some(name) => parse_liquidity(name).ok_or_else(|| Refusal::bad("Unknown liquidity"))?,
                None => p.liquidity.next(),
            };
            p.set_unlock(Unlock::from_horizon(horizon, today()));
            let msg = format!("{} -> unlock: {}", p.token, if p.unlock == Unlock::Now { "now".to_string() } else { p.unlock.as_field() });
            inner.save()?;
            inner.say(msg);
            Ok(None)
        }
        "move" => {
            let i = row(op.i)?;
            let j = match op.dir {
                Some(-1) if i > 0 => i - 1,
                Some(1) if i + 1 < len => i + 1,
                Some(-1) | Some(1) => return Ok(Some(i)),
                _ => return Err(Refusal::bad("dir is -1 or 1")),
            };
            inner.app.positions.swap(i, j);
            inner.rev += 1;
            inner.save()?;
            Ok(Some(j))
        }
        _ => Err(Refusal::bad("Unknown operation")),
    }
}

// --------------------------------------------------------------- refresh

/// Clears the busy mark however the refresh ends.
struct Busy(Arc<Shared>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.lock().busy = None;
    }
}

/// Start a refresh unless one is running. `prices` is the terminal's `p`
/// (prices and balances), `balances` its `b`.
fn start_refresh(shared: &Arc<Shared>, what: &'static str, by_beat: bool) -> Result<(), String> {
    let (targets, nfts) = {
        let mut g = shared.lock();
        if let Some(running) = g.busy {
            return Err(format!("A refresh is already running ({})", running));
        }
        g.sync_from_disk();
        g.busy = Some(what);
        g.errors.clear();
        g.say(format!("Refreshing {}...", what));
        let mut targets = Targets::from_positions(&g.app.positions);
        // On the beat the NFT collections are asked once a day.
        let nfts = !by_beat || Utc::now() >= g.nft_due;
        if !nfts {
            targets.opensea_symbols.clear();
        }
        (targets, nfts)
    };

    let shared = shared.clone();
    tokio::spawn(async move {
        let busy = Busy(shared.clone());

        // Channels of this refresh alone: when the fetchers are done the
        // senders drop, the drain ends, and nothing arrives after the verdict.
        let (price_tx, mut price_rx) = mpsc::channel(32);
        let (bal_tx, mut bal_rx) = mpsc::channel::<Vec<BalanceOverride>>(16);

        let fetch = async move {
            if what == "prices" {
                let (priced, ()) = tokio::join!(
                    refresh::prices(&targets, &price_tx),
                    refresh::balances(&targets, &price_tx, &bal_tx, true),
                );
                priced
            } else {
                refresh::balances(&targets, &price_tx, &bal_tx, true).await;
                true
            }
        };

        let drain = async {
            let (mut prices_open, mut balances_open) = (true, true);
            while prices_open || balances_open {
                tokio::select! {
                    m = price_rx.recv(), if prices_open => match m {
                        Some(Ok(prices)) => {
                            let mut g = shared.lock();
                            g.app.update_prices(prices);
                            log(&g.app.status_message);
                        }
                        Some(Err(e)) => {
                            let mut g = shared.lock();
                            g.errors.push(e.clone());
                            g.say(format!("Error: {}", e));
                        }
                        None => prices_open = false,
                    },
                    m = bal_rx.recv(), if balances_open => match m {
                        Some(overrides) => shared.lock().apply_balances(overrides),
                        None => balances_open = false,
                    },
                }
            }
        };

        let outcome = tokio::time::timeout(REFRESH_LIMIT, async { tokio::join!(fetch, drain).0 }).await;

        let mut g = shared.lock();
        let priced = match outcome {
            Ok(priced) => priced,
            Err(_) => {
                g.errors.push("Refresh ran over its time and was stopped".to_string());
                false
            }
        };
        if what == "prices" {
            if !priced {
                g.errors.push("No ETH price arrived — nothing repriced; retrying in 5 minutes".to_string());
            }
            g.next_due = Utc::now() + if priced { REFRESH_EVERY } else { RETRY_AFTER };
            if priced && nfts {
                g.nft_due = Utc::now() + NFT_EVERY;
            }
        }
        // What was read is written: the file is the record, and an amount
        // that lives only in this process is lost to every other reader.
        // Another hand's change is picked up first, so it is not written over.
        g.sync_from_disk();
        if let Err(refusal) = g.save() {
            g.errors.push(refusal.msg);
        }
        // A repricing is a point of the history the page draws.
        if what == "prices" && priced {
            g.keep_history();
        }
        let verdict = match g.errors.len() {
            0 => format!("Refreshed {}", what),
            n => format!("Refreshed {} with {} error(s)", what, n),
        };
        g.say(verdict);
        drop(g);
        drop(busy);
    });
    Ok(())
}

// -------------------------------------------------------------- handlers

#[derive(Deserialize)]
struct View {
    #[serde(default)]
    q: String,
    #[serde(default)]
    liq: String,
    #[serde(default)]
    unit: String,
}

/// The worth of all positions over time: `{"points": [[unix seconds, usd, eth, btc or null], …]}`,
/// oldest first. With `?q=` it is the worth of the positions that filter
/// shows now, from the parts kept at each repricing. Read from the files each
/// time — it is asked for once a repricing and once a filter.
async fn get_history(State(shared): State<Arc<Shared>>, Query(view): Query<View>) -> Json<Value> {
    let (data_path, keys) = {
        let g = shared.lock();
        let keys: Option<HashSet<history::Key>> = (!view.q.trim().is_empty()).then(|| {
            filter_indices(&g.app.positions, &view.q, LiqFilter::All)
                .into_iter()
                .map(|i| history::key_of(&g.app.positions[i]))
                .collect()
        });
        (g.app.data_path.clone(), keys)
    };
    let whole = history::path_for(&data_path).map(|p| history::load(&p)).unwrap_or_default();
    let shown = match keys {
        None => whole,
        Some(keys) => {
            let parts = history::parts_path_for(&data_path).map(|p| history::load_parts(&p)).unwrap_or_default();
            history::of_parts(&parts, &keys, &whole)
        }
    };
    let points: Vec<Value> = shown
        .iter()
        .map(|p| {
            let number = |d: Decimal| d.to_string().parse::<f64>().unwrap_or(0.0);
            json!([p.time.timestamp(), number(p.usd), number(p.eth), p.btc.map(number)])
        })
        .collect();
    Json(json!({ "points": points }))
}

/// The keys: what lies under each source — its worth, its share of the whole,
/// how liquid it is, and its positions — the largest first.
fn sources_json(inner: &Inner, unit: Unit) -> Value {
    let app = &inner.app;
    let money = Money {
        unit,
        btc_usd: app.price_cache.prices.get("BTC").map(|e| e.usd).unwrap_or(Decimal::ZERO),
    };
    let number = |d: Decimal| d.round_dp(3).to_string().parse::<f64>().unwrap_or(0.0);
    let share = |part: Decimal, of: Decimal| if of == Decimal::ZERO { 0.0 } else { number(part * Decimal::from(100) / of) };
    let all_usd: Decimal = app.positions.iter().map(|p| p.valuation_usd).sum();
    let all_eth: Decimal = app.positions.iter().map(|p| p.valuation_eth).sum();

    let mut groups: BTreeMap<&str, Vec<(usize, &Position)>> = BTreeMap::new();
    for (i, p) in app.positions.iter().enumerate() {
        groups.entry(p.source.as_str()).or_default().push((i, p));
    }
    let mut groups: Vec<(&str, Vec<(usize, &Position)>, Decimal, Decimal)> = groups
        .into_iter()
        .map(|(source, mut rows)| {
            rows.sort_by(|a, b| b.1.valuation_usd.cmp(&a.1.valuation_usd));
            let usd = rows.iter().map(|(_, p)| p.valuation_usd).sum();
            let eth = rows.iter().map(|(_, p)| p.valuation_eth).sum();
            (source, rows, usd, eth)
        })
        .collect();
    groups.sort_by(|a, b| b.2.cmp(&a.2));

    let sources: Vec<Value> = groups
        .iter()
        .map(|(source, rows, usd, eth)| {
            let neurons: HashSet<&str> = rows.iter().map(|(_, p)| p.neuron.as_str()).filter(|n| !n.is_empty()).collect();
            // How liquid the key is: the share of its worth under each liquidity, the least liquid first.
            let mut by_liq: Vec<(u8, &'static str, Decimal)> = Vec::new();
            for (_, p) in rows {
                match by_liq.iter_mut().find(|l| l.1 == p.liquidity.as_str()) {
                    Some(l) => l.2 += p.valuation_usd,
                    None => by_liq.push((p.liquidity.order(), p.liquidity.as_str(), p.valuation_usd)),
                }
            }
            by_liq.sort_by_key(|l| l.0);
            json!({
                "source": source,
                "count": rows.len(),
                "neurons": neurons.len(),
                "val": money.sum(*eth, *usd),
                "share": share(*usd, all_usd),
                "liquidity": by_liq.iter().filter(|l| l.2 > Decimal::ZERO)
                    .map(|l| json!({ "label": l.1, "share": share(l.2, *usd) })).collect::<Vec<_>>(),
                "positions": rows.iter().map(|(i, p)| json!({
                    "i": i,
                    "token": p.token,
                    "amount": table::format_amount(p.amount),
                    "neuron": p.neuron,
                    "neuron_short": short(&p.neuron),
                    "explorer": explorer_url(&p.token, &p.neuron),
                    "liquidity": p.liquidity.as_str(),
                    "strategies": p.strategies().collect::<Vec<_>>(),
                    "val": money.worth(p.valuation_eth, p.valuation_usd),
                    "share": share(p.valuation_usd, *usd),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();

    json!({
        "unit": unit.as_str(),
        "worth": money.total(unit, all_eth, all_usd),
        "worth_in": {
            "usd": money.total(Unit::Usd, all_eth, all_usd),
            "btc": money.total(Unit::Btc, all_eth, all_usd),
            "eth": money.total(Unit::Eth, all_eth, all_usd),
        },
        "positions": app.positions.len(),
        "sources": sources,
    })
}

async fn get_sources(State(shared): State<Arc<Shared>>, Query(view): Query<View>) -> Json<Value> {
    let mut g = shared.lock();
    g.sync_from_disk();
    Json(sources_json(&g, Unit::parse(&view.unit)))
}

async fn source_page() -> Response {
    asset("source.html", SOURCE_HTML, "text/html; charset=utf-8")
}

async fn source_js() -> Response {
    asset("source.js", SOURCE_JS, "text/javascript; charset=utf-8")
}

async fn get_state(State(shared): State<Arc<Shared>>, Query(view): Query<View>) -> Json<Value> {
    let mut g = shared.lock();
    g.sync_from_disk();
    Json(state_json(&g, &view.q, parse_liq(&view.liq), Unit::parse(&view.unit)))
}

async fn post_op(State(shared): State<Arc<Shared>>, Json(op): Json<Op>) -> Response {
    let mut g = shared.lock();
    match apply_op(&mut g, op) {
        Ok(select) => Json(json!({ "ok": true, "rev": g.rev, "select": select })).into_response(),
        Err(refusal) => refusal.into_response(),
    }
}

#[derive(Deserialize)]
struct RefreshAsk {
    what: String,
}

async fn post_refresh(State(shared): State<Arc<Shared>>, Json(ask): Json<RefreshAsk>) -> Response {
    let what = match ask.what.as_str() {
        "prices" => "prices",
        "balances" => "balances",
        _ => return Refusal::bad("what is prices or balances").into_response(),
    };
    match start_refresh(&shared, what, false) {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(msg) => Refusal { code: StatusCode::CONFLICT, msg }.into_response(),
    }
}

/// The page's files: built into the binary; read from `SIGMA_WEB_DIR` when
/// set, so the page can be worked on without a rebuild.
fn asset(name: &str, built_in: &'static str, mime: &'static str) -> Response {
    let body = std::env::var("SIGMA_WEB_DIR")
        .ok()
        .and_then(|dir| std::fs::read_to_string(Path::new(&dir).join(name)).ok())
        .unwrap_or_else(|| built_in.to_string());
    ([(header::CONTENT_TYPE, mime)], body).into_response()
}

async fn index() -> Response {
    asset("index.html", INDEX_HTML, "text/html; charset=utf-8")
}

async fn app_js() -> Response {
    asset("app.js", APP_JS, "text/javascript; charset=utf-8")
}

async fn style_css() -> Response {
    asset("style.css", STYLE_CSS, "text/css; charset=utf-8")
}

/// The portfolio is nobody else's business. Only a request addressed to
/// localhost is served (a foreign name pointed at 127.0.0.1 is not), and
/// only this page may change anything (another site's script may not).
async fn guard(State(shared): State<Arc<Shared>>, req: Request, next: Next) -> Response {
    let allowed = {
        let port = format!(":{}", shared.port);
        let local = |host: &str| {
            let name = host.strip_suffix(port.as_str()).unwrap_or(host);
            name == "localhost" || name == "127.0.0.1"
        };
        let header_str = |name: header::HeaderName| req.headers().get(name).and_then(|v| v.to_str().ok());

        let host_ok = header_str(header::HOST).is_some_and(local);
        let origin_ok = req.method() == Method::GET
            || header_str(header::ORIGIN).is_none_or(|o| o.strip_prefix("http://").is_some_and(local));
        host_ok && origin_ok
    };
    if !allowed {
        return (StatusCode::FORBIDDEN, "sigma answers only to its own page on localhost\n").into_response();
    }

    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'self'; img-src 'self' data:; frame-ancestors 'none'"),
    );
    res
}

// ----------------------------------------------------------------- serve

pub async fn serve(args: Vec<String>, data_path: PathBuf) -> Result<()> {
    let mut port = std::env::var("SIGMA_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--port" {
            port = args
                .next()
                .and_then(|p| p.parse().ok())
                .ok_or_else(|| anyhow!("--port takes a number"))?;
        } else {
            return Err(anyhow!("what is {}? sigma serve [--port N] [--db dir] [positions.csv]", arg));
        }
    }

    let positions = load_positions(&data_path)?;
    let app = App::new(positions, PriceCache::load_from_disk(), data_path.clone());
    let mut inner = Inner {
        app,
        rev: 1,
        csv_mtime: None,
        overrides: HashMap::new(),
        errors: Vec::new(),
        busy: None,
        next_due: Utc::now(),
        nft_due: Utc::now(),
    };
    inner.csv_mtime = inner.mtime();
    inner.apply_cached_prices();
    // A history that is not there yet starts from the daily copies of the file.
    if let Some(path) = history::path_for(&data_path) {
        let backups = crate::db::file("backup");
        let seeded = history::seed_from_backups(&path, &data_path, &backups);
        if seeded > 0 {
            log(&format!("history starts from {} daily copies: {}", seeded, path.display()));
        }
        if let Some(parts) = history::parts_path_for(&data_path) {
            let whole = history::load(&path);
            let days = history::seed_parts_from_backups(&parts, &data_path, &backups, &whole);
            if days > 0 {
                log(&format!("history of the positions starts from {} daily copies: {}", days, parts.display()));
            }
        }
    }
    let shared = Arc::new(Shared { inner: Mutex::new(inner), port });

    // The beat: a full refresh at start and every hour after, by the
    // wall clock — a sleeping machine does not stretch it.
    let beat = shared.clone();
    tokio::spawn(async move {
        loop {
            let due = {
                let g = beat.lock();
                g.busy.is_none() && Utc::now() >= g.next_due
            };
            if due {
                let _ = start_refresh(&beat, "prices", true);
            }
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    });

    let router = Router::new()
        .route("/", get(index))
        .route("/app.js", get(app_js))
        .route("/style.css", get(style_css))
        .route("/api/state", get(get_state))
        .route("/source", get(source_page))
        .route("/source/{name}", get(source_page))
        .route("/source.js", get(source_js))
        .route("/api/history", get(get_history))
        .route("/api/sources", get(get_sources))
        .route("/api/op", post(post_op))
        .route("/api/refresh", post(post_refresh))
        .layer(middleware::from_fn_with_state(shared.clone(), guard))
        .with_state(shared);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("cannot listen on {}", addr))?;
    log(&format!("sigma serves {} at http://localhost:{}", data_path.display(), port));
    axum::serve(listener, router).await?;
    Ok(())
}
