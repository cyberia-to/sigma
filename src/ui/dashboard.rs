use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::layout::Alignment;

use crate::app::{App, LiqFilter};
use crate::data::portfolio;

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let filtered = portfolio::filter_positions(&app.positions, &app.filter_text, app.liq_filter);
    let total_eth: rust_decimal::Decimal = filtered.iter().map(|p| p.valuation_eth).sum();
    let total_usd: rust_decimal::Decimal = filtered.iter().map(|p| p.valuation_usd).sum();

    let usd_str = format_usd(total_usd);
    let eth_str = format!("{:.2} ETH", total_eth);

    let update_str = match app.last_price_update {
        Some(t) => format!("Updated: {}", t.format("%H:%M:%S")),
        None => "No price data".to_string(),
    };

    let filter_label = match app.liq_filter {
        LiqFilter::All => None,
        other => Some(other.label()),
    };

    let mut header_spans = vec![
        Span::styled("SIGMA", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
    ];
    if let Some(label) = filter_label {
        header_spans.push(Span::raw("  "));
        header_spans.push(Span::styled(format!("[{}]", label), Style::default().fg(Color::Yellow)));
    }
    header_spans.push(Span::raw("  "));
    header_spans.push(Span::styled(&update_str, Style::default().fg(Color::DarkGray)));

    let lines = vec![
        Line::from(header_spans),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                &usd_str,
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled(
                format!("({})", eth_str),
                Style::default().fg(Color::Cyan),
            ),
        ]),
    ];

    let block = Block::default();
    let paragraph = Paragraph::new(lines)
        .block(block)
        .alignment(Alignment::Center);

    frame.render_widget(paragraph, area);
}

pub(crate) fn format_usd(d: rust_decimal::Decimal) -> String {
    let s = d.round_dp(0).to_string();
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
        format!("-${}", formatted)
    } else {
        format!("${}", formatted)
    }
}
