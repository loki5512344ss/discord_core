use super::{backend, model::*, view};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use dc_core::{Event, Message, Snowflake, State};
use ratatui::{Terminal, backend::TestBackend};
use serde_json::json;

fn id(n: u64) -> Snowflake {
    Snowflake(n)
}
fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}
fn message(n: u64, author: u64) -> Message {
    serde_json::from_value(json!({"id":n.to_string(),"channel_id":"10",
        "author":{"id":author.to_string(),"username":"тест"},"content":format!("текст {n}")}))
    .unwrap()
}
fn app() -> App {
    let mut state = State {
        user: Some(serde_json::from_value(json!({"id":"1","username":"я"})).unwrap()),
        ..State::default()
    };
    for n in [10, 20] {
        let c =
            serde_json::from_value(json!({"id":n.to_string(),"type":1,"name":format!("ЛС {n}")}))
                .unwrap();
        state.channels.insert(id(n), c);
    }
    App::new(state)
}
fn open(app: &mut App) {
    assert_eq!(
        app.key(key(KeyCode::Enter), 0),
        Some(Command::History {
            channel: id(10),
            before: None
        })
    );
}

#[test]
fn selection_scroll_and_empty_lists_are_bounded() {
    let mut empty = App::new(State::default());
    for code in [KeyCode::Down, KeyCode::Up, KeyCode::Enter, KeyCode::PageUp] {
        assert_eq!(empty.key(key(code), 0), None);
    }
    let mut a = app();
    open(&mut a);
    a.history(id(10), vec![message(2, 1), message(3, 2), message(4, 1)]);
    a.focus = Focus::Messages;
    a.key(key(KeyCode::Up), 0);
    assert_eq!(a.selected_message().unwrap().id, id(3));
    a.key(key(KeyCode::Home), 0);
    assert_eq!(a.selected_message().unwrap().id, id(2));
    a.key(key(KeyCode::Down), 0);
    assert_eq!(a.selected_message().unwrap().id, id(3));
    a.focus = Focus::Channels;
    a.key(key(KeyCode::Down), 0);
    assert_eq!(
        a.key(key(KeyCode::Enter), 0),
        Some(Command::History {
            channel: id(20),
            before: None
        })
    );
    assert!(a.selected_message().is_none());
}

#[test]
fn actions_enforce_ownership_and_capture_reply_reaction_ack() {
    let mut a = app();
    open(&mut a);
    a.history(id(10), vec![message(2, 1), message(3, 2)]);
    a.focus = Focus::Messages;
    assert_eq!(a.key(key(KeyCode::Char('d')), 0), None);
    a.key(key(KeyCode::Char('e')), 0);
    assert_eq!(a.mode, Mode::Compose);
    a.key(key(KeyCode::Char('r')), 0);
    a.input = "ответ".into();
    assert_eq!(
        a.key(key(KeyCode::Enter), 0),
        Some(Command::Send {
            channel: id(10),
            content: "ответ".into(),
            reply: Some(id(3))
        })
    );
    a.finish_submission(false);
    assert_eq!(a.input, "ответ");
    a.key(key(KeyCode::Esc), 0);
    a.focus = Focus::Messages;
    a.key(key(KeyCode::Char('+')), 0);
    a.input = "👍".into();
    assert_eq!(
        a.key(key(KeyCode::Enter), 0),
        Some(Command::React {
            channel: id(10),
            message: id(3),
            emoji: "👍".into()
        })
    );
    a.finish_submission(true);
    a.focus = Focus::Messages;
    assert_eq!(
        a.key(key(KeyCode::Char('a')), 0),
        Some(Command::Ack {
            channel: id(10),
            message: id(3)
        })
    );
    a.key(key(KeyCode::Home), 0);
    a.key(key(KeyCode::Char('e')), 0);
    assert_eq!(a.input, "текст 2");
    a.input = "правка".into();
    assert_eq!(
        a.key(key(KeyCode::Enter), 0),
        Some(Command::Edit {
            channel: id(10),
            message: id(2),
            content: "правка".into()
        })
    );
    a.finish_submission(true);
    a.focus = Focus::Messages;
    a.key(key(KeyCode::Char('d')), 0);
    assert_eq!(a.mode, Mode::Delete(id(2)));
    assert_eq!(
        a.key(key(KeyCode::Enter), 0),
        Some(Command::Delete {
            channel: id(10),
            message: id(2)
        })
    );
}

#[test]
fn typing_is_throttled_and_unicode_backspace_is_safe() {
    let mut a = app();
    open(&mut a);
    a.focus = Focus::Input;
    assert_eq!(
        a.key(key(KeyCode::Char('я')), 0),
        Some(Command::Typing { channel: id(10) })
    );
    assert_eq!(a.key(key(KeyCode::Char('🙂')), 1), None);
    a.key(key(KeyCode::Backspace), 2);
    assert_eq!(a.input, "я");
    assert_eq!(
        a.key(key(KeyCode::Char('!')), 6000),
        Some(Command::Typing { channel: id(10) })
    );
}

#[test]
fn live_events_win_over_late_history_and_deleted_messages_stay_deleted() {
    let mut a = app();
    open(&mut a);
    let mut live = message(3, 2);
    live.content = "живое".into();
    a.event(&Event::MessageCreate(live), 0);
    a.event(
        &Event::MessageDelete(serde_json::from_value(json!({"id":"2","channel_id":"10"})).unwrap()),
        0,
    );
    a.event(
        &Event::MessageUpdate(
            serde_json::from_value(json!({"id":"4","channel_id":"10","content":"изменено"}))
                .unwrap(),
        ),
        0,
    );
    a.history(id(10), vec![message(2, 1), message(3, 2), message(4, 1)]);
    let messages = a.messages();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].content, "живое");
    assert_eq!(messages[1].content, "изменено");
    a.event(
        &Event::Unknown {
            name: "TYPING_START".into(),
            data: json!({"channel_id":"10","user_id":"2"}),
        },
        100,
    );
    assert!(!a.typing_text(101).is_empty());
    assert!(a.typing_text(9000).is_empty());
}

#[derive(Default)]
struct MockCore {
    calls: Vec<Command>,
}
impl backend::CoreApi for MockCore {
    async fn execute(&mut self, command: &Command) -> Result<backend::Response, ()> {
        self.calls.push(command.clone());
        Ok(backend::Response::Messages(vec![message(5, 1)]))
    }
}
#[tokio::test]
async fn model_requests_cross_mock_core_boundary() {
    let mut a = app();
    open(&mut a);
    a.focus = Focus::Input;
    a.input = "привет".into();
    let command = a.key(key(KeyCode::Enter), 0).unwrap();
    let mut mock = MockCore::default();
    let response = backend::dispatch(&mut mock, &command).await.unwrap();
    a.complete(&command, Ok(response));
    assert_eq!(
        mock.calls,
        vec![Command::Send {
            channel: id(10),
            content: "привет".into(),
            reply: None
        }]
    );
    assert!(a.input.is_empty());
    assert_eq!(a.messages()[0].id, id(5));
}

#[test]
fn render_snapshot_and_tiny_terminal() {
    let mut a = app();
    open(&mut a);
    a.history(id(10), vec![message(2, 1)]);
    let mut terminal = Terminal::new(TestBackend::new(80, 16)).unwrap();
    terminal.draw(|f| view::draw(f, &a, 0)).unwrap();
    let buffer = terminal.backend().buffer();
    let text = (0..16)
        .map(|y| {
            (0..80)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("ЛС 10"));
    assert!(text.contains("текст 2"));
    assert_eq!(text, include_str!("snapshot.txt").trim_end_matches('\n'));
    for (w, h) in [(0, 0), (1, 1), (12, 4)] {
        let mut tiny = Terminal::new(TestBackend::new(w, h)).unwrap();
        tiny.draw(|f| view::draw(f, &a, 0)).unwrap();
    }
}

#[test]
fn missing_and_blank_token_are_rejected_without_io() {
    assert!(super::configured_token(None).is_err());
    assert!(super::configured_token(Some("  ".into())).is_err());
    assert!(super::configured_token(Some("synthetic".into())).is_ok());
}

#[test]
fn failed_request_keeps_compose_and_input_and_sanitizes_controls() {
    let mut a = app();
    open(&mut a);
    a.focus = Focus::Input;
    a.input = "сохранить".into();
    let command = a.key(key(KeyCode::Enter), 0).unwrap();
    a.complete(&command, Err(()));
    assert_eq!(a.input, "сохранить");
    assert!(!a.pending);
    assert_eq!(view::safe("a\u{1b}[2J\r\u{7}b"), "a [2J  b");
}

#[tokio::test]
async fn real_adapter_builds_http_requests_on_loopback() {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        loop {
            let mut buffer = [0; 2048];
            let n = socket.read(&mut buffer).await.unwrap();
            assert!(n > 0);
            request.extend_from_slice(&buffer[..n]);
            if let Some(header) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                let text = String::from_utf8_lossy(&request[..header]);
                let length = text
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length: ")
                            .and_then(|v| v.parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                if request.len() >= header + 4 + length {
                    break;
                }
            }
        }
        let body = serde_json::to_string(&message(5, 1)).unwrap();
        socket.write_all(format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
        String::from_utf8(request).unwrap()
    });
    let mut client = dc_core::Client::new(dc_core::Token::new("synthetic"))
        .with_base_url(&format!("http://{address}/api/v10"))
        .unwrap();
    let response = backend::dispatch(
        &mut client,
        &Command::Send {
            channel: id(10),
            content: "ответ".into(),
            reply: Some(id(3)),
        },
    )
    .await
    .unwrap();
    assert!(matches!(response, backend::Response::Messages(_)));
    let request = server.await.unwrap();
    assert!(request.starts_with("POST /api/v10/channels/10/messages HTTP/1.1\r\n"));
    let body: serde_json::Value =
        serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(
        body,
        json!({"content":"ответ","message_reference":{"message_id":"3","channel_id":"10"},"allowed_mentions":{"replied_user":false}})
    );
}

#[test]
fn wrapped_messages_and_attachment_urls_are_readable() {
    let mut a = app();
    open(&mut a);
    let mut m = message(2, 1);
    m.content = "начало ".repeat(12) + "КОНЕЦ";
    m.attachments = vec![
        serde_json::from_value(json!({"id":"9","filename":"файл.txt","size":1,
        "url":"https://example.invalid/long/attachment/END.txt","proxy_url":""}))
        .unwrap(),
    ];
    a.history(id(10), vec![m]);
    let mut terminal = Terminal::new(TestBackend::new(60, 25)).unwrap();
    terminal.draw(|f| view::draw(f, &a, 0)).unwrap();
    let buffer = terminal.backend().buffer();
    let text = (0..25)
        .map(|y| {
            (0..60)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("КОНЕЦ"));
    assert!(text.contains("END.txt"));
    assert_eq!(
        text,
        include_str!("attachments-snapshot.txt").trim_end_matches('\n')
    );
}

#[test]
fn history_for_other_channel_does_not_switch_selection_or_duplicate_messages() {
    let mut a = app();
    open(&mut a);
    a.history(id(10), vec![message(2, 1)]);
    a.focus = Focus::Channels;
    a.key(key(KeyCode::Down), 0);
    a.key(key(KeyCode::Enter), 0);
    a.history(id(10), vec![message(2, 1), message(3, 1)]);
    assert_eq!(a.channel, Some(id(20)));
    assert!(a.messages().is_empty());
    a.focus = Focus::Channels;
    a.key(key(KeyCode::Up), 0);
    a.key(key(KeyCode::Enter), 0);
    a.history(id(10), vec![message(2, 1), message(3, 1)]);
    assert_eq!(a.messages().len(), 2);
}

#[test]
fn late_http_edit_preserves_gateway_update() {
    let mut a = app();
    open(&mut a);
    a.history(id(10), vec![message(2, 1)]);
    let command = Command::Edit {
        channel: id(10),
        message: id(2),
        content: "http".into(),
    };
    a.event(
        &Event::MessageUpdate(
            serde_json::from_value(json!({"id":"2","channel_id":"10","content":"новее"})).unwrap(),
        ),
        1,
    );
    a.complete(
        &command,
        Ok(backend::Response::Messages(vec![message(2, 1)])),
    );
    assert_eq!(a.messages()[0].content, "новее");
}

#[test]
fn reaction_before_history_survives_snapshot() {
    let mut a = app();
    open(&mut a);
    let reaction = serde_json::from_value(
        json!({"channel_id":"10","message_id":"2","user_id":"1","emoji":{"name":"👍"}}),
    )
    .unwrap();
    a.event(&Event::MessageReactionAdd(reaction), 1);
    a.history(id(10), vec![message(2, 1)]);
    assert_eq!(a.messages()[0].reactions[0].count, 1);
}

#[test]
fn old_session_response_cannot_finish_new_submission() {
    let mut a = app();
    open(&mut a);
    a.input = "A".into();
    let old = a.key(key(KeyCode::Enter), 0).unwrap();
    let old_epoch = a.epoch();
    a.reset(a.state.clone());
    open(&mut a);
    a.input = "B".into();
    a.key(key(KeyCode::Enter), 0);
    a.complete_epoch(
        old_epoch,
        &old,
        Ok(backend::Response::Messages(vec![message(2, 1)])),
    );
    assert!(a.pending);
    assert_eq!(a.input, "B");
    assert!(a.messages().is_empty());
}

#[test]
fn inactive_channel_flood_is_not_retained_and_active_cache_is_bounded() {
    let mut a = app();
    open(&mut a);
    for n in 1..2200 {
        let mut m = message(n, 1);
        m.channel_id = id(20);
        a.event(&Event::MessageCreate(m), n);
    }
    a.focus = Focus::Channels;
    a.key(key(KeyCode::Down), 0);
    a.key(key(KeyCode::Enter), 0);
    assert!(a.messages().is_empty());
    for n in 1..2200 {
        let mut m = message(n, 1);
        m.channel_id = id(20);
        a.event(&Event::MessageCreate(m), n);
    }
    assert!(a.messages().len() <= 1000);
}

#[test]
fn selected_message_can_scroll_to_attachment_below_viewport() {
    let mut a = app();
    open(&mut a);
    let mut m = message(2, 1);
    m.content = "x".repeat(2000);
    m.attachments=vec![serde_json::from_value(json!({"id":"9","filename":"tail","size":1,"url":"https://example.invalid/TAIL","proxy_url":""})).unwrap()];
    a.history(id(10), vec![m]);
    a.focus = Focus::Messages;
    for _ in 0..100 {
        a.key(KeyEvent::new(KeyCode::Down, KeyModifiers::CONTROL), 0);
    }
    let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
    terminal.draw(|f| view::draw(f, &a, 0)).unwrap();
    let b = terminal.backend().buffer();
    let text = (0..16)
        .flat_map(|y| (0..60).map(move |x| b[(x, y)].symbol()))
        .collect::<String>();
    assert!(text.contains("TAIL"));
}
