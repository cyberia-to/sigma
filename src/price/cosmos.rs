use rust_decimal::Decimal;
use serde_json::Value;

use super::lighter::BalanceOverride;

/// A Cosmos SDK chain whose accounts are read over its public REST door.
struct Chain {
    token: &'static str,
    /// The address prefix with its separator, `genesis1`.
    prefix: &'static str,
    /// REST roots, tried in turn.
    rest: &'static [&'static str],
    denom: &'static str,
    decimals: u32,
}

/// One entry per chain; a row is read when its token and its address prefix agree.
const CHAINS: &[Chain] = &[
    Chain {
        token: "L1",
        prefix: "genesis1",
        rest: &["https://api.genesisl1.org"],
        denom: "el1",
        decimals: 18,
    },
    Chain {
        token: "GNK",
        prefix: "gonka1",
        rest: &["https://node1.gonka.ai:8443/chain-api", "https://node2.gonka.ai:8443/chain-api"],
        denom: "ngonka",
        decimals: 9,
    },
    Chain {
        token: "ALLO",
        prefix: "allo1",
        rest: &["https://allora-api.mainnet.allora.network", "https://allora-api.polkachu.com"],
        denom: "uallo",
        decimals: 18,
    },
    Chain {
        token: "ATOM",
        prefix: "cosmos1",
        rest: &["https://cosmos-rest.publicnode.com", "https://cosmos-api.polkachu.com", "https://rest.cosmos.directory/cosmoshub"],
        denom: "uatom",
        decimals: 6,
    },
    Chain {
        token: "TIA",
        prefix: "celestia1",
        rest: &["https://celestia-rest.publicnode.com", "https://celestia-api.polkachu.com", "https://rest.cosmos.directory/celestia"],
        denom: "utia",
        decimals: 6,
    },
    Chain {
        token: "AKT",
        prefix: "akash1",
        rest: &["https://akash-rest.publicnode.com", "https://akash-api.polkachu.com", "https://rest.cosmos.directory/akash"],
        denom: "uakt",
        decimals: 6,
    },
];

fn chain_of(token: &str, neuron: &str) -> Option<&'static Chain> {
    CHAINS.iter().find(|c| {
        c.token == token
            && neuron.len() > c.prefix.len() + 30
            && neuron.starts_with(c.prefix)
            // The address goes into a path: nothing but bech32's own alphabet.
            && neuron.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
    })
}

/// Collect Cosmos accounts from positions: (token, strategy, neuron) triples.
pub fn get_cosmos_accounts(positions: &[(String, String, String)]) -> Vec<(String, String, String)> {
    positions
        .iter()
        .filter(|(token, _, neuron)| chain_of(token, neuron).is_some())
        .cloned()
        .collect()
}

/// An amount in base units: a whole number, or a decimal whose fraction (dust
/// below one base unit, as rewards carry) is dropped.
fn units(amount: &Value) -> Option<u128> {
    amount.as_str()?.split('.').next()?.parse().ok()
}

/// The amount of one coin `{"denom", "amount"}` when it is the chain's own.
fn coin(coin: &Value, denom: &str) -> Option<u128> {
    if coin.get("denom")?.as_str()? != denom {
        return Some(0);
    }
    units(coin.get("amount")?)
}

/// A list the node cut short would be an undercount: refuse it.
fn whole(data: &Value) -> Option<()> {
    match data.get("pagination").and_then(|p| p.get("next_key")) {
        None | Some(Value::Null) => Some(()),
        Some(_) => None,
    }
}

/// `/bank/…/by_denom`: `{"balance": coin}`.
fn parse_free(data: &Value, denom: &str) -> Option<u128> {
    coin(data.get("balance")?, denom)
}

/// `/staking/…/delegations/<addr>`: `{"delegation_responses": [{"balance": coin}]}`.
/// Returns the sum and how many delegations hold something.
fn parse_staked(data: &Value, denom: &str) -> Option<(u128, usize)> {
    whole(data)?;
    let mut sum = 0u128;
    let mut count = 0;
    for d in data.get("delegation_responses")?.as_array()? {
        let amount = coin(d.get("balance")?, denom)?;
        if amount > 0 {
            count += 1;
        }
        sum = sum.checked_add(amount)?;
    }
    Some((sum, count))
}

/// `/staking/…/unbonding_delegations`: `{"unbonding_responses": [{"entries": [{"balance": "…"}]}]}`.
fn parse_unbonding(data: &Value) -> Option<u128> {
    whole(data)?;
    let mut sum = 0u128;
    for u in data.get("unbonding_responses")?.as_array()? {
        for e in u.get("entries")?.as_array()? {
            sum = sum.checked_add(units(e.get("balance")?)?)?;
        }
    }
    Some(sum)
}

/// `/distribution/…/rewards`: `{"total": [coin]}`.
fn parse_rewards(data: &Value, denom: &str) -> Option<u128> {
    let mut sum = 0u128;
    for c in data.get("total")?.as_array()? {
        sum = sum.checked_add(coin(c, denom)?)?;
    }
    Some(sum)
}

fn to_token(units: u128, decimals: u32) -> Option<Decimal> {
    Decimal::try_from_i128_with_scale(i128::try_from(units).ok()?, decimals)
        .ok()
        .map(|d| d.normalize())
}

/// What the amount is made of, for the hover on the live mark.
fn breakdown(free: u128, staked: u128, delegations: usize, unbonding: u128, rewards: u128, decimals: u32) -> String {
    let t = |u: u128| to_token(u, decimals).map(|d| d.round_dp(4).normalize().to_string()).unwrap_or_default();
    format!(
        "free {} + staked {} ({} delegation{}) + unbonding {} + rewards {}",
        t(free),
        t(staked),
        delegations,
        if delegations == 1 { "" } else { "s" },
        t(unbonding),
        t(rewards),
    )
}

async fn get(client: &reqwest::Client, url: &str, what: &str) -> Result<Value, String> {
    let response = client.get(url).send().await.map_err(|e| format!("{}: {}", what, e))?;
    if !response.status().is_success() {
        return Err(format!("{}: HTTP {}", what, response.status()));
    }
    response.json().await.map_err(|e| format!("{}: parse: {}", what, e))
}

/// Fetch what each account holds on its chain: free, delegated, unbonding and
/// unclaimed rewards — everything that is the account's own.
pub async fn fetch_cosmos_balances(
    accounts: &[(String, String, String)],
) -> (Vec<BalanceOverride>, Vec<String>) {
    let mut results = Vec::new();
    let mut errors = Vec::new();
    if accounts.is_empty() {
        return (results, errors);
    }
    let client = match reqwest::Client::builder().timeout(std::time::Duration::from_secs(15)).build() {
        Ok(client) => client,
        Err(e) => return (results, vec![format!("cosmos client: {}", e)]),
    };

    for (token, strategy, address) in accounts {
        let Some(c) = chain_of(token, address) else { continue };
        // "L1 genesis1qn8sr" — enough to tell the accounts apart in an error.
        let short: String = address.chars().take(c.prefix.len() + 6).collect();
        let name = format!("{} {}", c.token, short);

        // The doors of a chain in turn; the last refusal is the one reported.
        let mut read = Err(format!("{}: no door", name));
        for root in c.rest {
            read = read_account(&client, c, root, address, &name).await;
            if read.is_ok() {
                break;
            }
        }
        match read {
            Ok((amount, note)) => results.push(BalanceOverride {
                strategy: strategy.clone(),
                neuron: address.clone(),
                token: Some(c.token.to_string()),
                amount,
                note: Some(note),
            }),
            Err(e) => errors.push(e),
        }
    }

    (results, errors)
}

/// One account through one door: the amount and what it is made of.
async fn read_account(
    client: &reqwest::Client,
    c: &Chain,
    root: &str,
    address: &str,
    name: &str,
) -> Result<(Decimal, String), String> {
    let bad = |part: &str| format!("{}: no {} in response", name, part);

    let data = get(client, &format!("{}/cosmos/bank/v1beta1/balances/{}/by_denom?denom={}", root, address, c.denom), name).await?;
    let free = parse_free(&data, c.denom).ok_or_else(|| bad("balance"))?;

    let data = get(client, &format!("{}/cosmos/staking/v1beta1/delegations/{}?pagination.limit=1000", root, address), name).await?;
    let (staked, delegations) = parse_staked(&data, c.denom).ok_or_else(|| bad("delegations"))?;

    let data = get(client, &format!("{}/cosmos/staking/v1beta1/delegators/{}/unbonding_delegations?pagination.limit=1000", root, address), name).await?;
    let unbonding = parse_unbonding(&data).ok_or_else(|| bad("unbonding"))?;

    let data = get(client, &format!("{}/cosmos/distribution/v1beta1/delegators/{}/rewards", root, address), name).await?;
    let rewards = parse_rewards(&data, c.denom).ok_or_else(|| bad("rewards"))?;

    let total = free
        .checked_add(staked)
        .and_then(|s| s.checked_add(unbonding))
        .and_then(|s| s.checked_add(rewards))
        .and_then(|s| to_token(s, c.decimals))
        .ok_or_else(|| format!("{}: amount out of range", name))?;

    Ok((total, breakdown(free, staked, delegations, unbonding, rewards, c.decimals)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ADDR: &str = "genesis1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq";

    #[test]
    fn a_row_is_read_when_token_and_prefix_agree() {
        let rows = vec![
            ("L1".to_string(), "cyber".to_string(), ADDR.to_string()),
            ("L1".to_string(), "cyber".to_string(), "0x1111000000000000000000000000000000001111".to_string()),
            ("ATOM".to_string(), "cyber".to_string(), ADDR.to_string()),
            ("L1".to_string(), "cyber".to_string(), format!("{}/../x", ADDR)),
            ("L1".to_string(), "cyber".to_string(), String::new()),
            ("GNK".to_string(), "deai".to_string(), "gonka1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq".to_string()),
            ("ALLO".to_string(), "deai".to_string(), "allo1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq".to_string()),
            ("AKT".to_string(), "deai".to_string(), "akash1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq".to_string()),
            // An address of another chain under the token is not read.
            ("ATOM".to_string(), "cosmos".to_string(), "akash1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq".to_string()),
        ];
        assert_eq!(get_cosmos_accounts(&rows), vec![rows[0].clone(), rows[5].clone(), rows[6].clone(), rows[7].clone()]);
        assert_eq!(to_token(3_417_728_820_000, 9).unwrap().to_string(), "3417.72882");
    }

    #[test]
    fn the_parts_of_an_account() {
        let free = json!({ "balance": { "denom": "el1", "amount": "988000000000000000" } });
        assert_eq!(parse_free(&free, "el1"), Some(988_000_000_000_000_000));
        assert_eq!(parse_free(&json!({ "code": 3, "message": "bad address" }), "el1"), None);

        let staked = json!({
            "delegation_responses": [
                { "delegation": { "shares": "0.5" }, "balance": { "denom": "el1", "amount": "0" } },
                { "delegation": { "shares": "2" }, "balance": { "denom": "el1", "amount": "2000000000000000000" } },
            ],
            "pagination": { "next_key": null, "total": "0" },
        });
        assert_eq!(parse_staked(&staked, "el1"), Some((2_000_000_000_000_000_000, 1)));

        let unbonding = json!({
            "unbonding_responses": [
                { "entries": [{ "balance": "5" }, { "balance": "7" }] },
                { "entries": [{ "balance": "1" }] },
            ],
            "pagination": { "next_key": null },
        });
        assert_eq!(parse_unbonding(&unbonding), Some(13));
        assert_eq!(parse_unbonding(&json!({ "unbonding_responses": [], "pagination": { "next_key": null } })), Some(0));

        let rewards = json!({
            "rewards": [],
            "total": [
                { "denom": "el1", "amount": "61609934140612559.740000000000000000" },
                { "denom": "other", "amount": "5.0" },
            ],
        });
        assert_eq!(parse_rewards(&rewards, "el1"), Some(61_609_934_140_612_559));
        assert_eq!(parse_rewards(&json!({ "rewards": [], "total": [] }), "el1"), Some(0));
    }

    #[test]
    fn a_list_cut_short_is_refused() {
        let cut = json!({ "delegation_responses": [], "pagination": { "next_key": "AAAA" } });
        assert_eq!(parse_staked(&cut, "el1"), None);
    }

    #[test]
    fn base_units_become_tokens() {
        assert_eq!(to_token(988_000_000_000_000_000, 18).unwrap().to_string(), "0.988");
        assert_eq!(to_token(230_000 * 10u128.pow(18), 18).unwrap().to_string(), "230000");
        assert_eq!(to_token(0, 18).unwrap(), Decimal::ZERO);
        assert_eq!(
            breakdown(988_000_000_000_000_000, 0, 0, 0, 61_609_934_140_612_559, 18),
            "free 0.988 + staked 0 (0 delegations) + unbonding 0 + rewards 0.0616",
        );
    }
}
