use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Direction, Rect, Alignment};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

use crate::app::{App, ModalState};

pub fn render(frame: &mut Frame, app: &App) {
    let modal = match &app.modal {
        Some(m) => m,
        None => return,
    };

    let (title, form) = match modal {
        ModalState::UpdateBalance(f) => ("Update Balance", f),
        ModalState::EditPosition(f) => ("Edit Position", f),
        ModalState::AddPosition(f) => ("Add Position", f),
        ModalState::Help | ModalState::ConfirmDelete { .. } => return,
    };

    let area = centered_rect(40, (form.fields.len() as u16 + 4).min(15), frame.area());

    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(format!(" {} ", title))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let constraints: Vec<Constraint> = form
        .fields
        .iter()
        .map(|_| Constraint::Length(1))
        .chain(std::iter::once(Constraint::Length(1))) // hint line
        .chain(std::iter::once(Constraint::Min(0)))
        .collect();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    for (i, field) in form.fields.iter().enumerate() {
        let is_focused = i == form.focused;
        let label_style = if is_focused {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        let cursor = if is_focused { "_" } else { "" };

        let line = Line::from(vec![
            Span::styled(format!("{}: ", field.label), label_style),
            Span::styled(
                format!("{}{}", field.value, cursor),
                Style::default().fg(Color::White),
            ),
        ]);

        frame.render_widget(Paragraph::new(line), chunks[i]);
    }

    let hint = Line::from(vec![
        Span::styled("[Enter]", Style::default().fg(Color::Green)),
        Span::raw(" Confirm  "),
        Span::styled("[Esc]", Style::default().fg(Color::Red)),
        Span::raw(" Cancel  "),
        Span::styled("[Tab]", Style::default().fg(Color::Yellow)),
        Span::raw(" Next field"),
    ]);
    frame.render_widget(Paragraph::new(hint), chunks[form.fields.len()]);
}

pub fn render_help(frame: &mut Frame) {
    let area = centered_rect(50, 21, frame.area());
    frame.render_widget(Clear, area);

    let help_text = vec![
        Line::from(""),
        Line::from(vec![Span::styled("Navigation", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))]),
        Line::from("  j/k, Up/Down  Move cursor"),
        Line::from("  J/K           Move position up/down"),
        Line::from("  g/G           Top/Bottom"),
        Line::from("  1-4, Tab      Switch view"),
        Line::from("  /             Filter (Esc to clear)"),
        Line::from("  i             Toggle illiquid filter"),
        Line::from(""),
        Line::from(vec![Span::styled("Operations", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))]),
        Line::from("  a             Add position"),
        Line::from("  u             Update balance"),
        Line::from("  d             Delete position"),
        Line::from("  e             Edit position"),
        Line::from("  l             Cycle liquidity"),
        Line::from(""),
        Line::from(vec![Span::styled("Other", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))]),
        Line::from("  s             Toggle source view"),
        Line::from("  p             Refresh prices"),
        Line::from("  b             Refresh balances (lighter/NOCK/ETH/KAS/TAO/L1/GNK/QTC/ICP/NOID/ERGO/BTC)"),
        Line::from("  ?             Toggle help"),
        Line::from("  q, Ctrl+C     Quit"),
    ];

    let block = Block::default()
        .title(" Help ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let paragraph = Paragraph::new(help_text)
        .block(block)
        .alignment(Alignment::Left);

    frame.render_widget(paragraph, area);
}

pub fn render_confirm_delete(frame: &mut Frame, token: &str) {
    let area = centered_rect(40, 5, frame.area());
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(" Delete Position ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1), Constraint::Min(0)])
        .split(inner);

    let msg = Line::from(Span::styled(token, Style::default().fg(Color::White)));
    frame.render_widget(Paragraph::new(msg), chunks[0]);

    let hint = Line::from(vec![
        Span::styled("[y]", Style::default().fg(Color::Red)),
        Span::raw(" Delete  "),
        Span::styled("[any]", Style::default().fg(Color::Green)),
        Span::raw(" Cancel"),
    ]);
    frame.render_widget(Paragraph::new(hint), chunks[1]);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}
