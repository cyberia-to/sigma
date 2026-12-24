//! TAO held by a Bittensor coldkey: what is free plus what is staked, read
//! from a public node over JSON-RPC — no key, no indexer.
//!
//! Stake lives per subnet as alpha; it is valued in TAO at the subnet's
//! current price (the root subnet's alpha is TAO, price 1).

use blake2::digest::{Update, VariableOutput};
use blake2::Blake2bVar;
use rust_decimal::Decimal;
use std::collections::HashMap;

use super::lighter::BalanceOverride;

/// 1 TAO = 10^9 rao; an alpha price is rao per alpha.
const RAO: u128 = 1_000_000_000;

/// Public Finney nodes, tried in order.
const NODES: &[&str] = &[
    "https://entrypoint-finney.opentensor.ai:443",
    "https://lite.chain.opentensor.ai:443",
    "https://bittensor-finney.api.onfinality.io/public",
];

/// twox128("System") ++ twox128("Account"): the prefix of every account's record.
const SYSTEM_ACCOUNT: &str = "26aa394eea5630e07c48ae0c9558cef7b99d880ec681799c0cf30e8886371da9";

fn blake2b(data: &[&[u8]], out_len: usize) -> Vec<u8> {
    let mut hasher = Blake2bVar::new(out_len).expect("a valid blake2b length");
    for part in data {
        hasher.update(part);
    }
    let mut out = vec![0u8; out_len];
    hasher.finalize_variable(&mut out).expect("the length asked for");
    out
}

/// The 32-byte public key of an SS58 address, checksum verified.
fn ss58_decode(address: &str) -> Option<[u8; 32]> {
    let raw = bitcoin::base58::decode(address.trim()).ok()?;
    // one prefix byte (networks below 64, Bittensor's 42 among them), the key, two of checksum
    if raw.len() != 35 || raw[0] >= 64 {
        return None;
    }
    let check = blake2b(&[b"SS58PRE", &raw[..33]], 64);
    if check[..2] != raw[33..] {
        return None;
    }
    raw[1..33].try_into().ok()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    let s = s.strip_prefix("0x").unwrap_or(s);
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

/// A SCALE compact integer at `at`; moves `at` past it.
fn compact(b: &[u8], at: &mut usize) -> Option<u128> {
    let first = *b.get(*at)?;
    let (value, len) = match first & 3 {
        0 => ((first >> 2) as u128, 1),
        1 => ((u16::from_le_bytes(b.get(*at..*at + 2)?.try_into().ok()?) >> 2) as u128, 2),
        2 => ((u32::from_le_bytes(b.get(*at..*at + 4)?.try_into().ok()?) >> 2) as u128, 4),
        _ => {
            let n = (first >> 2) as usize + 4;
            if n > 16 {
                return None;
            }
            let mut buf = [0u8; 16];
            buf[..n].copy_from_slice(b.get(*at + 1..*at + 1 + n)?);
            (u128::from_le_bytes(buf), 1 + n)
        }
    };
    *at += len;
    Some(value)
}

fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// Free plus reserved rao out of a System.Account record:
/// nonce, consumers, providers, sufficients (u32 each), then free, reserved (u64 each)…
fn parse_account(record: &[u8]) -> Option<u128> {
    Some(u64_at(record, 16)? as u128 + u64_at(record, 24)? as u128)
}

/// `(netuid, alpha)` of every stake in a `Vec<StakeInfo>`:
/// hotkey, coldkey (32 bytes each), then compact netuid, stake, locked,
/// emission, tao_emission, drain, and a bool.
fn parse_stakes(b: &[u8], coldkey: &[u8; 32]) -> Option<Vec<(u16, u128)>> {
    let mut at = 0;
    let count = compact(b, &mut at)?;
    let mut stakes = Vec::new();
    for _ in 0..count {
        if b.get(at + 32..at + 64)? != coldkey {
            return None; // not the layout this was written for
        }
        at += 64;
        let netuid = u16::try_from(compact(b, &mut at)?).ok()?;
        let alpha = compact(b, &mut at)?;
        for _ in 0..4 {
            compact(b, &mut at)?;
        }
        if *b.get(at)? > 1 {
            return None;
        }
        at += 1;
        stakes.push((netuid, alpha));
    }
    (at == b.len()).then_some(stakes)
}

/// netuid -> rao per alpha, out of a `Vec<SubnetPrice { netuid: u16, price: u64 }>`.
fn parse_prices(b: &[u8]) -> Option<HashMap<u16, u128>> {
    let mut at = 0;
    let count = compact(b, &mut at)?;
    let mut prices = HashMap::new();
    for _ in 0..count {
        let netuid = u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?);
        prices.insert(netuid, u64_at(b, at + 2)? as u128);
        at += 10;
    }
    (at == b.len()).then_some(prices)
}

/// Stakes valued in rao at the subnets' prices; `None` when a price is missing.
fn stakes_in_rao(stakes: &[(u16, u128)], prices: &HashMap<u16, u128>) -> Option<u128> {
    stakes
        .iter()
        .map(|(netuid, alpha)| Some(alpha.checked_mul(*prices.get(netuid)?)? / RAO))
        .sum()
}

fn rao_to_tao(rao: u128) -> Option<Decimal> {
    Some(Decimal::from_i128_with_scale(i128::try_from(rao).ok()?, 9).normalize())
}

/// What the amount is made of: "free 0.0691 + staked 12.5 (2 stakes, subnets 0, 64)".
/// A row that shows only its free balance says so in as many words.
fn breakdown(free: u128, staked: u128, stakes: &[(u16, u128)]) -> String {
    let tao = |rao: u128| rao_to_tao(rao).map(|d| d.round_dp(4).normalize().to_string()).unwrap_or_default();
    if stakes.is_empty() {
        return format!("free {} + staked 0 (this coldkey has no stake on any subnet)", tao(free));
    }
    let mut subnets: Vec<u16> = stakes.iter().map(|(netuid, _)| *netuid).collect();
    subnets.sort_unstable();
    subnets.dedup();
    let subnets: Vec<String> = subnets.iter().map(u16::to_string).collect();
    format!(
        "free {} + staked {} ({} stake{}, subnet{} {})",
        tao(free),
        tao(staked),
        stakes.len(),
        if stakes.len() == 1 { "" } else { "s" },
        if subnets.len() == 1 { "" } else { "s" },
        subnets.join(", "),
    )
}

/// Collect Bittensor coldkeys from positions: (token, strategy, neuron) triples.
pub fn get_tao_accounts(positions: &[(String, String, String)]) -> Vec<(String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| token == "TAO" && ss58_decode(neuron).is_some())
        .map(|(_, strategy, neuron)| (strategy.clone(), neuron.clone()))
        .collect()
}

/// One JSON-RPC call; the result as bytes, `None` for a null result.
async fn call(
    client: &reqwest::Client,
    node: &str,
    method: &str,
    params: serde_json::Value,
) -> Result<Option<Vec<u8>>, String> {
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    let response = client.post(node).json(&body).send().await.map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }
    let data: serde_json::Value = response.json().await.map_err(|e| format!("parse: {}", e))?;
    if let Some(err) = data.get("error") {
        return Err(format!("rpc: {}", err));
    }
    match data.get("result") {
        Some(serde_json::Value::Null) | None => Ok(None),
        Some(serde_json::Value::String(s)) => unhex(s).map(Some).ok_or_else(|| "result is not hex".to_string()),
        Some(_) => Err("unexpected result".to_string()),
    }
}

/// Everything the coldkeys hold, from one node.
async fn fetch_from(
    client: &reqwest::Client,
    node: &str,
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    let mut prices: Option<HashMap<u16, u128>> = None;
    let mut results = Vec::new();

    for (strategy, address) in accounts {
        let short: String = address.chars().take(8).collect();
        let key = ss58_decode(address).ok_or_else(|| format!("{}: not an address", short))?;

        let storage_key = format!("0x{}{}{}", SYSTEM_ACCOUNT, hex(&blake2b(&[&key], 16)), hex(&key));
        // An account the chain has never seen has no record: it holds nothing.
        let free = match call(client, node, "state_getStorage", serde_json::json!([storage_key])).await? {
            Some(record) => parse_account(&record).ok_or_else(|| format!("{}: account record", short))?,
            None => 0,
        };

        let key_hex = format!("0x{}", hex(&key));
        let raw = call(
            client,
            node,
            "state_call",
            serde_json::json!(["StakeInfoRuntimeApi_get_stake_info_for_coldkey", key_hex]),
        )
        .await?
        .ok_or_else(|| format!("{}: no stake info", short))?;
        let stakes = parse_stakes(&raw, &key).ok_or_else(|| format!("{}: stake info layout", short))?;

        let staked = if stakes.is_empty() {
            0
        } else {
            if prices.is_none() {
                let raw = call(
                    client,
                    node,
                    "state_call",
                    serde_json::json!(["SwapRuntimeApi_current_alpha_price_all", "0x"]),
                )
                .await?
                .ok_or_else(|| "no alpha prices".to_string())?;
                prices = Some(parse_prices(&raw).ok_or_else(|| "alpha price layout".to_string())?);
            }
            stakes_in_rao(&stakes, prices.as_ref().expect("fetched above"))
                .ok_or_else(|| format!("{}: a staked subnet has no price", short))?
        };

        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: address.clone(),
            token: Some("TAO".to_string()),
            amount: rao_to_tao(free + staked).ok_or_else(|| format!("{}: amount", short))?,
            note: Some(breakdown(free, staked, &stakes)),
        });
    }
    Ok(results)
}

/// Fetch free + staked TAO for each coldkey, falling over to the next node on any failure.
pub async fn fetch_tao_balances(
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("TAO client: {}", e))?;

    let mut last = String::new();
    for node in NODES {
        match fetch_from(&client, node, accounts).await {
            Ok(results) => return Ok(results),
            Err(e) => last = e,
        }
    }
    Err(format!("TAO: {}", last))
}

#[cfg(test)]
mod tests {
    use super::*;

    // The well-known development key "Alice".
    const ALICE: &str = "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY";
    const ALICE_KEY: &str = "d43593c715fdd31c61141abd04a99fd6822c8558854ccde39a5684e7a56da27d";

    fn compact_bytes(v: u128) -> Vec<u8> {
        if v < 1 << 6 {
            vec![(v as u8) << 2]
        } else if v < 1 << 14 {
            (((v as u16) << 2) | 1).to_le_bytes().to_vec()
        } else if v < 1 << 30 {
            (((v as u32) << 2) | 2).to_le_bytes().to_vec()
        } else {
            let bytes = v.to_le_bytes();
            let n = 16 - bytes.iter().rev().take_while(|b| **b == 0).count();
            let mut out = vec![((n as u8 - 4) << 2) | 3];
            out.extend_from_slice(&bytes[..n]);
            out
        }
    }

    fn stake(coldkey: &[u8; 32], netuid: u16, alpha: u128) -> Vec<u8> {
        let mut b = vec![7u8; 32]; // some hotkey
        b.extend_from_slice(coldkey);
        b.extend(compact_bytes(netuid as u128));
        b.extend(compact_bytes(alpha));
        for other in [0u128, 12, 3_000_000_000, 0] {
            b.extend(compact_bytes(other)); // locked, emission, tao_emission, drain
        }
        b.push(1);
        b
    }

    #[test]
    fn an_address_gives_its_key_and_a_typo_gives_none() {
        assert_eq!(hex(&ss58_decode(ALICE).unwrap()), ALICE_KEY);
        assert!(ss58_decode(&ALICE.replace("KutQY", "KutQZ")).is_none());
        assert!(ss58_decode("0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045").is_none());
        assert!(ss58_decode("").is_none());
    }

    #[test]
    fn the_account_record_gives_free_plus_reserved() {
        // nonce 61, providers 1, free 69_104_179 rao, nothing reserved — a live record's shape
        let record = unhex("0x3d00000000000000010000000000000033721e04000000000000000000000000000000000000000000000000000000000000000000000080").unwrap();
        assert_eq!(parse_account(&record), Some(69_104_179));
        assert_eq!(rao_to_tao(69_104_179).unwrap().to_string(), "0.069104179");
        assert_eq!(parse_account(&record[..20]), None);
    }

    #[test]
    fn stakes_are_valued_at_their_subnets_prices() {
        let key = ss58_decode(ALICE).unwrap();
        let mut raw = compact_bytes(2);
        raw.extend(stake(&key, 0, 5 * RAO)); // root: alpha is TAO
        raw.extend(stake(&key, 64, 240_588_661_500_000)); // a subnet's alpha, a big compact
        let stakes = parse_stakes(&raw, &key).unwrap();
        assert_eq!(stakes, vec![(0, 5 * RAO), (64, 240_588_661_500_000)]);

        let mut prices_raw = compact_bytes(2);
        for (netuid, price) in [(0u16, 1_000_000_000u64), (64, 4_889_334)] {
            prices_raw.extend(netuid.to_le_bytes());
            prices_raw.extend(price.to_le_bytes());
        }
        let prices = parse_prices(&prices_raw).unwrap();
        // 5 TAO + 240588.6615 alpha × 0.004889334 TAO
        assert_eq!(stakes_in_rao(&stakes, &prices), Some(5 * RAO + 1_176_318_322_686));

        // no stake at all is an empty list, not an error
        assert_eq!(parse_stakes(&[0], &key), Some(vec![]));
        // a subnet with no price is not silently counted as zero
        assert_eq!(stakes_in_rao(&[(7, RAO)], &prices), None);
        // a drifted layout is refused: trailing bytes, or somebody else's coldkey
        raw.push(0);
        assert_eq!(parse_stakes(&raw, &key), None);
        assert_eq!(parse_stakes(&raw[..raw.len() - 1], &[9u8; 32]), None);
    }

    #[test]
    fn the_breakdown_says_what_the_amount_is_made_of() {
        assert_eq!(
            breakdown(69_104_179, 0, &[]),
            "free 0.0691 + staked 0 (this coldkey has no stake on any subnet)"
        );
        assert_eq!(
            breakdown(155_165_301, 1_273_473_045_009, &[(1, 1), (1, 2), (0, 3)]),
            "free 0.1552 + staked 1273.473 (3 stakes, subnets 0, 1)"
        );
    }

    #[test]
    fn only_a_tao_row_with_an_address_is_read() {
        let rows = vec![
            ("TAO".to_string(), "deai".to_string(), ALICE.to_string()),
            ("TAO".to_string(), "deai".to_string(), "todo".to_string()),
            ("DOT".to_string(), "performance".to_string(), ALICE.to_string()),
        ];
        assert_eq!(get_tao_accounts(&rows), vec![("deai".to_string(), ALICE.to_string())]);
    }
}
