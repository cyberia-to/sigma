use chrono::{DateTime, Utc};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::layout::Alignment;
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, Row, Table, Cell};
use rust_decimal::Decimal;

use crate::app::App;
use crate::data::portfolio::filter_positions;
use crate::data::position::Liquidity;

pub fn render(frame: &mut Frame, app: &mut App, area: Rect, focused: bool) {
    let filter = app.filter_text.clone();
    let total = app.positions.len();

    // Clone filtered positions to avoid borrow conflict
    let filtered: Vec<_> = filter_positions(&app.positions, &filter, app.liq_filter)
        .into_iter()
        .cloned()
        .collect();
    let count = filtered.len();
    app.clamp_selection(count);

    // Snapshot price cache to avoid borrow issues
    let price_snapshot: std::collections::HashMap<String, (Decimal, Decimal, chrono::DateTime<chrono::Utc>)> =
        app.price_cache.prices.iter().map(|(k, v)| {
            (k.clone(), (v.eth, v.usd, v.updated_at))
        }).collect();
    let eth_usd = app.eth_usd_price;
    let now = chrono::Utc::now();

    let header = Row::new(vec![
        Cell::from("Source"),
        Cell::from("Token"),
        Cell::from("Liquidity"),
        Cell::from("Strategy"),
        Cell::from("Amount"),
        Cell::from("ETH price"),
        Cell::from("USD price"),
        Cell::from("ETH Val"),
        Cell::from("USD Val"),
        Cell::from("Age"),
        Cell::from("Neuron"),
    ])
    .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
    .bottom_margin(0);

    let rows: Vec<Row> = filtered
        .iter()
        .map(|p| {
            let (price_eth_str, price_usd_str, age_str) =
                if let Some(&(pe, pu, updated)) = price_snapshot.get(&p.token) {
                    (format_price_eth(pe), format_price_usd(pu), format_age(now, updated))
                } else {
                    // Use position's own price_eth if no cache entry
                    if p.price_eth != Decimal::ZERO {
                        let usd = p.price_eth * eth_usd;
                        (format_price_eth(p.price_eth), format_price_usd(usd), "-".to_string())
                    } else {
                        ("-".to_string(), "-".to_string(), "-".to_string())
                    }
                };

            Row::new(vec![
                Cell::from(p.source.as_str()),
                Cell::from(p.token.as_str()),
                Cell::from(p.liquidity.as_str()),
                center_cell(truncate(&p.strategy, 14)),
                right_cell(format_amount(p.amount)),
                right_cell(price_eth_str),
                right_cell(price_usd_str),
                right_cell(format_eth(p.valuation_eth)),
                right_cell(format_usd(p.valuation_usd)),
                right_cell(age_str),
                Cell::from(truncate_addr(&p.neuron)),
            ])
            .style(Style::default().fg(liq_color(p.liquidity)))
        })
        .collect();

    let filter_info = if filter.is_empty() {
        format!(" 1:Positions ({}) ", count)
    } else {
        format!(" 1:Positions ({}/{}) [/{}] ", count, total, filter)
    };

    let table = Table::new(
        rows,
        [
            Constraint::Length(12),  // Source
            Constraint::Length(8),   // Token
            Constraint::Length(9),   // Liquidity
            Constraint::Length(14),  // Strategy
            Constraint::Length(18),  // Amount
            Constraint::Length(12),  // ETH price
            Constraint::Length(12),  // USD price
            Constraint::Length(10),  // ETH Val
            Constraint::Length(14),  // USD Val
            Constraint::Length(6),   // Age
            Constraint::Min(14),    // Neuron
        ],
    )
    .header(header)
    .row_highlight_style(if focused {
        Style::default().fg(Color::Black).bg(Color::Green)
    } else {
        Style::default()
    })
    .block(Block::default().borders(Borders::TOP).title(filter_info)
        .border_style(Style::default().fg(if focused { Color::Cyan } else { Color::DarkGray })));

    frame.render_stateful_widget(table, area, &mut app.table_state);
}

fn liq_color(liq: Liquidity) -> Color {
    match liq {
        Liquidity::Now => Color::Green,
        Liquidity::Month => Color::Cyan,
        Liquidity::Quarter => Color::Blue,
        Liquidity::Year => Color::Rgb(100, 100, 180),
        Liquidity::Decade => Color::Red,
        Liquidity::Never => Color::DarkGray,
    }
}

fn truncate_addr(s: &str) -> String {
    let s = s.trim();
    if s.is_empty() || s == "todo" {
        return String::new();
    }
    if s.len() > 16 {
        format!("{}..{}", &s[..8], &s[s.len()-6..])
    } else {
        s.to_string()
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() > max {
        format!("{}..", &s[..max - 2])
    } else {
        s.to_string()
    }
}

pub(crate) fn format_amount(d: Decimal) -> String {
    if d == Decimal::ZERO {
        return "0.0000".to_string();
    }
    let rounded = d.round_dp(4);
    let s = rounded.to_string();
    let (int_part, frac_part) = if let Some(dot) = s.find('.') {
        (&s[..dot], &s[dot + 1..])
    } else {
        (s.as_str(), "")
    };
    let padded_frac = format!("{:0<4}", frac_part);
    let formatted_int = if int_part.len() > 3 || (int_part.starts_with('-') && int_part.len() > 4) {
        format_with_commas(int_part)
    } else {
        int_part.to_string()
    };
    format!("{}.{}", formatted_int, padded_frac)
}

fn right_cell(s: String) -> Cell<'static> {
    Cell::from(Text::from(s).alignment(Alignment::Right))
}

fn center_cell(s: String) -> Cell<'static> {
    Cell::from(Text::from(s).alignment(Alignment::Center))
}

pub(crate) fn format_eth(d: Decimal) -> String {
    if d == Decimal::ZERO {
        return "0.00".to_string();
    }
    let v: f64 = d.to_string().parse().unwrap_or(0.0);
    let abs = v.abs();
    let s = format!("{:.2}", abs);
    let parts: Vec<&str> = s.split('.').collect();
    let formatted = format!("{}.{}", format_with_commas(parts[0]), parts[1]);
    if v < 0.0 { format!("-{}", formatted) } else { formatted }
}

pub(crate) fn format_usd(d: Decimal) -> String {
    if d == Decimal::ZERO {
        return "$0.00".to_string();
    }
    let v: f64 = d.to_string().parse().unwrap_or(0.0);
    format!("${}", format_usd_number(v))
}

fn format_usd_number(v: f64) -> String {
    let abs = v.abs();
    let formatted = if abs >= 1.0 {
        let s = format!("{:.2}", abs);
        let parts: Vec<&str> = s.split('.').collect();
        format!("{}.{}", format_with_commas(parts[0]), parts[1])
    } else {
        format!("{:.4}", abs)
    };
    if v < 0.0 {
        format!("-{}", formatted)
    } else {
        formatted
    }
}

pub(crate) fn format_price_eth(d: Decimal) -> String {
    if d == Decimal::ZERO {
        return "-".to_string();
    }
    let v: f64 = d.to_string().parse().unwrap_or(0.0);
    format!("{:.8}", v)
}

pub(crate) fn format_price_usd(d: Decimal) -> String {
    if d == Decimal::ZERO {
        return "-".to_string();
    }
    let v: f64 = d.to_string().parse().unwrap_or(0.0);
    format!("${:.4}", v)
}

pub(crate) fn format_age(now: DateTime<Utc>, updated: DateTime<Utc>) -> String {
    let secs = (now - updated).num_seconds();
    if secs < 0 {
        return "now".to_string();
    }
    if secs < 60 {
        format!("{}s", secs)
    } else if secs < 3600 {
        format!("{}m", secs / 60)
    } else if secs < 86400 {
        format!("{}h", secs / 3600)
    } else {
        format!("{}d", secs / 86400)
    }
}

fn format_with_commas(s: &str) -> String {
    let negative = s.starts_with('-');
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    let mut result = String::new();
    for (i, c) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    let formatted: String = result.chars().rev().collect();
    if negative {
        format!("-{}", formatted)
    } else {
        formatted
    }
}
