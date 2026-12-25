use rust_decimal::Decimal;
use std::str::FromStr;

/// Balance override for a position identified by (strategy, neuron),
/// optionally narrowed by token when several positions share an address.
#[derive(Debug, Clone)]
pub struct BalanceOverride {
    pub strategy: String,
    pub neuron: String,
    pub token: Option<String>,
    pub amount: Decimal,
    /// What the amount is made of, when it is a sum (free + staked).
    pub note: Option<String>,
}

/// Collect Lighter account IDs from positions with strategy "war".
pub fn get_lighter_accounts(positions: &[(String, String)]) -> Vec<(String, String)> {
    positions
        .iter()
        .filter(|(strategy, neuron)| strategy == "war" && !neuron.is_empty())
        .cloned()
        .collect()
}

/// Fetch portfolio value from Lighter API for each account.
/// Returns balance overrides directly (no channel).
pub async fn fetch_lighter_balances(
    accounts: &[(String, String)],
) -> Result<Vec<BalanceOverride>, String> {
    if accounts.is_empty() {
        return Ok(Vec::new());
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Lighter client: {}", e))?;

    let mut results = Vec::new();

    for (strategy, neuron) in accounts {
        let url = format!(
            "https://mainnet.zklighter.elliot.ai/api/v1/account?by=index&value={}",
            neuron
        );

        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Lighter {}: {}", neuron, e))?;

        if !response.status().is_success() {
            return Err(format!("Lighter {}: HTTP {}", neuron, response.status()));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Lighter {}: parse: {}", neuron, e))?;

        let value_str = data
            .get("accounts")
            .and_then(|a| a.get(0))
            .and_then(|a| a.get("total_asset_value"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("Lighter {}: no total_asset_value", neuron))?;

        let amount = Decimal::from_str(value_str)
            .map_err(|e| format!("Lighter {}: decimal: {}", neuron, e))?;

        results.push(BalanceOverride {
            strategy: strategy.clone(),
            neuron: neuron.clone(),
            token: None,
            amount,
            note: None,
        });
    }

    Ok(results)
}
