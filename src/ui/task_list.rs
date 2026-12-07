use crate::config::ListLayout;
use crate::domain::{Document, Priority, Task};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph, Wrap},
};
use std::path::Path;

pub fn render_main_view(
    document: &Document,
    selected_index: usize,
    layout_mode: ListLayout,
    tasks_file: Option<&Path>,
    status_message: Option<&str>,
    frame: &mut Frame,
) {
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
        // Tab 1: Liste (active)
        Span::styled(
            "[ 1: Liste ]",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        // Tab 2: Kanban (inactive)
        Span::styled("[ 2: Kanban ]", Style::default().fg(Color::Gray)),
        Span::styled(" • ", Style::default().fg(Color::DarkGray)),
        Span::styled(&file_display, Style::default().fg(Color::Yellow)),
    ]);

    let header = Paragraph::new(header_line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Cyan)),
    );
    frame.render_widget(header, chunks[0]);

    // 2. Two-Pane Split: Horizontal (Side-by-side) or Vertical (Stacked)
    let split_direction = match layout_mode {
        ListLayout::Horizontal => Direction::Horizontal,
        ListLayout::Vertical => Direction::Vertical,
    };

    let body_chunks = Layout::default()
        .direction(split_direction)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(chunks[1]);

    let tasks = document.tasks();
    let selected_task = tasks.get(selected_index).copied();

    // Render Pane 1 (Task List)
    render_list_pane(&tasks, selected_index, body_chunks[0], frame);

    // Render Pane 2 (Task Details)
    render_detail_pane(selected_task, body_chunks[1], frame);

    // 3. Dedicated Footer / Shortcuts
    let footer_block = Block::default()
        .title(" ⌨️ Befehle & Shortcuts ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));

    let footer_line = if let Some(msg) = status_message {
        Line::from(vec![
            Span::styled(" ℹ️  ", Style::default().fg(Color::Cyan)),
            Span::styled(
                msg,
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled(
                " [a] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Neu  "),
            Span::styled(
                "[e] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Edit  "),
            Span::styled(
                "[d] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Löschen  "),
            Span::styled(
                "[Space] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Abhaken  "),
            Span::styled(
                "[s] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Status  "),
            Span::styled(
                "[c] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Settings  "),
            Span::styled(
                "[↑/↓] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Navigieren  "),
            Span::styled(
                "[q] ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Beenden"),
        ])
    };

    let footer = Paragraph::new(footer_line)
        .alignment(Alignment::Center)
        .block(footer_block);
    frame.render_widget(footer, chunks[2]);
}

fn render_list_pane(
    tasks: &[&Task],
    selected_index: usize,
    area: ratatui::layout::Rect,
    frame: &mut Frame,
) {
    let items: Vec<ListItem> = tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let is_selected = i == selected_index;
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

            let title_style = if is_selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else if task.status.is_done() {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default().fg(Color::White)
            };

            let mut spans = vec![
                Span::styled(format!(" {check} "), check_style),
                Span::styled(&task.title, title_style),
            ];

            if task.status.as_str() != "Offen" && task.status.as_str() != "Erledigt" {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    format!("[{}]", task.status.as_str()),
                    Style::default().fg(Color::Cyan),
                ));
            }

            for tag in &task.tags {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    format!("#{tag}"),
                    Style::default().fg(Color::Magenta),
                ));
            }

            if let Some(tag) = task.priority.as_tag() {
                let color = match task.priority {
                    Priority::High => Color::Red,
                    Priority::Medium => Color::Yellow,
                    Priority::Low => Color::Blue,
                    Priority::None => Color::DarkGray,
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
                    Style::default().fg(Color::Yellow),
                ))
                .chain(spans)
                .collect::<Vec<_>>(),
            );

            ListItem::new(item_line)
        })
        .collect();

    let list_block = Block::default()
        .title(format!(" Aufgaben ({}) ", tasks.len()))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::White));

    let list = List::new(items).block(list_block);
    frame.render_widget(list, area);
}

fn render_detail_pane(task: Option<&Task>, area: ratatui::layout::Rect, frame: &mut Frame) {
    let block = Block::default()
        .title(" Details ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::White));

    let Some(t) = task else {
        let placeholder = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "Keine Aufgabe ausgewählt.",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Drücke [a] um eine neue Aufgabe anzulegen.",
                Style::default().fg(Color::Gray),
            )),
        ])
        .alignment(Alignment::Center)
        .block(block);
        frame.render_widget(placeholder, area);
        return;
    };

    let check = if t.status.is_done() { "[✓]" } else { "[ ]" };
    let status_color = if t.status.is_done() {
        Color::Green
    } else {
        match t.status.as_str().to_lowercase().as_str() {
            "in umsetzung" | "in progress" => Color::Cyan,
            "in test" | "testing" => Color::LightMagenta,
            "in planung" | "planned" => Color::Blue,
            _ => Color::Yellow,
        }
    };

    let status_span = Span::styled(
        format!("{check} {}", t.status.as_str()),
        Style::default()
            .fg(status_color)
            .add_modifier(Modifier::BOLD),
    );

    let (pri_str, pri_color) = match t.priority {
        Priority::High => ("High (!high)", Color::Red),
        Priority::Medium => ("Medium (!medium)", Color::Yellow),
        Priority::Low => ("Low (!low)", Color::Blue),
        Priority::None => ("None", Color::DarkGray),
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
    let id_str = if t.id.is_empty() { "—" } else { &t.id };

    let mut lines = vec![
        Line::from(vec![
            Span::styled("Titel:      ", Style::default().fg(Color::Cyan)),
            Span::styled(
                &t.title,
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Status:     ", Style::default().fg(Color::Cyan)),
            status_span,
        ]),
        Line::from(vec![
            Span::styled("Priorität:  ", Style::default().fg(Color::Cyan)),
            Span::styled(pri_str, Style::default().fg(pri_color)),
        ]),
        Line::from(vec![
            Span::styled("Tags:       ", Style::default().fg(Color::Cyan)),
            Span::styled(tags_str, Style::default().fg(Color::Magenta)),
        ]),
        Line::from(vec![
            Span::styled("Abschnitt:  ", Style::default().fg(Color::Cyan)),
            Span::styled(section_str, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("ID:         ", Style::default().fg(Color::DarkGray)),
            Span::styled(id_str, Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Notizen & Beschreibung:",
            Style::default().fg(Color::Cyan),
        )),
    ];

    if t.notes.trim().is_empty() {
        lines.push(Line::from(Span::styled(
            "(keine Notizen vorhanden)",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for note_line in t.notes.lines() {
            lines.push(Line::from(Span::styled(
                note_line,
                Style::default().fg(Color::Gray),
            )));
        }
    }

    let details = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });
    frame.render_widget(details, area);
}
