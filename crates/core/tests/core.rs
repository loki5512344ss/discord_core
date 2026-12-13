use dc_core::{Compression, DiscordCore, Encoding, Event, GatewayConfig, Snowflake, Token};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::{
    net::TcpListener,
    sync::oneshot,
    time::{Duration, timeout},
};
use tokio_tungstenite::{accept_async, tungstenite::Message};

async fn setup() -> (
    DiscordCore,
    oneshot::Sender<()>,
    tokio::task::JoinHandle<()>,
) {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server_url = url.clone();
    let (tx, rx) = oneshot::channel();
    let task = tokio::spawn(async move {
        let mut ws = accept_async(listener.accept().await.unwrap().0)
            .await
            .unwrap();
        ws.send(Message::Text(
            json!({"op":10,"d":{"heartbeat_interval":10000}})
                .to_string()
                .into(),
        ))
        .await
        .unwrap();
        ws.next().await.unwrap().unwrap();
        let ready = json!({"op":0,"s":1,"t":"READY","d":{"user":{"id":"1","username":"synthetic"},"session_id":"session","resume_gateway_url":server_url,"guilds":[{"id":"10","name":"Test guild","channels":[{"id":"20","type":0,"name":"general"}]}],"private_channels":[{"id":"21","type":1}]}});
        ws.send(Message::Text(ready.to_string().into()))
            .await
            .unwrap();
        rx.await.unwrap();
        let message: serde_json::Value =
            serde_json::from_str(include_str!("../../types/tests/fixtures/message.json")).unwrap();
        ws.send(Message::Text(
            json!({"op":0,"s":2,"t":"MESSAGE_CREATE","d":message})
                .to_string()
                .into(),
        ))
        .await
        .unwrap();
        // Keep the connection alive until the core is dropped.
        while let Some(Ok(_)) = ws.next().await {}
    });
    let core = timeout(
        Duration::from_secs(3),
        DiscordCore::login_with_urls_and_config(
            Token::new("synthetic"),
            "http://localhost:1",
            &url,
            GatewayConfig {
                encoding: Encoding::Json,
                compression: Compression::None,
                ..Default::default()
            },
        ),
    )
    .await
    .unwrap()
    .unwrap();
    (core, tx, task)
}

#[tokio::test]
async fn ready_fills_cache() {
    let (core, tx, task) = setup().await;
    let state = core.state().await;
    assert_eq!(state.user.unwrap().id, Snowflake(1));
    assert_eq!(state.guilds[&Snowflake(10)].name, "Test guild");
    assert_eq!(state.channels[&Snowflake(20)].guild_id, Some(Snowflake(10)));
    assert_eq!(state.channels[&Snowflake(21)].kind, 1);
    drop(tx);
    drop(core);
    task.abort();
}

#[tokio::test]
async fn chat_gateway_updates_are_visible_when_event_is_published() {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let (start, started) = oneshot::channel();
    let (step, mut steps) = tokio::sync::mpsc::channel(1);
    let task = tokio::spawn(async move {
        let mut ws = accept_async(listener.accept().await.unwrap().0)
            .await
            .unwrap();
        ws.send(Message::Text(
            json!({"op":10,"d":{"heartbeat_interval":10000}})
                .to_string()
                .into(),
        ))
        .await
        .unwrap();
        ws.next().await.unwrap().unwrap();
        ws.send(Message::Text(json!({"op":0,"s":1,"t":"READY","d":{"user":{"id":"1","username":"self"},"session_id":"s","guilds":[{"id":"10","channels":[{"id":"20","type":0}]}]}}).to_string().into())).await.unwrap();
        started.await.unwrap();
        for (i, (name, data)) in [
            ("RELATIONSHIP_ADD", json!({"id":"2","type":3})),
            (
                "GUILD_MEMBER_ADD",
                json!({"guild_id":"10","user":{"id":"2","username":"peer"},"roles":["4"]}),
            ),
            (
                "GUILD_MEMBER_UPDATE",
                json!({"guild_id":"10","user":{"id":"2"},"nick":"new"}),
            ),
            (
                "GUILD_EMOJIS_UPDATE",
                json!({"guild_id":"10","emojis":[{"id":"40","name":"party"}]}),
            ),
            (
                "USER_GUILD_SETTINGS_UPDATE",
                json!({"guild_id":"10","muted":true}),
            ),
            (
                "MESSAGE_ACK",
                json!({"channel_id":"20","message_id":"30","mention_count":0}),
            ),
            (
                "CHANNEL_PINS_UPDATE",
                json!({"channel_id":"20","last_pin_timestamp":"now"}),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            ws.send(Message::Text(
                json!({"op":0,"s":i+2,"t":name,"d":data}).to_string().into(),
            ))
            .await
            .unwrap();
            steps.recv().await.unwrap();
        }
        while let Some(Ok(_)) = ws.next().await {}
    });
    let core = DiscordCore::login_with_urls_and_config(
        Token::new("synthetic"),
        "http://localhost:1",
        &url,
        GatewayConfig {
            encoding: Encoding::Json,
            compression: Compression::None,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let mut events = core.subscribe();
    start.send(()).unwrap();
    for i in 0..7 {
        let event = timeout(Duration::from_secs(3), events.recv())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let state = core.state().await;
        match (i, event) {
            (0, Event::RelationshipAdd(_)) => {
                assert_eq!(state.relationships[&Snowflake(2)].kind, 3)
            }
            (1, Event::GuildMemberAdd(_)) => assert_eq!(
                state.members[&(Snowflake(10), Snowflake(2))].roles,
                vec![Snowflake(4)]
            ),
            (2, Event::GuildMemberUpdate(_)) => assert_eq!(
                state.members[&(Snowflake(10), Snowflake(2))]
                    .nick
                    .as_deref(),
                Some("new")
            ),
            (3, Event::GuildEmojisUpdate(_)) => {
                assert_eq!(state.emojis[&Snowflake(10)][0].id, Snowflake(40))
            }
            (4, Event::UserGuildSettingsUpdate(_)) => {
                assert_eq!(state.guild_settings[&Some(Snowflake(10))].muted, Some(true))
            }
            (5, Event::MessageAck(_)) => {
                assert_eq!(state.read_states[&Snowflake(20)].mention_count, Some(0))
            }
            (6, Event::ChannelPinsUpdate(_)) => assert_eq!(
                state.channels[&Snowflake(20)].last_pin_timestamp.as_deref(),
                Some("now")
            ),
            (_, event) => panic!("unexpected event: {event:?}"),
        }
        step.send(()).await.unwrap();
    }
    drop(core);
    task.abort();
}

#[tokio::test]
async fn message_create_reaches_subscriber() {
    let (core, tx, task) = setup().await;
    let mut events = core.subscribe();
    tx.send(()).unwrap();
    let event = timeout(Duration::from_secs(3), events.recv())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(
        matches!(event, Event::MessageCreate(m) if m.content == "hello" && m.channel_id == Snowflake(20))
    );
    drop(core);
    task.abort();
}

#[tokio::test]
async fn fatal_gateway_error_closes_current_and_late_subscribers() {
    use tokio_tungstenite::tungstenite::protocol::{CloseFrame, frame::coding::CloseCode};
    let l = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", l.local_addr().unwrap());
    let server_url = url.clone();
    let (tx, rx) = oneshot::channel();
    let server = tokio::spawn(async move {
        let mut ws = accept_async(l.accept().await.unwrap().0).await.unwrap();
        for payload in [json!({"op":10,"d":{"heartbeat_interval":10000}})] {
            ws.send(Message::Text(payload.to_string().into()))
                .await
                .unwrap();
        }
        ws.next().await.unwrap().unwrap();
        ws.send(Message::Text(json!({"op":0,"s":1,"t":"READY","d":{"user":{"id":"1","username":"synthetic"},"session_id":"session","resume_gateway_url":server_url}}).to_string().into())).await.unwrap();
        rx.await.unwrap();
        ws.send(Message::Close(Some(CloseFrame {
            code: CloseCode::Library(4004),
            reason: "bad token".into(),
        })))
        .await
        .unwrap();
    });
    let core = DiscordCore::login_with_urls_and_config(
        Token::new("synthetic"),
        "http://localhost:1",
        &url,
        GatewayConfig {
            encoding: Encoding::Json,
            compression: Compression::None,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let mut current = core.subscribe();
    tx.send(()).unwrap();
    assert!(matches!(
        timeout(Duration::from_secs(2), current.recv())
            .await
            .unwrap()
            .unwrap(),
        Err(dc_core::GatewayError::Unauthorized)
    ));
    assert!(matches!(
        timeout(Duration::from_millis(200), current.recv()).await,
        Ok(Err(tokio::sync::broadcast::error::RecvError::Closed))
    ));
    let mut late = core.subscribe();
    assert!(matches!(
        timeout(Duration::from_millis(200), late.recv()).await,
        Ok(Err(tokio::sync::broadcast::error::RecvError::Closed))
    ));
    server.await.unwrap();
}

#[tokio::test]
async fn typed_dispatch_updates_state_before_publication() {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let (tx, rx) = oneshot::channel();
    let task = tokio::spawn(async move {
        let mut ws = accept_async(listener.accept().await.unwrap().0)
            .await
            .unwrap();
        ws.send(Message::Text(
            json!({"op":10,"d":{"heartbeat_interval":10000}})
                .to_string()
                .into(),
        ))
        .await
        .unwrap();
        ws.next().await.unwrap().unwrap();
        ws.send(Message::Text(json!({"op":0,"s":1,"t":"READY","d":{"user":{"id":"1","username":"self"},"session_id":"s"}}).to_string().into())).await.unwrap();
        rx.await.unwrap();
        for (i,(name,data)) in [
            ("CHANNEL_CREATE",json!({"id":"22","type":1,"recipients":[{"id":"2","username":"peer"}]})),
            ("THREAD_CREATE",json!({"id":"23","type":11,"parent_id":"20"})),
            ("THREAD_UPDATE",json!({"id":"23","name":"new"})),
            ("MESSAGE_CREATE",serde_json::from_str(include_str!("../../types/tests/fixtures/message.json")).unwrap()),
            ("MESSAGE_REACTION_ADD",json!({"channel_id":"20","message_id":"30","user_id":"1","emoji":{"id":null,"name":"👍"},"type":0})),
            ("MESSAGE_REACTION_REMOVE",json!({"channel_id":"20","message_id":"30","user_id":"1","emoji":{"id":null,"name":"👍"},"type":0})),
            ("THREAD_DELETE",json!({"id":"23"})),
        ].into_iter().enumerate() {
            ws.send(Message::Text(json!({"op":0,"s":i+2,"t":name,"d":data}).to_string().into())).await.unwrap();
        }
        while let Some(Ok(_)) = ws.next().await {}
    });
    let core = DiscordCore::login_with_urls_and_config(
        Token::new("synthetic"),
        "http://localhost:1",
        &url,
        GatewayConfig {
            encoding: Encoding::Json,
            compression: Compression::None,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let mut events = core.subscribe();
    tx.send(()).unwrap();
    for _ in 0..7 {
        let event = timeout(Duration::from_secs(3), events.recv())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(!matches!(event, Event::Unknown { .. }));
    }
    let state = core.state().await;
    assert_eq!(
        state.private_channels[&Snowflake(22)].recipients[0].id,
        Snowflake(2)
    );
    assert!(state.threads.is_empty());
    assert!(state.messages[&Snowflake(30)].reactions.is_empty());
    drop(core);
    task.abort();
}
