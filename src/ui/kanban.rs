use crate::domain::{Document, Priority, Task};
use crate::i18n::Messages;
use crate::ui::theme::{Theme, ThemeMode};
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
    pub hide_completed: bool,
    pub web_server_port: Option<u16>,
    pub selected_col: usize,
    pub selected_row: usize,
    pub tasks_file: Option<&'a Path>,
    pub status_message: Option<&'a str>,
    pub messages: &'a Messages,
    pub theme: &'a Theme,
}

pub fn render_kanban_board(ctx: KanbanContext<'_>, frame: &mut Frame) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header & Tabs
            Constraint::Min(6),    // Kanban Columns
            Constraint::Length(3), // Dedicated Footer / Shortcuts
        ])
        .split(area);

    // 1. Header with Tab Bar
    render_header(
        ctx.tasks_file,
        ctx.hide_completed,
        ctx.web_server_port,
        ctx.messages,
        ctx.theme,
        frame,
        chunks[0],
    );

    // 2. Kanban Columns
    if ctx.statuses.is_empty() {
        let empty_p = Paragraph::new(ctx.messages.kanban_empty())
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(ctx.theme.border)),
            );
        frame.render_widget(empty_p, chunks[1]);
    } else {
        render_columns(&ctx, chunks[1], frame);
    }

    // 3. Dedicated Footer
    let footer_block = Block::default()
        .title(" ⌨️ Shortcuts ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(ctx.theme.border));

    let footer_line = if let Some(msg) = ctx.status_message {
        Line::from(vec![
            Span::styled(" ℹ️  ", Style::default().fg(ctx.theme.primary)),
            Span::styled(
                msg,
                Style::default()
                    .fg(ctx.theme.text)
                    .add_modifier(Modifier::BOLD),
            ),
        ])
    } else {
        Line::from(vec![Span::styled(
            ctx.messages.footer_shortcuts_kanban(),
            Style::default().fg(ctx.theme.text),
        )])
    };

    let footer = Paragraph::new(footer_line)
        .alignment(Alignment::Center)
        .block(footer_block);
    frame.render_widget(footer, chunks[2]);
}

fn render_header(
    tasks_file: Option<&Path>,
    hide_completed: bool,
    web_server_port: Option<u16>,
    messages: &Messages,
    theme: &Theme,
    frame: &mut Frame,
    area: Rect,
) {
    let file_display = tasks_file
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| messages.header_no_file().to_string());

    let (active_tab_fg, active_tab_bg) = match theme.mode {
        ThemeMode::Dark => (Color::Black, theme.accent),
        ThemeMode::Light => (Color::White, theme.primary),
    };

    let mut header_spans = vec![
        Span::styled(
            format!(" 🔮 TaskMage v{} ", env!("CARGO_PKG_VERSION")),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" • ", Style::default().fg(theme.text_muted)),
        // Tab 1: List (inactive)
        Span::styled(messages.tab_list(), Style::default().fg(theme.text_muted)),
        Span::raw(" "),
        // Tab 2: Kanban (active)
        Span::styled(
            messages.tab_kanban(),
            Style::default()
                .fg(active_tab_fg)
                .bg(active_tab_bg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" • ", Style::default().fg(theme.text_muted)),
        Span::styled(&file_display, Style::default().fg(theme.accent)),
    ];

    if hide_completed {
        header_spans.push(Span::styled(" • ", Style::default().fg(theme.text_muted)));
        header_spans.push(Span::styled(
            " 👁️ Erledigte ausgeblendet [x] ",
            Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::BOLD),
        ));
    }

    if let Some(port) = web_server_port {
        header_spans.push(Span::styled(" • ", Style::default().fg(theme.text_muted)));
        header_spans.push(Span::styled(
            format!(" 🌐 http://127.0.0.1:{port} "),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let header_line = Line::from(header_spans);

    let header = Paragraph::new(header_line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.primary)),
    );
    frame.render_widget(header, area);
}

fn render_columns(ctx: &KanbanContext<'_>, area: Rect, frame: &mut Frame) {
    let col_count = ctx.statuses.len();
    let constraints: Vec<Constraint> = (0..col_count)
        .map(|_| Constraint::Ratio(1, col_count as u32))
        .collect();

    let col_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area);

    let all_tasks = ctx.document.tasks();

    for (col_idx, status_name) in ctx.statuses.iter().enumerate() {
        let is_col_focused = col_idx == ctx.selected_col;

        // Filter tasks that belong to this column
        let mut col_tasks: Vec<&Task> = all_tasks
            .iter()
            .filter(|t| t.status.as_str().eq_ignore_ascii_case(status_name))
            .copied()
            .collect();

        if ctx.hide_completed {
            col_tasks.retain(|t| !t.completed);
        }

        col_tasks.sort_by_key(|t| t.sort_key());

        let border_color = if is_col_focused {
            ctx.theme.border_focused
        } else {
            ctx.theme.border
        };

        let is_completed_col = status_name.eq_ignore_ascii_case(ctx.completed_status);
        let title_style = if is_completed_col {
            Style::default()
                .fg(ctx.theme.success)
                .add_modifier(Modifier::BOLD)
        } else if is_col_focused {
            Style::default()
                .fg(ctx.theme.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(ctx.theme.text)
        };

        let col_title = format!(" {} ({}) ", status_name, col_tasks.len());
        let col_block = Block::default()
            .title(Span::styled(col_title, title_style))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color));

        let effective_row = if col_tasks.is_empty() {
            0
        } else {
            ctx.selected_row.min(col_tasks.len() - 1)
        };

        // Render Cards inside column
        let items: Vec<ListItem> = col_tasks
            .iter()
            .enumerate()
            .map(|(row_idx, task)| {
                let is_card_focused = is_col_focused && row_idx == effective_row;

                let card_title_style = if is_card_focused {
                    match ctx.theme.mode {
                        ThemeMode::Dark => Style::default()
                            .fg(Color::Black)
                            .bg(ctx.theme.accent)
                            .add_modifier(Modifier::BOLD),
                        ThemeMode::Light => Style::default()
                            .fg(Color::Black)
                            .bg(Color::Rgb(254, 225, 125))
                            .add_modifier(Modifier::BOLD),
                    }
                } else if task.completed {
                    Style::default().fg(ctx.theme.text_muted)
                } else {
                    Style::default().fg(ctx.theme.text)
                };

                let check = if task.completed { "[✓]" } else { "[ ]" };
                let check_style = if task.completed {
                    Style::default().fg(ctx.theme.success)
                } else {
                    Style::default().fg(ctx.theme.text)
                };

                // Line 1: Checkbox & Title
                let line1 = Line::from(vec![
                    Span::styled(format!("{check} "), check_style),
                    Span::styled(&task.title, card_title_style),
                ]);

                // Line 2: Due date, Tags & Priority
                let mut meta_spans = Vec::new();
                if let Some(due) = &task.due_date {
                    meta_spans.push(Span::styled(
                        format!("📅 {due} "),
                        Style::default().fg(ctx.theme.warning),
                    ));
                }

                for tag in &task.tags {
                    meta_spans.push(Span::styled(
                        format!("#{tag} "),
                        Style::default().fg(ctx.theme.tag),
                    ));
                }

                if let Some(pri_tag) = task.priority.as_tag() {
                    let pri_color = match task.priority {
                        Priority::High => ctx.theme.priority_high,
                        Priority::Medium => ctx.theme.priority_medium,
                        Priority::Low => ctx.theme.priority_low,
                        Priority::None => ctx.theme.priority_none,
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
