use dc_http::{Client, HttpError, Token};
use dc_types::Snowflake;
use std::time::{Duration, Instant};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn server(
    responses: Vec<(u16, &'static str)>,
) -> (String, tokio::task::JoinHandle<Vec<(String, Instant)>>) {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let mut requests = Vec::new();
        for (status, body) in responses {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut bytes = Vec::new();
            loop {
                let mut buf = [0; 4096];
                let n = stream.read(&mut buf).await.unwrap();
                assert_ne!(n, 0);
                bytes.extend_from_slice(&buf[..n]);
                if let Some(end) = bytes.windows(4).position(|x| x == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&bytes[..end]).to_lowercase();
                    let len = headers
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length: "))
                        .map(|x| x.parse::<usize>().unwrap())
                        .unwrap_or(0);
                    if bytes.len() >= end + 4 + len {
                        break;
                    }
                }
            }
            requests.push((String::from_utf8(bytes).unwrap(), Instant::now()));
            let response = format!(
                "HTTP/1.1 {status} Test\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        }
        requests
    });
    (url, task)
}

fn client(url: &str) -> Client {
    Client::new(Token::new("synthetic-secret"))
        .with_base_url(url)
        .unwrap()
}

#[tokio::test]
async fn chat_routes_match_functional_contracts() {
    use dc_http::{
        BulkAck, ChannelOverridePatch, CreateChannel, EditChannel, GuildSettingsPatch,
        MessageHistory,
    };
    use serde_json::json;
    let channel = r#"{"id":"20","type":0,"topic":"topic","last_pin_timestamp":null}"#;
    let message = include_str!("../../types/tests/fixtures/message.json");
    let member = r#"{"user":{"id":"2","username":"peer"},"nick":null,"roles":["4"]}"#;
    let (url, task) = server(vec![
        (200,"[]"),(200,"[]"),(200,"[]"),(200,message),
        (200,r#"{"items":[],"has_more":false}"#),(204,""),(204,""),
        (200,channel),(201,channel),(200,channel),(200,channel),(204,""),
        (200,r#"{"code":"a/b","guild":{"id":"10"},"channel":{"id":"20","type":0}}"#),
        (200,r#"{"code":"a/b","guild":{"id":"10"}}"#),
        (200,r#"{"user":{"id":"2","username":"peer"},"user_profile":{"bio":"hello"}}"#),
        (200,member),(200,"[]"),(200,r#"[{"id":"2","type":3,"user":{"id":"2","username":"peer"}}]"#),
        (204,""),(204,""),(204,""),
        (200,r#"{"guild_id":"10","muted":true,"channel_overrides":[{"channel_id":"20","muted":true}]}"#),
        (200,r#"[{"id":"40","name":"party","animated":true,"roles":[]}]"#),
        (204,""),(200,r#"{"id":"2","username":"peer"}"#),
    ]).await;
    let c = client(&url);
    let (ch, m, g, u) = (Snowflake(20), Snowflake(30), Snowflake(10), Snowflake(2));
    for (before, after, around) in [
        (Some(m), None, None),
        (None, Some(m), None),
        (None, None, Some(m)),
    ] {
        assert!(
            c.message_history(
                ch,
                &MessageHistory {
                    limit: 100,
                    before,
                    after,
                    around
                }
            )
            .await
            .unwrap()
            .is_empty()
        );
    }
    assert_eq!(c.reply_message(ch, m, "reply", false).await.unwrap().id, m);
    assert!(
        !c.list_pins(ch, Some("2026-01-01T00:00:00Z"), 50)
            .await
            .unwrap()
            .has_more
    );
    c.pin_message(ch, m).await.unwrap();
    c.unpin_message(ch, m).await.unwrap();
    assert_eq!(c.channel(ch).await.unwrap().topic.as_deref(), Some("topic"));
    c.create_guild_channel(
        g,
        &CreateChannel {
            name: "chat".into(),
            kind: 0,
            topic: Some("topic".into()),
            parent_id: Some(Snowflake(9)),
            rate_limit_per_user: Some(5),
        },
    )
    .await
    .unwrap();
    c.edit_channel(
        ch,
        &EditChannel {
            topic: Some(None),
            parent_id: Some(None),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    c.delete_channel(ch).await.unwrap();
    c.leave_guild(g).await.unwrap();
    assert_eq!(c.invite("a/b").await.unwrap().code, "a/b");
    c.accept_invite("a/b").await.unwrap();
    assert_eq!(
        c.user_profile(u, Some(g))
            .await
            .unwrap()
            .user_profile
            .unwrap()
            .bio
            .as_deref(),
        Some("hello")
    );
    assert_eq!(
        c.guild_member(g, u).await.unwrap().roles,
        vec![Snowflake(4)]
    );
    c.guild_members(g, Some(u), 1000).await.unwrap();
    assert_eq!(c.relationships().await.unwrap()[0].kind, 3);
    c.request_friend("peer", None).await.unwrap();
    c.accept_friend(u).await.unwrap();
    c.remove_relationship(u).await.unwrap();
    let mut patch = GuildSettingsPatch {
        muted: Some(true),
        ..Default::default()
    };
    patch.channel_overrides.insert(
        ch,
        ChannelOverridePatch {
            muted: Some(true),
            ..Default::default()
        },
    );
    assert_eq!(
        c.update_guild_settings(Some(g), &patch)
            .await
            .unwrap()
            .channel_overrides[0]
            .channel_id,
        ch
    );
    assert!(c.guild_emojis(g).await.unwrap()[0].animated);
    c.bulk_ack(&[BulkAck {
        channel_id: ch,
        message_id: m,
        read_state_type: 0,
    }])
    .await
    .unwrap();
    assert_eq!(c.user(u).await.unwrap().id, u);
    let requests = task.await.unwrap();
    let expected = [
        "GET /channels/20/messages?limit=100&before=30",
        "GET /channels/20/messages?limit=100&after=30",
        "GET /channels/20/messages?limit=100&around=30",
        "POST /channels/20/messages",
        "GET /channels/20/messages/pins?limit=50&before=2026-01-01T00%3A00%3A00Z",
        "PUT /channels/20/messages/pins/30",
        "DELETE /channels/20/messages/pins/30",
        "GET /channels/20",
        "POST /guilds/10/channels",
        "PATCH /channels/20",
        "DELETE /channels/20",
        "DELETE /users/@me/guilds/10",
        "GET /invites/a%2Fb",
        "POST /invites/a%2Fb",
        "GET /users/2/profile?guild_id=10",
        "GET /guilds/10/members/2",
        "GET /guilds/10/members?limit=1000&after=2",
        "GET /users/@me/relationships",
        "POST /users/@me/relationships",
        "PUT /users/@me/relationships/2",
        "DELETE /users/@me/relationships/2",
        "PATCH /users/@me/guilds/10/settings",
        "GET /guilds/10/emojis",
        "POST /read-states/ack-bulk",
        "GET /users/2",
    ];
    assert_eq!(requests.len(), expected.len());
    for ((r, _), e) in requests.iter().zip(expected) {
        assert!(r.starts_with(&format!("{e} HTTP/1.1\r\n")), "{r}");
    }
    let body = |i: usize| {
        serde_json::from_str::<serde_json::Value>(requests[i].0.split_once("\r\n\r\n").unwrap().1)
            .unwrap()
    };
    assert_eq!(
        body(3),
        json!({"content":"reply","message_reference":{"message_id":"30","channel_id":"20"},"allowed_mentions":{"replied_user":false}})
    );
    assert_eq!(
        body(8),
        json!({"name":"chat","type":0,"topic":"topic","parent_id":"9","rate_limit_per_user":5})
    );
    assert_eq!(body(9), json!({"topic":null,"parent_id":null}));
    assert_eq!(body(11), json!({}));
    assert_eq!(body(13), json!({}));
    assert_eq!(body(18), json!({"username":"peer"}));
    assert_eq!(body(19), json!({}));
    assert_eq!(
        body(21),
        json!({"muted":true,"channel_overrides":{"20":{"muted":true}}})
    );
    assert_eq!(
        body(23),
        json!({"read_states":[{"channel_id":"20","message_id":"30","read_state_type":0}]})
    );
}

#[tokio::test]
async fn default_headers_cover_requests_retries_and_independent_clients() {
    let message = include_str!("../../types/tests/fixtures/message.json");
    let (url, task) = server(vec![
        (429, r#"{"retry_after":0}"#),
        (200, r#"{"id":"1","username":"self"}"#),
        (200, message),
        (200, message),
        (200, r#"{"id":"1","username":"self"}"#),
    ])
    .await;
    let c = client(&url);
    c.current_user().await.unwrap();
    c.clone().send_message(Snowflake(20), "test").await.unwrap();
    c.upload_attachment(Snowflake(20), "test.txt", b"data".to_vec(), "file")
        .await
        .unwrap();
    client(&url).current_user().await.unwrap();
    let requests = task.await.unwrap();
    let mut installation_id = None;
    for (request, _) in &requests {
        let header = |name: &str| {
            request
                .split("\r\n\r\n")
                .next()
                .unwrap()
                .lines()
                .find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    key.eq_ignore_ascii_case(name).then(|| value.trim())
                })
                .unwrap_or_else(|| panic!("missing {name}"))
        };
        assert_eq!(header("Sec-Fetch-Dest"), "empty");
        assert_eq!(header("Sec-Fetch-Mode"), "cors");
        assert_eq!(header("Sec-Fetch-Site"), "same-origin");
        let id = uuid::Uuid::parse_str(header("X-Installation-ID")).unwrap();
        assert_eq!(id.get_version_num(), 4);
        assert_eq!(*installation_id.get_or_insert(id), id);
        assert_ne!(
            id.to_string(),
            dc_types::ClientIdentity::default().client_launch_id
        );
        assert!(!header("X-Discord-Timezone").is_empty());
        use base64::Engine;
        let properties: serde_json::Value = serde_json::from_slice(
            &base64::engine::general_purpose::STANDARD
                .decode(header("X-Super-Properties"))
                .unwrap(),
        )
        .unwrap();
        let locale = properties["system_locale"].as_str().unwrap();
        let preferences = header("Accept-Language");
        assert!(
            preferences.split(',').next().unwrap() == locale || preferences == "en-US,en;q=0.9",
            "unexpected language preferences for {locale:?}: {preferences}"
        );
        let languages: Vec<_> = header("Accept-Language")
            .split(',')
            .map(|v| v.split(';').next().unwrap().to_ascii_lowercase())
            .collect();
        let mut unique = languages.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(languages.len(), unique.len());
    }
    assert_eq!(requests.len(), 5);
}

#[tokio::test]
async fn every_request_includes_decodable_super_properties_header() {
    let (url, task) = server(vec![(200, r#"{"id":"1","username":"self"}"#)]).await;
    let response = client(&url).current_user().await.unwrap();
    assert_eq!(response.username, "self");
    let requests = task.await.unwrap();
    let header = requests[0]
        .0
        .lines()
        .find_map(|line| {
            line.to_ascii_lowercase()
                .starts_with("x-super-properties: ")
                .then(|| line.split_once(':').unwrap().1.trim())
        })
        .expect("X-Super-Properties header");
    use base64::Engine;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(header)
        .unwrap();
    let properties: serde_json::Value = serde_json::from_slice(&decoded).unwrap();
    assert_eq!(properties["browser"], "Discord Client");
    assert_eq!(properties["design_id"], 4);
    let user_agent = requests[0]
        .0
        .lines()
        .find_map(|line| {
            line.to_ascii_lowercase()
                .starts_with("user-agent: ")
                .then(|| line.split_once(':').unwrap().1.trim())
        })
        .expect("User-Agent header");
    assert_eq!(properties["browser_user_agent"], user_agent);
}

#[tokio::test]
async fn chat_validation_rejects_invalid_inputs_before_io() {
    use dc_http::{CreateChannel, EditChannel, MessageHistory};
    let c = client("http://localhost:1");
    let id = Snowflake(1);
    for options in [
        MessageHistory {
            limit: 0,
            ..Default::default()
        },
        MessageHistory {
            limit: 101,
            ..Default::default()
        },
        MessageHistory {
            limit: 10,
            before: Some(id),
            after: Some(id),
            around: None,
        },
    ] {
        assert!(matches!(
            c.message_history(id, &options).await,
            Err(HttpError::InvalidParameters)
        ));
    }
    assert!(matches!(
        c.list_pins(id, None, 0).await,
        Err(HttpError::InvalidLimit)
    ));
    assert!(matches!(
        c.list_pins(id, None, 51).await,
        Err(HttpError::InvalidLimit)
    ));
    assert!(matches!(
        c.guild_members(id, None, 1001).await,
        Err(HttpError::InvalidLimit)
    ));
    assert!(matches!(
        c.create_guild_channel(id, &CreateChannel::default()).await,
        Err(HttpError::InvalidParameters)
    ));
    assert!(matches!(
        c.edit_channel(
            id,
            &EditChannel {
                name: Some("".into()),
                ..Default::default()
            }
        )
        .await,
        Err(HttpError::InvalidParameters)
    ));
    for code in ["", ".", ".."] {
        assert!(matches!(
            c.invite(code).await,
            Err(HttpError::InvalidParameters)
        ));
        assert!(matches!(
            c.accept_invite(code).await,
            Err(HttpError::InvalidParameters)
        ));
    }
    assert!(matches!(
        c.request_friend("", None).await,
        Err(HttpError::InvalidParameters)
    ));
    assert!(matches!(
        c.bulk_ack(&[]).await,
        Err(HttpError::InvalidParameters)
    ));
}

#[tokio::test]
async fn new_chat_routes_share_retries_and_typed_errors() {
    let (url, task) = server(vec![
        (429, r#"{"retry_after":0.01}"#),
        (204, ""),
        (403, r#"{"code":50013}"#),
        (401, r#"{"code":0}"#),
    ])
    .await;
    let c = client(&url);
    c.pin_message(Snowflake(20), Snowflake(30)).await.unwrap();
    assert!(matches!(
        c.user(Snowflake(2)).await,
        Err(HttpError::Status(403))
    ));
    assert!(matches!(
        c.relationships().await,
        Err(HttpError::Unauthorized)
    ));
    let requests = task.await.unwrap();
    assert_eq!(requests.len(), 4);
    assert_eq!(requests[0].0, requests[1].0);
}

#[tokio::test]
async fn extended_routes_and_payloads() {
    use dc_http::{AckMessage, CreateThread, SearchQuery, SearchScope};
    let channel = r#"{"id":"21","type":11,"parent_id":"20"}"#;
    let message = include_str!("../../types/tests/fixtures/message.json");
    let (url, task) = server(vec![
        (200, r#"{"id":"21","type":1}"#),
        (200, "[]"),
        (201, channel),
        (201, channel),
        (204, ""),
        (204, ""),
        (204, ""),
        (204, ""),
        (200, r#"[{"id":"2","username":"peer"}]"#),
        (200, message),
        (204, ""),
        (200, r#"{"total_results":0,"messages":[]}"#),
        (200, r#"{"total_results":0,"messages":[]}"#),
        (200, r#"{"token":null}"#),
        (204, ""),
    ])
    .await;
    let c = client(&url);
    let (ch, m) = (Snowflake(20), Snowflake(30));
    assert_eq!(c.create_dm(Snowflake(2)).await.unwrap().kind, 1);
    assert!(c.list_dms().await.unwrap().is_empty());
    let opts = CreateThread {
        name: "topic".into(),
        auto_archive_duration: Some(60),
        kind: Some(12),
        invitable: Some(false),
        rate_limit_per_user: Some(5),
    };
    c.create_thread(ch, Some(m), &opts).await.unwrap();
    c.create_thread(ch, None, &opts).await.unwrap();
    c.join_thread(Snowflake(21)).await.unwrap();
    c.leave_thread(Snowflake(21)).await.unwrap();
    c.add_reaction(ch, m, "👍").await.unwrap();
    c.remove_reaction(ch, m, "party:42").await.unwrap();
    assert_eq!(
        c.list_reactors(ch, m, "👍", Some(Snowflake(1)), 100)
            .await
            .unwrap()[0]
            .id,
        Snowflake(2)
    );
    assert_eq!(c.edit_message(ch, m, "new").await.unwrap().id, m);
    c.delete_message(ch, m).await.unwrap();
    let query = SearchQuery {
        content: Some("a & b/雪".into()),
        offset: Some(25),
        ..Default::default()
    };
    c.search_messages(SearchScope::Channel(ch), &query)
        .await
        .unwrap();
    c.search_messages(SearchScope::Guild(Snowflake(10)), &SearchQuery::default())
        .await
        .unwrap();
    assert_eq!(
        c.ack_message(
            ch,
            m,
            &AckMessage {
                token: None,
                last_viewed: Some(123),
                ..Default::default()
            }
        )
        .await
        .unwrap()
        .token,
        None
    );
    c.trigger_typing(ch).await.unwrap();
    let requests = task.await.unwrap();
    let expected = [
        "POST /users/@me/channels",
        "GET /users/@me/channels",
        "POST /channels/20/messages/30/threads",
        "POST /channels/20/threads",
        "PUT /channels/21/thread-members/@me",
        "DELETE /channels/21/thread-members/@me",
        "PUT /channels/20/messages/30/reactions/%F0%9F%91%8D/@me",
        "DELETE /channels/20/messages/30/reactions/party%3A42/0/@me",
        "GET /channels/20/messages/30/reactions/%F0%9F%91%8D?after=1&limit=100",
        "PATCH /channels/20/messages/30",
        "DELETE /channels/20/messages/30",
        "GET /channels/20/messages/search?content=a+%26+b%2F%E9%9B%AA&offset=25",
        "GET /guilds/10/messages/search",
        "POST /channels/20/messages/30/ack",
        "POST /channels/20/typing",
    ];
    for ((request, _), expected) in requests.iter().zip(expected) {
        assert!(
            request.starts_with(&format!("{expected} HTTP/1.1\r\n")),
            "{request}"
        );
    }
    let body = |i: usize| {
        serde_json::from_str::<serde_json::Value>(requests[i].0.split_once("\r\n\r\n").unwrap().1)
            .unwrap()
    };
    assert_eq!(body(0), serde_json::json!({"recipients":["2"]}));
    assert_eq!(
        body(2),
        serde_json::json!({"name":"topic","auto_archive_duration":60,"rate_limit_per_user":5})
    );
    assert_eq!(
        body(3),
        serde_json::json!({"name":"topic","auto_archive_duration":60,"type":12,"invitable":false,"rate_limit_per_user":5})
    );
    assert_eq!(body(9), serde_json::json!({"content":"new"}));
    assert_eq!(
        body(13),
        serde_json::json!({"token":null,"last_viewed":123})
    );
}

#[tokio::test]
async fn multipart_replays_after_429_and_clones_share_gate() {
    let (url, task) = server(vec![
        (429, r#"{"retry_after":0.06,"global":true}"#),
        (200, include_str!("../../types/tests/fixtures/message.json")),
        (204, ""),
    ])
    .await;
    let c = client(&url);
    let clone = c.clone();
    let upload = tokio::spawn(async move {
        c.upload_attachment(Snowflake(20), "a.txt", b"file-data".to_vec(), "caption")
            .await
            .unwrap()
    });
    tokio::time::sleep(Duration::from_millis(15)).await;
    clone.trigger_typing(Snowflake(20)).await.unwrap();
    assert_eq!(upload.await.unwrap().id, Snowflake(30));
    let requests = task.await.unwrap();
    for (request, _) in &requests[..2] {
        assert!(request.starts_with("POST /channels/20/messages HTTP/1.1"));
        assert!(request.contains("multipart/form-data; boundary="));
        assert!(request.contains("name=\"files[0]\"; filename=\"a.txt\""));
        assert!(request.contains("file-data"));
        assert!(request.contains("name=\"payload_json\""));
        assert!(request.contains(r#""content":"caption""#));
        assert!(request.contains(r#""filename":"a.txt""#));
    }
    assert!(requests[1].1.duration_since(requests[0].1) >= Duration::from_millis(60));
    assert!(
        requests[2]
            .0
            .starts_with("POST /channels/20/typing HTTP/1.1")
    );
}

#[tokio::test]
async fn new_routes_validate_limits_and_preserve_errors() {
    let (url, task) = server(vec![
        (401, "secret"),
        (403, "secret"),
        (429, r#"{"retry_after":0}"#),
        (429, r#"{"retry_after":0}"#),
        (429, r#"{"retry_after":0}"#),
        (429, r#"{"retry_after":0}"#),
        (429, r#"{"retry_after":0}"#),
        (429, r#"{"retry_after":0}"#),
    ])
    .await;
    let c = client(&url);
    for limit in [0, 101] {
        assert!(matches!(
            c.list_reactors(Snowflake(1), Snowflake(2), "x", None, limit)
                .await,
            Err(HttpError::InvalidLimit)
        ));
    }
    assert!(matches!(
        c.trigger_typing(Snowflake(1)).await,
        Err(HttpError::Unauthorized)
    ));
    assert!(matches!(
        c.delete_message(Snowflake(1), Snowflake(2)).await,
        Err(HttpError::Status(403))
    ));
    assert!(matches!(
        c.add_reaction(Snowflake(1), Snowflake(2), "x").await,
        Err(HttpError::RateLimited)
    ));
    assert_eq!(task.await.unwrap().len(), 8);
}

#[tokio::test]
async fn attachment_preserves_binary_bytes() {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut bytes = Vec::new();
        loop {
            let mut buf = [0; 4096];
            let n = stream.read(&mut buf).await.unwrap();
            assert_ne!(n, 0);
            bytes.extend_from_slice(&buf[..n]);
            if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&bytes[..end]).to_lowercase();
                let len: usize = headers
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length: "))
                    .unwrap()
                    .parse()
                    .unwrap();
                if bytes.len() >= end + 4 + len {
                    break;
                }
            }
        }
        assert!(bytes.windows(5).any(|w| w == [0, 255, 128, 13, 10]));
        let body = include_str!("../../types/tests/fixtures/message.json");
        stream.write_all(format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
    });
    client(&url)
        .upload_attachment(Snowflake(20), "binary.dat", vec![0, 255, 128, 13, 10], "")
        .await
        .unwrap();
    task.await.unwrap();
}

#[tokio::test]
async fn typing_cooldown_and_search_pending_are_not_decode_errors() {
    use dc_http::{SearchQuery, SearchScope};
    let (url, task) = server(vec![
        (
            200,
            r#"{"message_send_cooldown_ms":1200.5,"thread_create_cooldown_ms":250}"#,
        ),
        (
            202,
            r#"{"code":110000,"documents_indexed":42,"retry_after":0.5,"message":"indexing"}"#,
        ),
    ])
    .await;
    let c = client(&url);
    assert_eq!(
        c.trigger_typing(Snowflake(20))
            .await
            .unwrap()
            .message_send_cooldown_ms,
        Some(1200.5)
    );
    assert!(
        matches!(c.search_messages(SearchScope::Channel(Snowflake(20)),&SearchQuery::default()).await,Err(HttpError::SearchPending { retry_after, documents_indexed:42 }) if retry_after==Duration::from_millis(500))
    );
    task.await.unwrap();
}

#[tokio::test]
async fn retries_after_429() {
    let (url, task) = server(vec![
        (429, r#"{"retry_after":0.08,"global":true}"#),
        (200, r#"{"id":"1","username":"synthetic"}"#),
    ])
    .await;
    assert_eq!(client(&url).current_user().await.unwrap().id, Snowflake(1));
    let requests = task.await.unwrap();
    assert!(requests[1].1.duration_since(requests[0].1) >= Duration::from_millis(80));
}

#[tokio::test]
async fn unauthorized_is_typed_error() {
    let (url, task) = server(vec![(401, r#"{"message":"synthetic-secret"}"#)]).await;
    let error = client(&url).current_user().await.unwrap_err();
    assert!(matches!(error, HttpError::Unauthorized));
    assert!(!format!("{error:?} {error}").contains("synthetic-secret"));
    assert_eq!(task.await.unwrap().len(), 1);
}

#[test]
fn token_redacted_in_debug() {
    let token = Token::new("synthetic-secret");
    assert!(!format!("{token:?}").contains("synthetic-secret"));
    assert!(!format!("{:?}", Client::new(token)).contains("synthetic-secret"));
}

#[tokio::test]
async fn send_message_matches_capture() {
    // Synthetic contract fixture, not a real captured request.
    let (url, task) = server(vec![(
        200,
        include_str!("../../types/tests/fixtures/message.json"),
    )])
    .await;
    assert_eq!(
        client(&url)
            .send_message(Snowflake(20), "hello")
            .await
            .unwrap()
            .id,
        Snowflake(30)
    );
    let requests = task.await.unwrap();
    assert!(
        requests[0]
            .0
            .starts_with("POST /channels/20/messages HTTP/1.1\r\n")
    );
    assert!(
        requests[0]
            .0
            .contains("authorization: synthetic-secret\r\n")
    );
    let body = requests[0].0.split_once("\r\n\r\n").unwrap().1;
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(body).unwrap(),
        serde_json::json!({"content":"hello"})
    );
}

#[tokio::test]
async fn routes_and_history_limit() {
    let (url, task) = server(vec![(200, "[]"), (200, "[]"), (200, "[]")]).await;
    let c = client(&url);
    c.guilds().await.unwrap();
    c.channels(Snowflake(10)).await.unwrap();
    c.messages(Snowflake(20), 100).await.unwrap();
    assert!(matches!(
        c.messages(Snowflake(20), 0).await,
        Err(HttpError::InvalidLimit)
    ));
    assert!(matches!(
        c.messages(Snowflake(20), 101).await,
        Err(HttpError::InvalidLimit)
    ));
    let requests = task.await.unwrap();
    for (request, path) in requests.iter().zip([
        "/users/@me/guilds?limit=200",
        "/guilds/10/channels",
        "/channels/20/messages?limit=100",
    ]) {
        assert!(request.0.starts_with(&format!("GET {path} HTTP/1.1")));
    }
}
