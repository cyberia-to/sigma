use rust_decimal::Decimal;

use super::lighter::BalanceOverride;

/// Keyless Ethereum JSON-RPC endpoints, tried in order.
const ETH_RPC_HOSTS: [&str; 2] = [
    "https://ethereum-rpc.publicnode.com",
    "https://cloudflare-eth.com",
];

/// ERC-20/721 contracts on mainnet: symbol -> (contract, decimals).
/// AZP = Urbit points; the contract here is the Ecliptic ERC-721 that names
/// the token, the amount is read from Azimuth as the count of stars.
const TOKEN_MAP: [(&str, &str, u32); 4] = [
    ("USDT", "0xdAC17F958D2ee523a2206206994597C13D831ec7", 6),
    ("USDC", "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48", 6),
    ("XAUT", "0x68749665FF8D2d112Fa859AA293F07A622782F38", 6),
    ("AZP", "0x33EeCbf908478C10614626A9D304bfe18B78DD73", 0),
];

fn is_eth_address(s: &str) -> bool {
    s.len() == 42 && s.starts_with("0x") && s[2..].chars().all(|c| c.is_ascii_hexdigit())
}

fn token_contract(token: &str) -> Option<(&'static str, u32)> {
    TOKEN_MAP
        .iter()
        .find(|(sym, _, _)| *sym == token)
        .map(|(_, contract, decimals)| (*contract, *decimals))
}

/// Collect Ethereum accounts from positions: (token, strategy, neuron) triples.
/// Qualifies when neuron is an 0x address and token is ETH or a known contract.
pub fn get_eth_accounts(positions: &[(String, String, String)]) -> Vec<(String, String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| {
            is_eth_address(neuron) && (token == "ETH" || token_contract(token).is_some())
        })
        .cloned()
        .collect()
}

/// Urbit's Azimuth: the ledger of points, `getOwnedPoints(address) -> uint32[]`.
const AZIMUTH: &str = "0x223c067F8CF28ae173EE5CafEa60cA44C335fecB";

/// An ABI-encoded `uint32[]`: the offset word, the length word, one word per point.
fn parse_points(hex: &str) -> Option<Vec<u32>> {
    let hex = hex.trim_start_matches("0x");
    if hex.len() % 64 != 0 || !hex.is_ascii() {
        return None;
    }
    let word = |i: usize| -> Option<u64> {
        let w = hex.get(i * 64..(i + 1) * 64)?;
        // A point is 32 bits: anything above them is not a list of points.
        if w[..48].bytes().any(|b| b != b'0') {
            return None;
        }
        u64::from_str_radix(&w[48..], 16).ok()
    };
    if word(0)? != 32 {
        return None;
    }
    let len = word(1)? as usize;
    if hex.len() / 64 != len + 2 {
        return None;
    }
    (0..len).map(|i| u32::try_from(word(i + 2)?).ok()).collect()
}

/// The AZP amount is the stars: the price is a star's floor, and a planet is
/// worth a hundredth of it, a galaxy hundreds of times more. The note says
/// what else the address owns.
fn stars_of(points: &[u32]) -> (Decimal, String) {
    let galaxies = points.iter().filter(|&&p| p < 256).count();
    let stars = points.iter().filter(|&&p| (256..65_536).contains(&p)).count();
    let planets = points.len() - galaxies - stars;
    let s = |n: usize| if n == 1 { "" } else { "s" };
    let mut note = format!("{} star{}", stars, s(stars));
    if galaxies + planets > 0 {
        let mut other = Vec::new();
        if galaxies > 0 {
            other.push(format!("{} galax{}", galaxies, if galaxies == 1 { "y" } else { "ies" }));
        }
        if planets > 0 {
            other.push(format!("{} planet{}", planets, s(planets)));
        }
        note.push_str(&format!("; also {} — not in the amount", other.join(" and ")));
    }
    (Decimal::from(stars as u64), note)
}

fn hex_to_decimal(hex: &str, decimals: u32) -> Option<Decimal> {
    let raw = u128::from_str_radix(hex.trim_start_matches("0x"), 16).ok()?;
    let value = Decimal::from_i128_with_scale(i128::try_from(raw).ok()?, 0);
    Some(value / Decimal::from(10u64.pow(decimals.min(18))))
}

/// Fetch ETH + ERC-20 balances in a single batched JSON-RPC request.
pub async fn fetch_eth_balances(
    accounts: &[(String, String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("ETH client: {}", e))?;

    let mut batch = Vec::new();
    for (id, (token, _, neuron)) in accounts.iter().enumerate() {
        let req = if token == "ETH" {
            serde_json::json!({
                "jsonrpc": "2.0", "id": id,
                "method": "eth_getBalance",
                "params": [neuron, "latest"],
            })
        } else {
            let (contract, _) = token_contract(token).unwrap();
            // balanceOf(address); for Urbit, Azimuth's list of the owner's points.
            let (contract, selector) = if token == "AZP" { (AZIMUTH, "0333d499") } else { (contract, "70a08231") };
            let data = format!("0x{}{:0>64}", selector, neuron[2..].to_lowercase());
            serde_json::json!({
                "jsonrpc": "2.0", "id": id,
                "method": "eth_call",
                "params": [{"to": contract, "data": data}, "latest"],
            })
        };
        batch.push(req);
    }

    let mut last_err = String::new();
    let mut responses = None;
    for host in ETH_RPC_HOSTS {
        match client.post(host).json(&batch).send().await {
            Ok(r) if r.status().is_success() => match r.json::<serde_json::Value>().await {
                Ok(v) => {
                    responses = Some(v);
                    break;
                }
                Err(e) => last_err = format!("ETH parse: {}", e),
            },
            Ok(r) => last_err = format!("ETH: HTTP {}", r.status()),
            Err(e) => last_err = format!("ETH: {}", e),
        }
    }
    let Some(responses) = responses else { return Err(last_err) };
    let responses = responses
        .as_array()
        .ok_or_else(|| "ETH: batch response is not an array".to_string())?;

    let mut results = Vec::new();
    for resp in responses {
        let Some(id) = resp.get("id").and_then(|v| v.as_u64()) else { continue };
        let Some((token, strategy, neuron)) = accounts.get(id as usize) else { continue };
        let Some(hex) = resp.get("result").and_then(|v| v.as_str()) else {
            // per-call error (e.g. revert) — skip this position, don't fail the batch
            continue;
        };
        if token == "AZP" {
            let Some(points) = parse_points(hex) else { continue };
            let (amount, note) = stars_of(&points);
            results.push(BalanceOverride {
                strategy: strategy.clone(),
                neuron: neuron.clone(),
                token: Some(token.clone()),
                amount,
                note: Some(note),
            });
            continue;
        }
        let decimals = if token == "ETH" {
            18
        } else {
            token_contract(token).map(|(_, d)| d).unwrap_or(18)
        };
        let Some(amount) = hex_to_decimal(hex, decimals) else { continue };
        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: neuron.clone(),
            token: Some(token.clone()),
            amount,
            note: None,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(points: &[u32]) -> String {
        let mut hex = format!("0x{:064x}{:064x}", 32, points.len());
        for p in points {
            hex.push_str(&format!("{:064x}", p));
        }
        hex
    }

    #[test]
    fn the_stars_among_the_points() {
        // What the chain answered for a real owner: twelve stars and four planets.
        let points = [
            63181, 53688, 6423552, 46616, 51128, 51896, 27042, 11940308, 36399, 27805, 1818519970,
            912484770, 50616, 52408, 53486, 53176,
        ];
        let read = parse_points(&encoded(&points)).unwrap();
        assert_eq!(read, points);
        let (amount, note) = stars_of(&read);
        assert_eq!(amount.to_string(), "12");
        assert_eq!(note, "12 stars; also 4 planets — not in the amount");

        assert_eq!(stars_of(&[300]).1, "1 star");
        assert_eq!(stars_of(&[7, 300, 70000]).1, "1 star; also 1 galaxy and 1 planet — not in the amount");
        assert_eq!(parse_points(&encoded(&[])).unwrap(), Vec::<u32>::new());
    }

    #[test]
    fn an_answer_that_is_no_list_of_points_is_refused() {
        // A bare number (what balanceOf answers), a cut list, a point wider than 32 bits.
        assert!(parse_points(&format!("0x{:064x}", 16)).is_none());
        let cut = encoded(&[300, 301]);
        assert!(parse_points(&cut[..cut.len() - 64]).is_none());
        assert!(parse_points(&format!("0x{:064x}{:064x}{:064x}", 32, 1, 1u64 << 32)).is_none());
        assert!(parse_points("0x").is_none());
    }

    /// Live diagnostic: ETH_SCAN=1 cargo test eth_live -- --nocapture
    #[tokio::test]
    async fn eth_live() {
        if std::env::var("ETH_SCAN").is_err() {
            return;
        }
        let accounts = vec![
            ("ETH".into(), "legacy".into(), "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045".into()),
            ("USDT".into(), "cash".into(), "0xde0B295669a9FD93d5F28D9Ec85E40f4cb697BAe".into()),
            ("XAUT".into(), "cash".into(), "0xde0B295669a9FD93d5F28D9Ec85E40f4cb697BAe".into()),
            ("AZP".into(), "collection".into(), "0x00000000219ab540356cBB839Cbe05303d7705Fa".into()),
        ];
        let r = fetch_eth_balances(&accounts).await;
        println!("eth balances: {:#?}", r);
    }
}
