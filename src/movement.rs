//! What came in and what went out. A movement is a change of the amount of
//! one position: read from a chain or typed by hand. One line each in
//! `movements.csv` of the database — `time,source,token,neuron,delta,usd,eth,how`.
//!
//! What is promised and has not moved yet lies in `flows.csv`, written by the
//! owner: `direction,usd,what,when`, where `when` is a day or `monthly`.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;

pub const HEADING: &str = "time,source,token,neuron,delta,usd,eth,how";
/// The window the page counts over, in days.
pub const WINDOW_DAYS: i64 = 30;

#[derive(Debug, Clone, PartialEq)]
pub struct Movement {
    pub time: DateTime<Utc>,
    pub source: String,
    pub token: String,
    pub neuron: String,
    pub delta: Decimal,
    pub usd: Decimal,
    pub eth: Decimal,
    /// `chain` when a reader saw it, `hand` when it was typed.
    pub how: String,
}

pub fn path() -> PathBuf {
    crate::db::file("movements.csv")
}

pub fn flows_path() -> PathBuf {
    crate::db::file("flows.csv")
}

fn field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn append(path: &Path, m: &Movement) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let fresh = !path.exists();
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    if fresh {
        writeln!(file, "{}", HEADING)?;
    }
    writeln!(
        file,
        "{},{},{},{},{},{},{},{}",
        m.time.format("%Y-%m-%dT%H:%M:%SZ"),
        field(&m.source),
        field(&m.token),
        field(&m.neuron),
        m.delta.normalize(),
        m.usd.round_dp(2),
        m.eth.round_dp(6),
        field(&m.how),
    )
}

/// Every movement of the file, oldest first; a line that does not parse is skipped.
pub fn load(path: &Path) -> Vec<Movement> {
    let Ok(mut reader) = csv::ReaderBuilder::new().has_headers(true).flexible(true).from_path(path) else {
        return Vec::new();
    };
    let mut all: Vec<Movement> = reader
        .records()
        .filter_map(|r| r.ok())
        .filter_map(|r| {
            Some(Movement {
                time: DateTime::parse_from_rfc3339(r.get(0)?).ok()?.with_timezone(&Utc),
                source: r.get(1)?.to_string(),
                token: r.get(2)?.to_string(),
                neuron: r.get(3)?.to_string(),
                delta: Decimal::from_str(r.get(4)?).ok()?,
                usd: Decimal::from_str(r.get(5)?).ok()?,
                eth: Decimal::from_str(r.get(6)?).ok()?,
                how: r.get(7).unwrap_or("hand").to_string(),
            })
        })
        .collect();
    all.sort_by_key(|m| m.time);
    all
}

/// One side of the window: its worth, and the positions that made it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Side {
    pub usd: Decimal,
    pub eth: Decimal,
    pub rows: Vec<Net>,
}

/// The net of one position over the window.
#[derive(Debug, Clone, PartialEq)]
pub struct Net {
    pub source: String,
    pub token: String,
    pub neuron: String,
    pub delta: Decimal,
    pub usd: Decimal,
    pub eth: Decimal,
    pub last: DateTime<Utc>,
    pub how: String,
}

/// The movements since `since`, netted position by position: a position whose
/// amount went up and down by the same lands on neither side. `keep` says
/// which positions count.
pub fn window(
    all: &[Movement],
    since: DateTime<Utc>,
    keep: impl Fn(&Movement) -> bool,
) -> (Side, Side) {
    let mut nets: BTreeMap<(String, String, String), Net> = BTreeMap::new();
    for m in all.iter().filter(|m| m.time >= since && keep(m)) {
        let net = nets
            .entry((m.source.clone(), m.token.clone(), m.neuron.clone()))
            .or_insert_with(|| Net {
                source: m.source.clone(),
                token: m.token.clone(),
                neuron: m.neuron.clone(),
                delta: Decimal::ZERO,
                usd: Decimal::ZERO,
                eth: Decimal::ZERO,
                last: m.time,
                how: m.how.clone(),
            });
        net.delta += m.delta;
        net.usd += m.usd;
        net.eth += m.eth;
        net.last = net.last.max(m.time);
        net.how = m.how.clone();
    }
    let (mut came, mut went) = (Side::default(), Side::default());
    for net in nets.into_values() {
        if net.delta > Decimal::ZERO {
            came.usd += net.usd;
            came.eth += net.eth;
            came.rows.push(net);
        } else if net.delta < Decimal::ZERO {
            went.usd -= net.usd;
            went.eth -= net.eth;
            went.rows.push(net);
        }
    }
    came.rows.sort_by(|a, b| b.usd.cmp(&a.usd));
    went.rows.sort_by(|a, b| a.usd.cmp(&b.usd));
    (came, went)
}

pub fn since(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::days(WINDOW_DAYS)
}

/// What is promised: dollars to come in and to go out within the window ahead.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Committed {
    pub came: Decimal,
    pub went: Decimal,
    pub lines: usize,
}

/// `flows.csv` — `direction,usd,what,when`. A `monthly` line counts once in a
/// window; a line with a day counts when the day falls inside it.
pub fn committed(path: &Path, today: NaiveDate) -> Option<Committed> {
    let mut reader = csv::ReaderBuilder::new().has_headers(true).flexible(true).from_path(path).ok()?;
    let mut sum = Committed::default();
    for r in reader.records().filter_map(|r| r.ok()) {
        let Some(usd) = r.get(1).and_then(|s| Decimal::from_str(s.trim()).ok()) else { continue };
        let when = r.get(3).unwrap_or("monthly").trim();
        let inside = match NaiveDate::parse_from_str(when, "%Y-%m-%d") {
            Ok(day) => day >= today && (day - today).num_days() <= WINDOW_DAYS,
            Err(_) => true,
        };
        if !inside {
            continue;
        }
        match r.get(0).map(str::trim) {
            Some("in") => sum.came += usd,
            Some("out") => sum.went += usd,
            _ => continue,
        }
        sum.lines += 1;
    }
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn m(day: u32, token: &str, delta: Decimal, usd: Decimal) -> Movement {
        Movement {
            time: DateTime::parse_from_rfc3339(&format!("2026-12-{:02}T12:00:00Z", day)).unwrap().with_timezone(&Utc),
            source: "main".into(),
            token: token.into(),
            neuron: "n".into(),
            delta,
            usd,
            eth: Decimal::ZERO,
            how: "chain".into(),
        }
    }

    #[test]
    fn a_window_nets_each_position_and_sorts_the_sides() {
        let all = vec![
            m(1, "OLD", d("5"), d("500")),
            m(10, "TAO", d("2"), d("600")),
            m(11, "TAO", d("-1"), d("-300")),
            m(12, "KAS", d("-100"), d("-10")),
            m(13, "BTC", d("1"), d("1")),
            m(14, "BTC", d("-1"), d("-1")),
        ];
        let since = all[1].time;
        let (came, went) = window(&all, since, |_| true);
        assert_eq!(came.usd, d("300"));
        assert_eq!(came.rows.len(), 1);
        assert_eq!(came.rows[0].token, "TAO");
        assert_eq!(went.usd, d("10"));
        assert_eq!(went.rows[0].token, "KAS");
    }

    #[test]
    fn a_movement_survives_the_file() {
        let dir = std::env::temp_dir().join(format!("sigma-mov-{}", std::process::id()));
        let path = dir.join("movements.csv");
        let one = Movement { source: "a, b".into(), ..m(3, "ETH", d("-0.5"), d("-1500.25")) };
        append(&path, &one).unwrap();
        append(&path, &m(4, "ETH", d("1"), d("3000"))).unwrap();
        let back = load(&path);
        assert_eq!(back.len(), 2);
        assert_eq!(back[0], one);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn promised_flows_count_inside_the_window() {
        let dir = std::env::temp_dir().join(format!("sigma-flows-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("flows.csv");
        std::fs::write(&path, "direction,usd,what,when\nin,1000,rent,monthly\nout,200,server,2026-12-30\nout,900,later,2027-06-01\n").unwrap();
        let sum = committed(&path, NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()).unwrap();
        assert_eq!((sum.came, sum.went, sum.lines), (d("1000"), d("200"), 2));
        std::fs::remove_dir_all(&dir).ok();
    }
}
