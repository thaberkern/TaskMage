use crate::domain::{Document, Priority, Task};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};
use std::path::Path;

pub struct KanbanContext<'a> {
    pub document: &'a Document,
    pub statuses: &'a [String],
    pub completed_status: &'a str,
    pub selected_col: usize,
    pub selected_row: usize,
    pub tasks_file: Option<&'a Path>,
    pub status_message: Option<&'a str>,
}

pub fn render_kanban_board(ctx: KanbanContext<'_>, frame: &mut Frame) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header & Tabs
            Constraint::Min(6),    // Kanban Columns
            Constraint::Length(1), // Footer / Shortcuts
        ])
        .split(area);

    // 1. Header with Tab Bar
    render_header(ctx.tasks_file, frame, chunks[0]);

    // 2. Kanban Columns
    if ctx.statuses.is_empty() {
        let empty_p = Paragraph::new("Keine Status-Pipeline konfiguriert.")
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded),
            );
        frame.render_widget(empty_p, chunks[1]);
    } else {
        render_columns(
            ctx.document,
            ctx.statuses,
            ctx.completed_status,
            ctx.selected_col,
            ctx.selected_row,
            chunks[1],
            frame,
        );
    }

    // 3. Footer
    let default_shortcuts = "[1: Liste] [2: Kanban] | [←/→/h/l] Spalte  [↑/↓/k/j] Karte  [H/L] Verschieben  [a] Neu  [e] Edit  [d] Del  [c] Settings";
    let status_text = ctx.status_message.unwrap_or(default_shortcuts);

    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" ", Style::default()),
        Span::styled(status_text, Style::default().fg(Color::DarkGray)),
    ]))
    .alignment(Alignment::Left);
    frame.render_widget(footer, chunks[2]);
}

fn render_header(tasks_file: Option<&Path>, frame: &mut Frame, area: Rect) {
    let file_display = tasks_file
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Keine Datei".to_string());

    let header_line = Line::from(vec![
        Span::styled(
            format!(" 🔮 TaskMage v{} ", env!("CARGO_PKG_VERSION")),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" • ", Style::default().fg(Color::DarkGray)),
        // Tab 1: Liste (inactive)
        Span::styled("[ 1: Liste ]", Style::default().fg(Color::Gray)),
        Span::raw(" "),
        // Tab 2: Kanban (active)
        Span::styled(
            "[ 2: Kanban ]",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" • ", Style::default().fg(Color::DarkGray)),
        Span::styled(&file_display, Style::default().fg(Color::Yellow)),
    ]);

    let header = Paragraph::new(header_line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Cyan)),
    );
    frame.render_widget(header, area);
}

fn render_columns(
    document: &Document,
    statuses: &[String],
    completed_status: &str,
    selected_col: usize,
    selected_row: usize,
    area: Rect,
    frame: &mut Frame,
) {
    let col_count = statuses.len();
    let constraints: Vec<Constraint> = (0..col_count)
        .map(|_| Constraint::Ratio(1, col_count as u32))
        .collect();

    let col_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area);

    let all_tasks = document.tasks();

    for (col_idx, status_name) in statuses.iter().enumerate() {
        let is_col_focused = col_idx == selected_col;

        // Filter tasks that belong to this column
        let col_tasks: Vec<&Task> = all_tasks
            .iter()
            .filter(|t| {
                if t.status.as_str().eq_ignore_ascii_case(status_name) {
                    true
                } else if status_name.eq_ignore_ascii_case("erledigt") {
                    t.status.is_done()
                } else if status_name.eq_ignore_ascii_case("offen") {
                    !t.status.is_done()
                        && !statuses
                            .iter()
                            .any(|s| s.eq_ignore_ascii_case(t.status.as_str()))
                } else {
                    false
                }
            })
            .copied()
            .collect();

        let border_color = if is_col_focused {
            Color::Yellow
        } else {
            Color::DarkGray
        };

        let is_completed_col = status_name.eq_ignore_ascii_case(completed_status);
        let title_style = if is_completed_col {
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD)
        } else if is_col_focused {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        let col_title = format!(" {} ({}) ", status_name, col_tasks.len());
        let col_block = Block::default()
            .title(Span::styled(col_title, title_style))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color));

        // Render Cards inside column
        let items: Vec<ListItem> = col_tasks
            .iter()
            .enumerate()
            .map(|(row_idx, task)| {
                let is_card_focused = is_col_focused && row_idx == selected_row;

                let card_title_style = if is_card_focused {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else if task.status.is_done() {
                    Style::default().fg(Color::DarkGray)
                } else {
                    Style::default().fg(Color::White)
                };

                let check = if task.status.is_done() {
                    "[✓]"
                } else {
                    "[ ]"
                };
                let check_style = if task.status.is_done() {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default().fg(Color::White)
                };

                // Line 1: Checkbox & Title
                let line1 = Line::from(vec![
                    Span::styled(format!("{check} "), check_style),
                    Span::styled(&task.title, card_title_style),
                ]);

                // Line 2: Tags & Priority
                let mut meta_spans = Vec::new();
                for tag in &task.tags {
                    meta_spans.push(Span::styled(
                        format!("#{tag} "),
                        Style::default().fg(Color::Magenta),
                    ));
                }

                if let Some(pri_tag) = task.priority.as_tag() {
                    let pri_color = match task.priority {
                        Priority::High => Color::Red,
                        Priority::Medium => Color::Yellow,
                        Priority::Low => Color::Blue,
                        Priority::None => Color::DarkGray,
                    };
                    meta_spans.push(Span::styled(
                        pri_tag,
                        Style::default().fg(pri_color).add_modifier(Modifier::BOLD),
                    ));
                }

                let line2 = Line::from(meta_spans);

                ListItem::new(vec![line1, line2, Line::from("")])
            })
            .collect();

        let list = List::new(items).block(col_block);
        frame.render_widget(list, col_chunks[col_idx]);
    }
}
