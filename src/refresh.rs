//! One refresh path for the terminal and the web service: what to fetch is
//! derived from the positions, results travel over the two channels.

use rust_decimal::Decimal;
use tokio::sync::mpsc;

use crate::data::position::Position;
use crate::price::coingecko::PriceData;
use crate::price::lighter::BalanceOverride;
use crate::price::{btc, cmc, coingecko, cosmos, ergo, eth, fiat, icp, kas, lighter, nock, noid, opensea, osmosis, qtc, safetrade, tao};

pub type PriceTx = mpsc::Sender<Result<Vec<PriceData>, String>>;
pub type BalanceTx = mpsc::Sender<Vec<BalanceOverride>>;

/// Everything a refresh asks the outside world about.
#[derive(Debug, Clone, Default)]
pub struct Targets {
    pub coingecko_ids: Vec<String>,
    pub cmc_symbols: Vec<String>,
    pub safetrade_symbols: Vec<String>,
    pub opensea_symbols: Vec<String>,
    pub fiat_symbols: Vec<String>,
    pub osmosis_symbols: Vec<String>,
    pub lighter: Vec<(String, String)>,
    pub nock: Vec<(String, String)>,
    pub btc: Vec<(String, String)>,
    pub eth: Vec<(String, String, String)>,
    pub kas: Vec<(String, String)>,
    pub tao: Vec<(String, String)>,
    pub cosmos: Vec<(String, String, String)>,
    pub qtc: Vec<(String, String)>,
    pub icp: Vec<(String, String)>,
    pub noid: Vec<(String, String)>,
    pub ergo: Vec<(String, String, String)>,
}

impl Targets {
    pub fn from_positions(positions: &[Position]) -> Self {
        let symbols: Vec<String> = positions
            .iter()
            .map(|p| p.token.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        let pairs: Vec<(String, String)> = positions
            .iter()
            .map(|p| (p.strategy.clone(), p.neuron.clone()))
            .collect();
        let triples: Vec<(String, String, String)> = positions
            .iter()
            .map(|p| (p.token.clone(), p.strategy.clone(), p.neuron.clone()))
            .collect();

        Targets {
            coingecko_ids: coingecko::get_all_coingecko_ids(&symbols),
            cmc_symbols: cmc::get_cmc_symbols(&symbols),
            safetrade_symbols: safetrade::get_safetrade_symbols(&symbols),
            opensea_symbols: opensea::get_opensea_symbols(&symbols),
            fiat_symbols: fiat::get_fiat_symbols(&symbols),
            osmosis_symbols: osmosis::get_osmosis_symbols(&symbols),
            lighter: lighter::get_lighter_accounts(&pairs),
            nock: nock::get_nock_accounts(&triples),
            btc: btc::get_btc_accounts(&triples),
            eth: eth::get_eth_accounts(&triples),
            kas: kas::get_kas_accounts(&triples),
            tao: tao::get_tao_accounts(&triples),
            cosmos: cosmos::get_cosmos_accounts(&triples),
            qtc: qtc::get_qtc_accounts(&triples),
            icp: icp::get_icp_accounts(&triples),
            noid: noid::get_noid_accounts(&triples),
            ergo: ergo::get_ergo_accounts(&triples),
        }
    }
}

/// Fetch every price source. Returns whether the ETH price arrived — without
/// it nothing else can be priced, so the caller may want to retry sooner.
pub async fn prices(t: &Targets, tx: &PriceTx) -> bool {
    let (eth_usd, osmo_usd) = coingecko::fetch_prices_progressive(&t.coingecko_ids, tx).await;
    if eth_usd == Decimal::ZERO {
        return false;
    }
    fiat::fetch_fiat_prices(&t.fiat_symbols, eth_usd, tx).await;
    cmc::fetch_cmc_prices(&t.cmc_symbols, eth_usd, tx).await;
    safetrade::fetch_safetrade_prices(&t.safetrade_symbols, eth_usd, tx).await;
    opensea::fetch_opensea_prices(&t.opensea_symbols, eth_usd, tx).await;
    osmosis::fetch_osmosis_prices(&t.osmosis_symbols, eth_usd, osmo_usd, tx).await;
    true
}

/// Fetch on-chain and exchange balances. BTC errors are always reported;
/// the others only when `report_all` (a refresh the owner asked for).
pub async fn balances(t: &Targets, tx: &PriceTx, bal_tx: &BalanceTx, report_all: bool) {
    match lighter::fetch_lighter_balances(&t.lighter).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(format!("Lighter: {}", e))); }
        _ => {}
    }
    match nock::fetch_nock_balances(&t.nock).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(format!("NOCK: {}", e))); }
        _ => {}
    }
    match eth::fetch_eth_balances(&t.eth).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(format!("ETH: {}", e))); }
        _ => {}
    }
    match kas::fetch_kas_balances(&t.kas).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(e)); }
        _ => {}
    }
    match tao::fetch_tao_balances(&t.tao).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(e)); }
        _ => {}
    }
    // Each chain answers for itself: one silent node does not hide the others.
    let (read, failed) = cosmos::fetch_cosmos_balances(&t.cosmos).await;
    if !read.is_empty() {
        let _ = bal_tx.try_send(read);
    }
    if report_all {
        for e in failed {
            let _ = tx.try_send(Err(e));
        }
    }
    match qtc::fetch_qtc_balances(&t.qtc).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(e)); }
        _ => {}
    }
    match icp::fetch_icp_balances(&t.icp).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(e)); }
        _ => {}
    }
    match noid::fetch_noid_balances(&t.noid).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(e)); }
        _ => {}
    }
    match ergo::fetch_ergo_balances(&t.ergo).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) if report_all => { let _ = tx.try_send(Err(e)); }
        _ => {}
    }
    match btc::fetch_btc_balances(&t.btc).await {
        Ok(o) if !o.is_empty() => { let _ = bal_tx.try_send(o); }
        Err(e) => { let _ = tx.try_send(Err(e)); }
        _ => {}
    }
}
