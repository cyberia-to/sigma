//! What the positions were worth, hour by hour: one line per repricing in
//! `~/.sigma/history/<file>.csv` — `time,usd,eth,btc`. The page draws it. The
//! lines written before bitcoins were counted have no fourth number.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::data::position::{load_positions, Position};

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub time: DateTime<Utc>,
    pub usd: Decimal,
    pub eth: Decimal,
    pub btc: Option<Decimal>,
}

fn stem(data_path: &Path) -> &str {
    data_path.file_stem().and_then(|s| s.to_str()).unwrap_or("positions")
}

/// `~/.sigma/history/<stem>.csv` for a positions file.
pub fn path_for(data_path: &Path) -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    Some(home.join(".sigma").join("history").join(format!("{}.csv", stem(data_path))))
}

fn parse_line(line: &str) -> Option<Point> {
    let mut parts = line.trim().split(',');
    let time = DateTime::parse_from_rfc3339(parts.next()?).ok()?.with_timezone(&Utc);
    let usd = Decimal::from_str(parts.next()?).ok()?;
    let eth = Decimal::from_str(parts.next()?).ok()?;
    let btc = parts.next().and_then(|s| Decimal::from_str(s).ok());
    Some(Point { time, usd, eth, btc })
}

/// Every point of the file, oldest first; a line that does not parse (the
/// heading, a torn write) is skipped.
pub fn load(path: &Path) -> Vec<Point> {
    let mut points: Vec<Point> = std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(parse_line)
        .collect();
    points.sort_by_key(|p| p.time);
    points
}

fn line(p: &Point) -> String {
    let btc = p.btc.map(|b| b.round_dp(6).to_string()).unwrap_or_default();
    format!("{},{},{},{}\n", p.time.format("%Y-%m-%dT%H:%M:%SZ"), p.usd.round_dp(2), p.eth.round_dp(4), btc)
}

/// Add one point to the end of the file, making the file when it is not there.
pub fn append(path: &Path, point: &Point) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let new = !path.exists();
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    if new {
        file.write_all(b"time,usd,eth,btc\n")?;
    }
    file.write_all(line(point).as_bytes())
}

/// The date in the name of a daily copy, `<stem>-2026-12-19.csv`.
fn backup_date(name: &str, stem: &str) -> Option<NaiveDate> {
    let date = name.strip_prefix(stem)?.strip_prefix('-')?.strip_suffix(".csv")?;
    NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()
}

/// A history that does not exist yet starts from the daily copies of the
/// file: each is the file as it stood when its day began, with the
/// valuations of its last repricing. Returns how many points were written.
pub fn seed_from_backups(path: &Path, data_path: &Path, backups: &Path) -> usize {
    if path.exists() {
        return 0;
    }
    let stem = stem(data_path);
    let mut days: Vec<(NaiveDate, PathBuf)> = std::fs::read_dir(backups)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((backup_date(e.file_name().to_str()?, stem)?, e.path())))
        .collect();
    days.sort();
    let mut written = 0;
    for (day, file) in days {
        let Ok(positions) = load_positions(&file) else { continue };
        let Some(midnight) = day.and_hms_opt(0, 0, 0) else { continue };
        let eth: Decimal = positions.iter().map(|p| p.valuation_eth).sum();
        // The copy keeps prices in ETH: its BTC row says what a bitcoin cost.
        let btc_eth = positions.iter().find(|p| p.token == "BTC").map(|p| p.price_eth);
        let point = Point {
            time: midnight.and_utc(),
            usd: positions.iter().map(|p| p.valuation_usd).sum(),
            eth,
            btc: btc_eth.filter(|b| *b != Decimal::ZERO).map(|b| eth / b),
        };
        if point.usd > Decimal::ZERO && append(path, &point).is_ok() {
            written += 1;
        }
    }
    written
}

// ------------------------------------------------------------------ parts
//
// Beside the worth of the whole, each repricing keeps the worth of every
// position — `~/.sigma/history/<file>.parts.csv`, `time,source,token,neuron,usd,eth`
// — so that the history of a filter can be drawn: the worth, point by point,
// of the positions the filter shows now.

/// What names a position through time: its source, token and neuron.
pub type Key = (String, String, String);

pub fn key_of(p: &Position) -> Key {
    (p.source.clone(), p.token.clone(), p.neuron.clone())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub time: DateTime<Utc>,
    pub key: Key,
    pub usd: Decimal,
    pub eth: Decimal,
}

/// `~/.sigma/history/<stem>.parts.csv` for a positions file.
pub fn parts_path_for(data_path: &Path) -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    Some(home.join(".sigma").join("history").join(format!("{}.parts.csv", stem(data_path))))
}

/// Add the worth of every position that is worth something, at one time.
pub fn append_parts(path: &Path, time: DateTime<Utc>, positions: &[Position]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    let mut out = csv::WriterBuilder::new().has_headers(false).from_writer(file);
    let stamp = time.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    for p in positions.iter().filter(|p| p.valuation_usd > Decimal::ZERO) {
        out.write_record([
            stamp.as_str(),
            p.source.as_str(),
            p.token.as_str(),
            p.neuron.as_str(),
            p.valuation_usd.round_dp(2).to_string().as_str(),
            p.valuation_eth.round_dp(6).to_string().as_str(),
        ])?;
    }
    out.flush()
}

/// Every line of the file that parses, in the order written.
pub fn load_parts(path: &Path) -> Vec<Part> {
    let Ok(file) = std::fs::File::open(path) else { return Vec::new() };
    csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(file)
        .records()
        .flatten()
        .filter_map(|r| {
            Some(Part {
                time: DateTime::parse_from_rfc3339(r.get(0)?).ok()?.with_timezone(&Utc),
                key: (r.get(1)?.to_string(), r.get(2)?.to_string(), r.get(3)?.to_string()),
                usd: Decimal::from_str(r.get(4)?).ok()?,
                eth: Decimal::from_str(r.get(5)?).ok()?,
            })
        })
        .collect()
}

/// The parts of the days the history of the whole was started from: the same
/// daily copies, only those whose day is a point of that history. Returns how
/// many days were written.
pub fn seed_parts_from_backups(path: &Path, data_path: &Path, backups: &Path, whole: &[Point]) -> usize {
    if path.exists() {
        return 0;
    }
    let stem = stem(data_path);
    let mut days: Vec<(NaiveDate, PathBuf)> = std::fs::read_dir(backups)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((backup_date(e.file_name().to_str()?, stem)?, e.path())))
        .collect();
    days.sort();
    let mut written = 0;
    for (day, file) in days {
        let Some(midnight) = day.and_hms_opt(0, 0, 0).map(|t| t.and_utc()) else { continue };
        if !whole.iter().any(|p| p.time == midnight) {
            continue;
        }
        let Ok(positions) = load_positions(&file) else { continue };
        if append_parts(path, midnight, &positions).is_ok() {
            written += 1;
        }
    }
    written
}

/// The history of some positions: at each time the parts were kept, the worth
/// of those among `keys`. Bitcoins come by the rate of the whole at that
/// time. A time at which none of them was worth anything is left out.
pub fn of_parts(parts: &[Part], keys: &HashSet<Key>, whole: &[Point]) -> Vec<Point> {
    let mut sums: BTreeMap<DateTime<Utc>, (Decimal, Decimal)> = BTreeMap::new();
    for part in parts.iter().filter(|p| keys.contains(&p.key)) {
        let sum = sums.entry(part.time).or_default();
        sum.0 += part.usd;
        sum.1 += part.eth;
    }
    let rate: HashMap<DateTime<Utc>, Decimal> = whole
        .iter()
        .filter_map(|p| Some((p.time, p.btc.filter(|_| p.usd != Decimal::ZERO)? / p.usd)))
        .collect();
    sums.into_iter()
        .map(|(time, (usd, eth))| Point { time, usd, eth, btc: rate.get(&time).map(|r| usd * r) })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_history_of_some_positions_is_the_sum_of_their_parts() {
        let at = |s: &str| DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc);
        let key = |s: &str, t: &str| (s.to_string(), t.to_string(), String::new());
        let part = |time: &str, s: &str, t: &str, usd: i64| Part {
            time: at(time),
            key: key(s, t),
            usd: Decimal::from(usd),
            eth: Decimal::from(usd) / Decimal::from(1000),
        };
        let parts = vec![
            part("2026-12-21T00:00:00Z", "a", "BTC", 100),
            part("2026-12-21T00:00:00Z", "a", "ETH", 50),
            part("2026-12-21T00:00:00Z", "b", "BTC", 30),
            part("2026-12-22T00:00:00Z", "a", "BTC", 120),
            part("2026-12-22T00:00:00Z", "a", "ETH", 40),
        ];
        let whole = vec![Point { time: at("2026-12-21T00:00:00Z"), usd: Decimal::from(180), eth: Decimal::ONE, btc: Some(Decimal::from(18)) }];
        let keys: HashSet<Key> = [key("a", "BTC"), key("b", "BTC")].into_iter().collect();
        let got = of_parts(&parts, &keys, &whole);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].usd, got[0].btc), (Decimal::from(130), Some(Decimal::from(13))));
        assert_eq!((got[1].usd, got[1].btc), (Decimal::from(120), None));
        assert_eq!(of_parts(&parts, &HashSet::new(), &whole), Vec::new());
    }

    #[test]
    fn a_point_is_a_line_and_back() {
        let p = Point {
            time: DateTime::parse_from_rfc3339("2026-12-22T15:21:19Z").unwrap().with_timezone(&Utc),
            usd: Decimal::from_str("82381.4567").unwrap(),
            eth: Decimal::from_str("56.114321").unwrap(),
            btc: Decimal::from_str("0.93123456789").ok(),
        };
        assert_eq!(line(&p), "2026-12-22T15:21:19Z,82381.46,56.1143,0.931235\n");
        let back = parse_line(&line(&p)).unwrap();
        assert_eq!((back.time, back.usd.to_string(), back.eth.to_string()), (p.time, "82381.46".into(), "56.1143".into()));
        assert_eq!(back.btc, Decimal::from_str("0.931235").ok());
        // A line of the time before bitcoins were counted.
        assert_eq!(parse_line("2026-12-22T15:21:19Z,82381.46,56.1143").unwrap().btc, None);
        assert_eq!(parse_line("2026-12-22T15:21:19Z,82381.46,56.1143,").unwrap().btc, None);
        assert_eq!(parse_line("time,usd,eth,btc"), None);
        assert_eq!(parse_line("2026-12-22T15:21:19Z,82381.46"), None);
    }

    #[test]
    fn the_file_grows_by_a_line_and_reads_in_order() {
        let dir = std::env::temp_dir().join(format!("sigma-history-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("history").join("book.csv");
        let at = |s: &str| DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc);
        let later = Point { time: at("2026-12-22T15:00:00Z"), usd: Decimal::from(2), eth: Decimal::ONE, btc: None };
        let earlier = Point { time: at("2026-12-21T15:00:00Z"), usd: Decimal::from(1), eth: Decimal::ONE, btc: Decimal::from_str("0.5").ok() };
        append(&file, &later).unwrap();
        append(&file, &earlier).unwrap();
        assert!(std::fs::read_to_string(&file).unwrap().starts_with("time,usd,eth,btc\n"));
        assert_eq!(load(&file), vec![earlier, later]);
        assert_eq!(load(&dir.join("none.csv")), Vec::new());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_daily_copy_is_known_by_its_date() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 19);
        assert_eq!(backup_date("positions-2026-12-19.csv", "positions"), day);
        assert_eq!(backup_date("neurons-2026-12-19.csv", "positions"), None);
        assert_eq!(backup_date("positions-before-the-page.csv", "positions"), None);
    }
}
