use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    if app.filter_active {
        let line = Line::from(vec![
            Span::styled(" /", Style::default().fg(Color::Cyan)),
            Span::styled(&app.filter_text, Style::default().fg(Color::White)),
            Span::styled("_", Style::default().fg(Color::White)),
            Span::styled("  [Enter] Apply  [Esc] Cancel", Style::default().fg(Color::DarkGray)),
        ]);
        frame.render_widget(Paragraph::new(line), area);
    } else {
        let sep = Span::styled(" | ", Style::default().fg(Color::DarkGray));
        let spans = vec![
            Span::styled(" [q]", Style::default().fg(Color::DarkGray)),
            Span::raw("Quit"),
            sep.clone(),
            Span::styled("[/]", Style::default().fg(Color::DarkGray)),
            Span::raw("Filter"),
            sep.clone(),
            Span::styled("[a]", Style::default().fg(Color::DarkGray)),
            Span::raw("Add"),
            sep.clone(),
            Span::styled("[u]", Style::default().fg(Color::DarkGray)),
            Span::raw("Update"),
            sep.clone(),
            Span::styled("[d]", Style::default().fg(Color::DarkGray)),
            Span::raw("Del"),
            sep.clone(),
            Span::styled("[e]", Style::default().fg(Color::DarkGray)),
            Span::raw("Edit"),
            sep.clone(),
            Span::styled("[l]", Style::default().fg(Color::DarkGray)),
            Span::raw("Liquidity"),
            sep.clone(),
            Span::styled("[i]", Style::default().fg(Color::DarkGray)),
            Span::raw(app.liq_filter.label().to_string()),
            sep.clone(),
            Span::styled("[s]", Style::default().fg(Color::DarkGray)),
            Span::raw("Source"),
            sep.clone(),
            Span::styled("[p]", Style::default().fg(Color::DarkGray)),
            Span::raw("Refresh"),
            sep.clone(),
            Span::styled("[b]", Style::default().fg(Color::DarkGray)),
            Span::raw("Balances"),
            sep.clone(),
            Span::styled("[?]", Style::default().fg(Color::DarkGray)),
            Span::raw("Help"),
        ];

        frame.render_widget(Paragraph::new(Line::from(spans)), area);
    }
}
