use rust_decimal::Decimal;

use super::lighter::BalanceOverride;

/// 1 NOCK = 2^16 nicks.
const NICKS_PER_NOCK: u64 = 65536;

/// API key for nockblocks.com: env NOCKBLOCKS_API_KEY or ~/.sigma/nockblocks.key.
fn api_key() -> Option<String> {
    if let Ok(k) = std::env::var("NOCKBLOCKS_API_KEY") {
        let k = k.trim().to_string();
        if !k.is_empty() {
            return Some(k);
        }
    }
    let path = dirs::home_dir()?.join(".sigma").join("nockblocks.key");
    let k = std::fs::read_to_string(path).ok()?.trim().to_string();
    if k.is_empty() { None } else { Some(k) }
}

/// Collect Nockchain addresses from positions: (token, strategy, neuron) triples.
/// A NOCK position qualifies when its neuron field holds a base58 address.
pub fn get_nock_accounts(positions: &[(String, String, String)]) -> Vec<(String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| token == "NOCK" && neuron.len() > 40)
        .map(|(_, strategy, neuron)| (strategy.clone(), neuron.clone()))
        .collect()
}

/// Fetch on-chain NOCK balance for each address by summing unspent notes
/// via nockblocks.com getNotesByAddress. Silently no-op without an API key.
pub async fn fetch_nock_balances(
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }
    let Some(key) = api_key() else {
        return Ok(Vec::new());
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("NOCK client: {}", e))?;

    let mut results = Vec::new();

    for (strategy, address) in accounts {
        let short = &address[..8.min(address.len())];
        let body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": "1",
            "method": "getNotesByAddress",
            "params": [{"address": address, "showSpent": false}],
        });

        let response = client
            .post("https://nockblocks.com/rpc/v1")
            .header("x-api-key", &key)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("NOCK {}: {}", short, e))?;

        if !response.status().is_success() {
            return Err(format!("NOCK {}: HTTP {}", short, response.status()));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("NOCK {}: parse: {}", short, e))?;

        if let Some(err) = data.get("error") {
            return Err(format!("NOCK {}: rpc: {}", short, err));
        }

        // Live API returns result as a bare array of notes with an `assets` field;
        // docs describe {notes: [...]} with `asset` — accept both shapes.
        let result = data
            .get("result")
            .ok_or_else(|| format!("NOCK {}: no result in response", short))?;
        let notes = result
            .as_array()
            .or_else(|| result.get("notes").and_then(|n| n.as_array()))
            .ok_or_else(|| format!("NOCK {}: no notes in response", short))?;

        let mut nicks = Decimal::ZERO;
        for note in notes {
            if note.get("spent").and_then(|s| s.as_bool()).unwrap_or(false) {
                continue;
            }
            let asset = match note.get("assets").or_else(|| note.get("asset")) {
                Some(serde_json::Value::Number(n)) => n
                    .as_u64()
                    .map(Decimal::from)
                    .or_else(|| n.as_f64().and_then(|f| Decimal::try_from(f).ok()))
                    .unwrap_or(Decimal::ZERO),
                Some(serde_json::Value::String(s)) => {
                    s.parse::<Decimal>().unwrap_or(Decimal::ZERO)
                }
                _ => Decimal::ZERO,
            };
            nicks += asset;
        }

        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: address.clone(),
            token: None,
            amount: nicks / Decimal::from(NICKS_PER_NOCK),
            note: None,
        });
    }

    Ok(results)
}
