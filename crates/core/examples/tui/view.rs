use super::model::{App, Focus, Mode};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Style},
    widgets::{Block, List, ListItem, ListState, Paragraph, Wrap},
};
use unicode_width::UnicodeWidthChar;

/// Удаляет управляющие символы из недоверенного текста перед выводом в терминал.
pub fn safe(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}
fn wrapped(text: &str, width: usize) -> String {
    let mut output = String::new();
    let mut column = 0;
    for c in text.chars() {
        if c == '\n' {
            output.push(c);
            column = 0;
            continue;
        }
        let size = c.width().unwrap_or(0);
        if column + size > width {
            output.push('\n');
            column = 0;
        }
        output.push(c);
        column += size;
    }
    output
}
pub fn draw(frame: &mut Frame, app: &App, now: u64) {
    let area = frame.area();
    if area.width < 30 || area.height < 8 {
        frame.render_widget(Paragraph::new("Увеличьте терминал (30×8)"), area);
        return;
    }
    let rows = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(3),
        Constraint::Length(2),
    ])
    .split(area);
    let columns =
        Layout::horizontal([Constraint::Percentage(30), Constraint::Percentage(70)]).split(rows[0]);
    let border = |title: &str, focused: bool| {
        Block::bordered()
            .title(title.to_owned())
            .border_style(Style::default().fg(if focused {
                Color::Cyan
            } else {
                Color::DarkGray
            }))
    };
    let channels = List::new(
        app.destinations
            .iter()
            .map(|d| ListItem::new(safe(&d.label))),
    )
    .block(border(
        "Серверы / каналы / ЛС",
        app.focus == Focus::Channels,
    ))
    .highlight_style(Style::default().fg(Color::Yellow))
    .highlight_symbol("> ");
    let mut selection = ListState::default()
        .with_selected((!app.destinations.is_empty()).then_some(app.channel_selection));
    frame.render_stateful_widget(channels, columns[0], &mut selection);
    let messages = app.messages();
    let selected = app
        .selected_message()
        .and_then(|m| messages.iter().position(|v| v.id == m.id));
    let items = messages.iter().map(|m| {
        let mut lines = vec![format!(
            "{} [{}]: {}",
            safe(&m.author.username),
            m.id,
            safe(&m.content)
        )];
        for a in &m.attachments {
            lines.push(format!("  {}: {}", safe(&a.filename), safe(&a.url)));
        }
        if !m.reactions.is_empty() {
            lines.push(
                m.reactions
                    .iter()
                    .map(|r| {
                        format!(
                            "{} ×{}",
                            safe(r.emoji.name.as_deref().unwrap_or("emoji")),
                            r.count
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        ListItem::new(wrapped(
            &lines.join("\n"),
            usize::from(columns[1].width.saturating_sub(4)).max(1),
        ))
    });
    let title = app
        .channel
        .map(|c| format!("Сообщения #{c}"))
        .unwrap_or_else(|| "Сообщения".into());
    let list = List::new(items)
        .block(border(&title, app.focus == Focus::Messages))
        .highlight_symbol("> ")
        .highlight_style(Style::default().fg(Color::Yellow));
    if app.message_scroll > 0 {
        let text = app
            .selected_message()
            .map(|m| {
                let mut text = format!(
                    "{} [{}]: {}",
                    safe(&m.author.username),
                    m.id,
                    safe(&m.content)
                );
                for a in &m.attachments {
                    text.push_str(&format!("\n{}: {}", safe(&a.filename), safe(&a.url)));
                }
                wrapped(
                    &text,
                    usize::from(columns[1].width.saturating_sub(2)).max(1),
                )
            })
            .unwrap_or_default();
        let lines = text.lines().count();
        let height = usize::from(columns[1].height.saturating_sub(2));
        let scroll = app.message_scroll.min(lines.saturating_sub(height));
        frame.render_widget(
            Paragraph::new(text)
                .scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0))
                .block(border(&title, app.focus == Focus::Messages)),
            columns[1],
        );
    } else {
        frame.render_stateful_widget(
            list,
            columns[1],
            &mut ListState::default().with_selected(selected),
        );
    }
    let title = match app.mode {
        Mode::Compose => "Ввод".into(),
        Mode::Reply(id) => format!("Ответ {id}"),
        Mode::Edit(id) => format!("Правка {id}"),
        Mode::React(id) => format!("Реакция {id}: Unicode или name:id"),
        Mode::Delete(id) => format!("Удалить {id}? Enter — да, Esc — нет"),
    };
    // Горизонтальное окно по Unicode-символам сохраняет видимым конец длинного ввода.
    let width = usize::from(rows[1].width.saturating_sub(2));
    let chars = app.input.chars().collect::<Vec<_>>();
    let input = chars[chars.len().saturating_sub(width / 2)..]
        .iter()
        .collect::<String>();
    frame.render_widget(
        Paragraph::new(safe(&input)).block(border(&title, app.focus == Focus::Input)),
        rows[1],
    );
    let typing = app.typing_text(now);
    let status = if typing.is_empty() {
        safe(&app.status)
    } else {
        typing
    };
    frame.render_widget(Paragraph::new(format!("{status}\nTab: фокус ↑↓: выбор r: ответ e: правка d: удалить +: реакция a: прочитано Ctrl-C: выход")).wrap(Wrap{trim:false}),rows[2]);
}
