use rust_decimal::Decimal;
use std::collections::BTreeMap;
use crate::app::LiqFilter;
use crate::data::position::{Liquidity, Position};

#[derive(Debug, Clone)]
pub struct AggRow {
    pub label: String,
    pub total_eth: Decimal,
    pub total_usd: Decimal,
    pub count: usize,
    pub pct: Decimal,
}

pub fn aggregate_by_token(positions: &[Position]) -> Vec<AggRow> {
    let mut map: BTreeMap<String, (Decimal, Decimal, usize)> = BTreeMap::new();
    let total_eth = total_valuation_eth(positions);

    for p in positions {
        let entry = map.entry(p.token.clone()).or_insert((Decimal::ZERO, Decimal::ZERO, 0));
        entry.0 += p.valuation_eth;
        entry.1 += p.valuation_usd;
        entry.2 += 1;
    }

    let mut rows: Vec<AggRow> = map.into_iter().map(|(token, (eth, usd, count))| {
        let pct = if total_eth > Decimal::ZERO { eth * Decimal::from(100) / total_eth } else { Decimal::ZERO };
        AggRow { label: token, total_eth: eth, total_usd: usd, count, pct }
    }).collect();

    rows.sort_by(|a, b| b.total_eth.cmp(&a.total_eth));
    rows
}

pub fn aggregate_by_liquidity(positions: &[Position]) -> Vec<AggRow> {
    let mut map: std::collections::HashMap<Liquidity, (Decimal, Decimal, usize)> = std::collections::HashMap::new();
    let total_eth = total_valuation_eth(positions);

    for p in positions {
        let entry = map.entry(p.liquidity).or_insert((Decimal::ZERO, Decimal::ZERO, 0));
        entry.0 += p.valuation_eth;
        entry.1 += p.valuation_usd;
        entry.2 += 1;
    }

    let mut rows: Vec<(Liquidity, AggRow)> = map.into_iter().map(|(liq, (eth, usd, count))| {
        let pct = if total_eth > Decimal::ZERO { eth * Decimal::from(100) / total_eth } else { Decimal::ZERO };
        (liq, AggRow { label: liq.as_str().to_string(), total_eth: eth, total_usd: usd, count, pct })
    }).collect();

    rows.sort_by_key(|(liq, _)| liq.order());
    rows.into_iter().map(|(_, row)| row).collect()
}

/// One row per strategy. A position stands whole under each of its
/// strategies, so the shares add up to more than the total once a position
/// carries two.
pub fn aggregate_by_strategy(positions: &[Position]) -> Vec<AggRow> {
    let mut map: BTreeMap<String, (Decimal, Decimal, usize)> = BTreeMap::new();
    let total_eth = total_valuation_eth(positions);

    for p in positions {
        for name in p.strategies() {
            let entry = map.entry(name.to_lowercase()).or_insert((Decimal::ZERO, Decimal::ZERO, 0));
            entry.0 += p.valuation_eth;
            entry.1 += p.valuation_usd;
            entry.2 += 1;
        }
    }

    let mut rows: Vec<AggRow> = map.into_iter().map(|(label, (eth, usd, count))| {
        let pct = if total_eth > Decimal::ZERO { eth * Decimal::from(100) / total_eth } else { Decimal::ZERO };
        AggRow { label, total_eth: eth, total_usd: usd, count, pct }
    }).collect();

    rows.sort_by(|a, b| b.total_eth.cmp(&a.total_eth));
    rows
}

#[derive(Debug, Clone)]
pub enum SourceRow {
    Header { source: String, count: usize, total_eth: Decimal, total_usd: Decimal },
    Position { token: String, neuron: String, amount: Decimal, eth_val: Decimal, usd_val: Decimal },
}

pub fn positions_by_source(positions: &[Position]) -> Vec<SourceRow> {
    let mut groups: BTreeMap<String, Vec<&Position>> = BTreeMap::new();
    for p in positions {
        groups.entry(p.source.clone()).or_default().push(p);
    }

    // Sort groups by total ETH desc
    let mut sorted_groups: Vec<_> = groups.into_iter().map(|(source, mut pos)| {
        pos.sort_by(|a, b| b.valuation_eth.cmp(&a.valuation_eth));
        let total_eth: Decimal = pos.iter().map(|p| p.valuation_eth).sum();
        let total_usd: Decimal = pos.iter().map(|p| p.valuation_usd).sum();
        (source, pos, total_eth, total_usd)
    }).collect();
    sorted_groups.sort_by(|a, b| b.2.cmp(&a.2));

    let mut rows = Vec::new();
    for (source, positions, total_eth, total_usd) in sorted_groups {
        rows.push(SourceRow::Header {
            source,
            count: positions.len(),
            total_eth,
            total_usd,
        });
        for p in positions {
            rows.push(SourceRow::Position {
                token: p.token.clone(),
                neuron: p.neuron.clone(),
                amount: p.amount,
                eth_val: p.valuation_eth,
                usd_val: p.valuation_usd,
            });
        }
    }
    rows
}

pub fn total_valuation_eth(positions: &[Position]) -> Decimal {
    positions.iter().map(|p| p.valuation_eth).sum()
}

/// `token=eth`, `strategy=cash`, `liquidity=never`, `source=main`: the whole
/// field, where plain text would also catch every row that merely contains
/// it. A strategy matches a row that carries it among its others. `tag=` and
/// `liq=` are the fields' shorter names from before, still read.
fn matches_field(p: &Position, filter: &str) -> Option<bool> {
    let (field, value) = filter.split_once('=')?;
    Some(match field {
        "token" => p.token.to_lowercase() == value,
        "strategy" | "tag" => p.has_strategy(value),
        "source" => p.source.to_lowercase() == value,
        "liquidity" | "liq" => p.liquidity.as_str() == value,
        "kind" => p.kind.as_str() == value,
        "unlock" => p.unlock.key(crate::data::position::today()) == value,
        _ => return None,
    })
}

/// The one filter: text over token, source, strategy, liquidity and neuron,
/// then the liquid / illiquid cut. `filter` is already lowercased.
fn matches(p: &Position, filter: &str, liq: LiqFilter) -> bool {
    let text_ok = filter.is_empty()
        || matches_field(p, filter).unwrap_or_else(|| {
            p.token.to_lowercase().contains(filter)
                || p.source.to_lowercase().contains(filter)
                || p.strategy.to_lowercase().contains(filter)
                || p.liquidity.as_str().contains(filter)
                || p.neuron.to_lowercase().contains(filter)
        });
    let illiquid = matches!(p.liquidity, Liquidity::Never | Liquidity::Decade | Liquidity::Year);
    let liq_ok = match liq {
        LiqFilter::All => true,
        LiqFilter::Illiquid => illiquid,
        LiqFilter::Liquid => !illiquid,
    };
    text_ok && liq_ok
}

/// Indices into `positions` of the rows the filter keeps, in order.
pub fn filter_indices(positions: &[Position], filter: &str, liq: LiqFilter) -> Vec<usize> {
    let f = filter.to_lowercase();
    positions
        .iter()
        .enumerate()
        .filter(|(_, p)| matches(p, &f, liq))
        .map(|(i, _)| i)
        .collect()
}

pub fn filter_positions<'a>(positions: &'a [Position], filter: &str, liq: LiqFilter) -> Vec<&'a Position> {
    filter_indices(positions, filter, liq)
        .into_iter()
        .map(|i| &positions[i])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::position::tests::position;

    fn book() -> Vec<Position> {
        vec![
            position("main", "ETH", "year", "performance", "0xecc3"),
            position("main", "AR", "year", "storage", "J4FD6"),
            position("home", "USDC", "now", "war", "719029"),
            position("arch", "GRIN", "never", "escape", "grin17p0"),
        ]
    }

    #[test]
    fn text_matches_any_column_and_a_field_matches_whole() {
        let b = book();
        // "ar" is in AR, in "war", in "arch" and in "year"…
        assert_eq!(filter_indices(&b, "AR", LiqFilter::All), vec![0, 1, 2, 3]);
        // …the field form names the token alone.
        assert_eq!(filter_indices(&b, "token=AR", LiqFilter::All), vec![1]);
        assert_eq!(filter_indices(&b, "strategy=war", LiqFilter::All), vec![2]);
        assert_eq!(filter_indices(&b, "liq=year", LiqFilter::All), vec![0, 1]);
        assert_eq!(filter_indices(&b, "source=main", LiqFilter::All), vec![0, 1]);
        // A neuron is searched too, and the row keeps its index in the file.
        assert_eq!(filter_indices(&b, "grin17", LiqFilter::All), vec![3]);
    }

    #[test]
    fn a_row_stands_under_each_of_its_strategies() {
        let mut b = book();
        b[1].strategy = "storage, Escape".to_string();
        b[3].strategy = " escape ,pow,, ".to_string();
        for (p, usd) in b.iter_mut().zip([10, 20, 30, 40]) {
            p.valuation_usd = Decimal::from(usd);
            p.valuation_eth = Decimal::from(usd);
        }
        // A strategy finds the rows that carry it among others, whatever its case…
        assert_eq!(filter_indices(&b, "strategy=escape", LiqFilter::All), vec![1, 3]);
        assert_eq!(filter_indices(&b, "strategy=pow", LiqFilter::All), vec![3]);
        // …and only as a whole name; `tag=` and `liq=` are still read.
        assert_eq!(filter_indices(&b, "strategy=esc", LiqFilter::All), Vec::<usize>::new());
        assert_eq!(filter_indices(&b, "tag=storage", LiqFilter::All), vec![1]);
        assert_eq!(filter_indices(&b, "liquidity=year", LiqFilter::All), filter_indices(&b, "liq=year", LiqFilter::All));

        let rows = aggregate_by_strategy(&b);
        let row = |label: &str| rows.iter().find(|r| r.label == label).map(|r| (r.total_usd, r.count));
        assert_eq!(row("pow"), Some((Decimal::from(40), 1)));
        assert_eq!(row("storage"), Some((Decimal::from(20), 1)));
        // "Escape" and "escape" are one strategy.
        assert_eq!(row("escape"), Some((Decimal::from(60), 2)));
        assert_eq!(rows.len(), 5);

        use crate::data::position::normalize_strategies;
        assert_eq!(normalize_strategies(" escape ,pow,, Pow,escape"), "escape, pow");
        assert_eq!(normalize_strategies("priv comp"), "priv comp");
        assert_eq!(normalize_strategies(" , "), "");
    }

    #[test]
    fn the_liquidity_cut_splits_the_book_in_two() {
        let b = book();
        assert_eq!(filter_indices(&b, "", LiqFilter::Liquid), vec![2]);
        assert_eq!(filter_indices(&b, "", LiqFilter::Illiquid), vec![0, 1, 3]);
        assert_eq!(filter_positions(&b, "main", LiqFilter::Illiquid).len(), 2);
    }
}
