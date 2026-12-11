use crate::config::ListLayout;
use crate::domain::{Document, Priority, Task};
use crate::i18n::Messages;
use crate::ui::theme::{Theme, ThemeMode};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph, Wrap},
};
use std::path::Path;

pub struct MainViewContext<'a> {
    pub document: &'a Document,
    pub selected_index: usize,
    pub layout_mode: ListLayout,
    pub hide_completed: bool,
    pub web_server_port: Option<u16>,
    pub tasks_file: Option<&'a Path>,
    pub status_message: Option<&'a str>,
    pub messages: &'a Messages,
    pub theme: &'a Theme,
}

pub fn render_main_view(ctx: MainViewContext<'_>, frame: &mut Frame) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(5),    // Two-pane main body
            Constraint::Length(3), // Dedicated Footer / Shortcuts
        ])
        .split(area);

    // 1. Header
    let file_display = ctx
        .tasks_file
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| ctx.messages.header_no_file().to_string());

    let (active_tab_fg, active_tab_bg) = match ctx.theme.mode {
        ThemeMode::Dark => (Color::Black, ctx.theme.accent),
        ThemeMode::Light => (Color::White, ctx.theme.primary),
    };

    let mut header_spans = vec![
        Span::styled(
            format!(" 🔮 TaskMage v{} ", env!("CARGO_PKG_VERSION")),
            Style::default()
                .fg(ctx.theme.primary)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" • ", Style::default().fg(ctx.theme.text_muted)),
        // Tab 1: List (active)
        Span::styled(
            ctx.messages.tab_list(),
            Style::default()
                .fg(active_tab_fg)
                .bg(active_tab_bg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        // Tab 2: Kanban (inactive)
        Span::styled(
            ctx.messages.tab_kanban(),
            Style::default().fg(ctx.theme.text_muted),
        ),
        Span::styled(" • ", Style::default().fg(ctx.theme.text_muted)),
        Span::styled(&file_display, Style::default().fg(ctx.theme.accent)),
    ];

    if ctx.hide_completed {
        header_spans.push(Span::styled(
            " • ",
            Style::default().fg(ctx.theme.text_muted),
        ));
        header_spans.push(Span::styled(
            " 👁️ Erledigte ausgeblendet [x] ",
            Style::default()
                .fg(ctx.theme.warning)
                .add_modifier(Modifier::BOLD),
        ));
    }

    if let Some(port) = ctx.web_server_port {
        header_spans.push(Span::styled(
            " • ",
            Style::default().fg(ctx.theme.text_muted),
        ));
        header_spans.push(Span::styled(
            format!(" 🌐 http://127.0.0.1:{port} "),
            Style::default()
                .fg(ctx.theme.accent)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let header_line = Line::from(header_spans);

    let header = Paragraph::new(header_line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(ctx.theme.primary)),
    );
    frame.render_widget(header, chunks[0]);

    // 2. Two-Pane Split: Horizontal (Side-by-side) or Vertical (Stacked)
    let split_direction = match ctx.layout_mode {
        ListLayout::Horizontal => Direction::Horizontal,
        ListLayout::Vertical => Direction::Vertical,
    };

    let body_chunks = Layout::default()
        .direction(split_direction)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(chunks[1]);

    let all_tasks = ctx.document.sorted_tasks();
    let tasks: Vec<&Task> = if ctx.hide_completed {
        all_tasks.into_iter().filter(|t| !t.completed).collect()
    } else {
        all_tasks
    };

    let selected_index = if tasks.is_empty() {
        0
    } else {
        ctx.selected_index.min(tasks.len() - 1)
    };
    let selected_task = tasks.get(selected_index).copied();

    // Render Pane 1 (Task List)
    render_list_pane(
        &tasks,
        selected_index,
        ctx.hide_completed,
        ctx.messages,
        ctx.theme,
        body_chunks[0],
        frame,
    );

    // Render Pane 2 (Task Details)
    render_detail_pane(
        selected_task,
        ctx.messages,
        ctx.theme,
        body_chunks[1],
        frame,
    );

    // 3. Dedicated Footer / Shortcuts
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
            ctx.messages.footer_shortcuts_list(),
            Style::default().fg(ctx.theme.text),
        )])
    };

    let footer = Paragraph::new(footer_line)
        .alignment(Alignment::Center)
        .block(footer_block);
    frame.render_widget(footer, chunks[2]);
}

fn render_list_pane(
    tasks: &[&Task],
    selected_index: usize,
    hide_completed: bool,
    messages: &Messages,
    theme: &Theme,
    area: Rect,
    frame: &mut Frame,
) {
    let items: Vec<ListItem> = tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let is_selected = i == selected_index;
            let check = if task.completed { "[✓]" } else { "[ ]" };
            let check_style = if task.completed {
                Style::default().fg(theme.success)
            } else {
                Style::default().fg(theme.text)
            };

            let title_style = if is_selected {
                match theme.mode {
                    ThemeMode::Dark => Style::default()
                        .fg(theme.accent)
                        .add_modifier(Modifier::BOLD),
                    ThemeMode::Light => Style::default()
                        .fg(Color::Black)
                        .bg(Color::Rgb(254, 225, 125))
                        .add_modifier(Modifier::BOLD),
                }
            } else if task.completed {
                Style::default().fg(theme.text_muted)
            } else {
                Style::default().fg(theme.text)
            };

            let mut spans = vec![
                Span::styled(format!(" {check} "), check_style),
                Span::styled(&task.title, title_style),
            ];

            if let Some(due) = &task.due_date {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    format!("📅 {due}"),
                    Style::default().fg(theme.warning),
                ));
            }

            if !task.status.as_str().is_empty() {
                spans.push(Span::raw(" "));
                let status_col = theme.status_color(task.status.as_str());
                spans.push(Span::styled(
                    format!("[{}]", task.status.as_str()),
                    Style::default().fg(status_col),
                ));
            }

            for tag in &task.tags {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    format!("#{tag}"),
                    Style::default().fg(theme.tag),
                ));
            }

            if let Some(tag) = task.priority.as_tag() {
                let color = match task.priority {
                    Priority::High => theme.priority_high,
                    Priority::Medium => theme.priority_medium,
                    Priority::Low => theme.priority_low,
                    Priority::None => theme.priority_none,
                };
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    tag,
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ));
            }

            let prefix = if is_selected { "▶" } else { " " };
            let item_line = Line::from(
                std::iter::once(Span::styled(
                    format!("{prefix} "),
                    Style::default().fg(theme.accent),
                ))
                .chain(spans)
                .collect::<Vec<_>>(),
            );

            ListItem::new(item_line)
        })
        .collect();

    let filter_badge = if hide_completed {
        " [👁️ Filter aktiv] "
    } else {
        ""
    };
    let list_block = Block::default()
        .title(format!(
            " {} ({}){} ",
            messages.pane_tasks(),
            tasks.len(),
            filter_badge
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let list = List::new(items).block(list_block);
    frame.render_widget(list, area);
}

fn render_detail_pane(
    task: Option<&Task>,
    messages: &Messages,
    theme: &Theme,
    area: Rect,
    frame: &mut Frame,
) {
    let block = Block::default()
        .title(messages.pane_details())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border));

    let Some(t) = task else {
        let placeholder = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                messages.details_empty_title(),
                Style::default().fg(theme.text_muted),
            )),
            Line::from(""),
            Line::from(Span::styled(
                messages.details_empty_hint(),
                Style::default().fg(theme.text),
            )),
        ])
        .alignment(Alignment::Center)
        .block(block);
        frame.render_widget(placeholder, area);
        return;
    };

    let completed_label = if t.completed {
        match messages.lang {
            crate::i18n::Language::De => "[✓] Erledigt",
            crate::i18n::Language::En => "[✓] Completed",
        }
    } else {
        match messages.lang {
            crate::i18n::Language::De => "[ ] Offen",
            crate::i18n::Language::En => "[ ] Open",
        }
    };
    let completed_color = if t.completed {
        theme.success
    } else {
        theme.text
    };
    let completed_span = Span::styled(
        completed_label,
        Style::default()
            .fg(completed_color)
            .add_modifier(Modifier::BOLD),
    );

    let status_color = theme.status_color(t.status.as_str());
    let status_span = Span::styled(
        t.status.as_str(),
        Style::default()
            .fg(status_color)
            .add_modifier(Modifier::BOLD),
    );

    let (pri_str, pri_color) = match t.priority {
        Priority::High => ("High (!high)", theme.priority_high),
        Priority::Medium => ("Medium (!medium)", theme.priority_medium),
        Priority::Low => ("Low (!low)", theme.priority_low),
        Priority::None => ("None", theme.priority_none),
    };

    let tags_str = if t.tags.is_empty() {
        "—".to_string()
    } else {
        t.tags
            .iter()
            .map(|tag| format!("#{tag}"))
            .collect::<Vec<_>>()
            .join(" ")
    };

    let section_str = t.section.as_deref().unwrap_or("—");
    let due_str = t.due_date.as_deref().unwrap_or("—");
    let id_str = if t.id.is_empty() { "—" } else { &t.id };

    let completed_label_prefix = match messages.lang {
        crate::i18n::Language::De => "Erledigt:   ",
        crate::i18n::Language::En => "Completed:  ",
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled(messages.label_title(), Style::default().fg(theme.primary)),
            Span::styled(
                &t.title,
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled(completed_label_prefix, Style::default().fg(theme.primary)),
            completed_span,
        ]),
        Line::from(vec![
            Span::styled(messages.label_status(), Style::default().fg(theme.primary)),
            status_span,
        ]),
        Line::from(vec![
            Span::styled(
                messages.label_priority(),
                Style::default().fg(theme.primary),
            ),
            Span::styled(pri_str, Style::default().fg(pri_color)),
        ]),
        Line::from(vec![
            Span::styled(
                messages.label_due_date(),
                Style::default().fg(theme.primary),
            ),
            Span::styled(due_str, Style::default().fg(theme.warning)),
        ]),
        Line::from(vec![
            Span::styled(messages.label_tags(), Style::default().fg(theme.primary)),
            Span::styled(tags_str, Style::default().fg(theme.tag)),
        ]),
        Line::from(vec![
            Span::styled(messages.label_section(), Style::default().fg(theme.primary)),
            Span::styled(section_str, Style::default().fg(theme.text)),
        ]),
        Line::from(vec![
            Span::styled(messages.label_id(), Style::default().fg(theme.text_muted)),
            Span::styled(id_str, Style::default().fg(theme.text_muted)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            messages.label_notes(),
            Style::default().fg(theme.primary),
        )),
    ];

    if t.notes.trim().is_empty() {
        lines.push(Line::from(Span::styled(
            messages.label_no_notes(),
            Style::default().fg(theme.text_muted),
        )));
    } else {
        for note_line in t.notes.lines() {
            lines.push(Line::from(Span::styled(
                note_line,
                Style::default().fg(theme.text),
            )));
        }
    }

    let details = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });
    frame.render_widget(details, area);
}
