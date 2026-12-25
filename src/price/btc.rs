use bitcoin::bip32::{ChildNumber, Xpub};
use bitcoin::key::Secp256k1;
use bitcoin::{Address, Network};
use rust_decimal::Decimal;
use std::str::FromStr;

use super::lighter::BalanceOverride;

const SATS_PER_BTC: u64 = 100_000_000;
/// Standard wallet gap limit: stop scanning a chain after this many
/// consecutive never-used addresses.
const GAP_LIMIT: u32 = 20;

#[derive(Clone, Copy)]
enum ScriptKind {
    Legacy,       // xpub  -> P2PKH (1...)
    NestedSegwit, // ypub  -> P2SH-P2WPKH (3...)
    Segwit,       // zpub / wpkh(xpub) -> P2WPKH (bc1q...)
    Taproot,      // tr(xpub) -> P2TR key-path (bc1p...)
}

enum Wallet {
    Single(String),
    Hd { xpub: Xpub, kind: ScriptKind },
}

/// Rewrite ypub/zpub SLIP-132 version bytes to plain xpub so bip32 can parse.
fn normalize_xpub(s: &str) -> Option<Xpub> {
    if s.starts_with("xpub") {
        return Xpub::from_str(s).ok();
    }
    let mut data = bitcoin::base58::decode_check(s).ok()?;
    if data.len() < 4 {
        return None;
    }
    data[..4].copy_from_slice(&[0x04, 0x88, 0xB2, 0x1E]);
    Xpub::decode(&data).ok()
}

fn parse_neuron(neuron: &str) -> Option<Wallet> {
    let n = neuron.trim();
    if let Some(inner) = n.strip_prefix("tr(").and_then(|s| s.strip_suffix(')')) {
        return normalize_xpub(inner).map(|xpub| Wallet::Hd { xpub, kind: ScriptKind::Taproot });
    }
    if let Some(inner) = n.strip_prefix("wpkh(").and_then(|s| s.strip_suffix(')')) {
        return normalize_xpub(inner).map(|xpub| Wallet::Hd { xpub, kind: ScriptKind::Segwit });
    }
    if n.starts_with("zpub") {
        return normalize_xpub(n).map(|xpub| Wallet::Hd { xpub, kind: ScriptKind::Segwit });
    }
    if n.starts_with("ypub") {
        return normalize_xpub(n).map(|xpub| Wallet::Hd { xpub, kind: ScriptKind::NestedSegwit });
    }
    if n.starts_with("xpub") {
        return normalize_xpub(n).map(|xpub| Wallet::Hd { xpub, kind: ScriptKind::Legacy });
    }
    if n.starts_with("bc1") || ((n.starts_with('1') || n.starts_with('3')) && n.len() >= 26) {
        return Some(Wallet::Single(n.to_string()));
    }
    None
}

fn derive_address(
    secp: &Secp256k1<bitcoin::secp256k1::VerifyOnly>,
    xpub: &Xpub,
    kind: ScriptKind,
    chain: u32,
    index: u32,
) -> Option<String> {
    let path = [
        ChildNumber::from_normal_idx(chain).ok()?,
        ChildNumber::from_normal_idx(index).ok()?,
    ];
    let child = xpub.derive_pub(secp, &path).ok()?;
    let addr = match kind {
        ScriptKind::Legacy => Address::p2pkh(child.to_pub(), Network::Bitcoin),
        ScriptKind::NestedSegwit => Address::p2shwpkh(&child.to_pub(), Network::Bitcoin),
        ScriptKind::Segwit => Address::p2wpkh(&child.to_pub(), Network::Bitcoin),
        ScriptKind::Taproot => {
            Address::p2tr(secp, child.to_x_only_pub(), None, Network::Bitcoin)
        }
    };
    Some(addr.to_string())
}

/// Esplora-compatible hosts, tried in rotation with backoff on rate limits.
const ESPLORA_HOSTS: [&str; 2] = ["https://mempool.space/api", "https://blockstream.info/api"];
/// Sticky index of the last host that answered — a banned/lagging host would
/// otherwise cost a full client timeout on every address in a scan.
static PREFERRED_HOST: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// (confirmed+mempool balance in sats, address was ever used)
async fn fetch_address_stats(
    client: &reqwest::Client,
    address: &str,
) -> Result<(i64, bool), String> {
    let short = &address[..12.min(address.len())];
    let mut last_err = String::new();
    let mut data = None;
    for attempt in 0..8u32 {
        let host_idx = (PREFERRED_HOST.load(std::sync::atomic::Ordering::Relaxed)
            + attempt as usize)
            % ESPLORA_HOSTS.len();
        let url = format!("{}/address/{}", ESPLORA_HOSTS[host_idx], address);
        match client.get(&url).send().await {
            Ok(response) if response.status().is_success() => {
                match response.json::<serde_json::Value>().await {
                    Ok(v) => {
                        PREFERRED_HOST.store(host_idx, std::sync::atomic::Ordering::Relaxed);
                        data = Some(v);
                        break;
                    }
                    Err(e) => last_err = format!("BTC {}: parse: {}", short, e),
                }
            }
            Ok(response) => last_err = format!("BTC {}: HTTP {}", short, response.status()),
            Err(e) => last_err = format!("BTC {}: {}", short, e),
        }
        tokio::time::sleep(std::time::Duration::from_millis(
            (1000 * (attempt as u64 + 1)).min(8000),
        ))
        .await;
    }
    let Some(data) = data else { return Err(last_err) };
    Ok(esplora_stats(&data))
}

/// An Esplora `/address/<addr>` answer as (confirmed+mempool balance in the
/// chain's smallest unit, address was ever used). Bitcoin's forks answer alike.
pub(crate) fn esplora_stats(data: &serde_json::Value) -> (i64, bool) {
    let stat = |section: &str, field: &str| -> i64 {
        data.get(section)
            .and_then(|s| s.get(field))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
    };
    let balance = stat("chain_stats", "funded_txo_sum") - stat("chain_stats", "spent_txo_sum")
        + stat("mempool_stats", "funded_txo_sum")
        - stat("mempool_stats", "spent_txo_sum");
    let used = stat("chain_stats", "tx_count") + stat("mempool_stats", "tx_count") > 0;
    (balance, used)
}

/// Collect BTC wallets from positions: (token, strategy, neuron) triples.
pub fn get_btc_accounts(positions: &[(String, String, String)]) -> Vec<(String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| token == "BTC" && parse_neuron(neuron).is_some())
        .map(|(_, strategy, neuron)| (strategy.clone(), neuron.clone()))
        .collect()
}

/// Fetch on-chain BTC balance for each wallet. Single addresses are one query;
/// xpub/ypub/zpub/tr(xpub) wallets are scanned (receive + change chains, gap limit)
/// with addresses derived locally — no keys or xpubs ever leave the machine
/// beyond the derived addresses queried on mempool.space.
pub async fn fetch_btc_balances(
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("BTC client: {}", e))?;
    let secp = Secp256k1::verification_only();

    let mut results = Vec::new();

    for (strategy, neuron) in accounts {
        let Some(wallet) = parse_neuron(neuron) else { continue };
        let sats: i64 = match wallet {
            Wallet::Single(addr) => fetch_address_stats(&client, &addr).await?.0,
            Wallet::Hd { xpub, kind } => {
                let mut total = 0i64;
                for chain in 0..2u32 {
                    let mut gap = 0u32;
                    let mut index = 0u32;
                    while gap < GAP_LIMIT {
                        let Some(addr) = derive_address(&secp, &xpub, kind, chain, index) else {
                            break;
                        };
                        let (balance, used) = fetch_address_stats(&client, &addr).await?;
                        total += balance;
                        if used { gap = 0 } else { gap += 1 }
                        index += 1;
                        tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                    }
                }
                total
            }
        };
        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: neuron.clone(),
            token: None,
            amount: Decimal::from(sats.max(0)) / Decimal::from(SATS_PER_BTC),
            note: None,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live-scan diagnostic: BTC_SCAN='wpkh(xpub...)' cargo test scan_env_wallet -- --nocapture
    #[tokio::test]
    async fn scan_env_wallet() {
        let Ok(w) = std::env::var("BTC_SCAN") else { return };
        let r = fetch_btc_balances(&[("diag".to_string(), w)]).await;
        println!("scan result: {:?}", r);
    }

    // BIP84 test vector: mnemonic "abandon abandon ... about"
    #[test]
    fn bip84_first_address() {
        let Some(Wallet::Hd { xpub, kind }) = parse_neuron(
            "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs",
        ) else {
            panic!("zpub did not parse")
        };
        let secp = Secp256k1::verification_only();
        assert_eq!(
            derive_address(&secp, &xpub, kind, 0, 0).unwrap(),
            "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"
        );
    }

    // BIP86 test vector: same mnemonic, taproot account xpub
    #[test]
    fn bip86_first_address() {
        let Some(Wallet::Hd { xpub, kind }) = parse_neuron(
            "tr(xpub6BgBgsespWvERF3LHQu6CnqdvfEvtMcQjYrcRzx53QJjSxarj2afYWcLteoGVky7D3UKDP9QyrLprQ3VCECoY49yfdDEHGCtMMj92pReUsQ)",
        ) else {
            panic!("tr(xpub) did not parse")
        };
        let secp = Secp256k1::verification_only();
        assert_eq!(
            derive_address(&secp, &xpub, kind, 0, 0).unwrap(),
            "bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr"
        );
    }
}
