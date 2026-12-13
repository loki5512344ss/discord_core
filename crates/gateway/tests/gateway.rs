use dc_gateway::{
    Compression, Encoding, Event, Gateway, GatewayConfig, GatewayError, PresenceUpdate, Token,
};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::{
    net::{TcpListener, TcpStream},
    time::{Duration, timeout},
};
use tokio_tungstenite::{
    WebSocketStream, accept_async,
    tungstenite::{
        Message,
        protocol::{CloseFrame, frame::coding::CloseCode},
    },
};

type Socket = WebSocketStream<TcpStream>;
struct Capture(std::sync::Mutex<Vec<String>>);
static LOGS: Capture = Capture(std::sync::Mutex::new(Vec::new()));
impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, record: &log::Record<'_>) {
        self.0.lock().unwrap().push(record.args().to_string());
    }
    fn flush(&self) {}
}
async fn send(ws: &mut Socket, value: Value) {
    ws.send(Message::Binary(
        Encoding::Etf.encode(&value).unwrap().into(),
    ))
    .await
    .unwrap();
}
async fn recv(ws: &mut Socket) -> Value {
    loop {
        let msg = timeout(Duration::from_secs(3), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        if let Message::Binary(bytes) = msg {
            return Encoding::Etf.decode(&bytes).unwrap();
        }
    }
}
async fn listener() -> (TcpListener, String) {
    let l = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", l.local_addr().unwrap());
    (l, url)
}
async fn accept(l: &TcpListener) -> Socket {
    let mut ws = accept_async(l.accept().await.unwrap().0).await.unwrap();
    send(&mut ws, json!({"op":10,"d":{"heartbeat_interval":10000}})).await;
    ws
}
fn ready(url: &str) -> Value {
    json!({"op":0,"s":42,"t":"READY","d":{"v":10,"user":{"id":"1","username":"synthetic"},"session_id":"session","resume_gateway_url":url,"guilds":[],"private_channels":[]}})
}
async fn next(g: &mut Gateway) -> Result<Event, GatewayError> {
    timeout(Duration::from_secs(10), g.next_event())
        .await
        .unwrap()
}

#[tokio::test]
async fn identify_after_hello() {
    let (l, url) = listener().await;
    let server_url = url.clone();
    let server = tokio::spawn(async move {
        let mut ws = accept(&l).await;
        let identify = recv(&mut ws).await;
        assert_eq!(identify["op"], 2);
        assert_eq!(identify["d"]["token"], "synthetic-secret");
        assert_eq!(identify["d"]["compress"], false);
        assert_eq!(identify["d"]["capabilities"], 16381);
        assert_eq!(
            identify["d"]["presence"],
            json!({"status":"online","since":0,"activities":[],"afk":false})
        );
        let properties = &identify["d"]["properties"];
        assert_eq!(properties["os"], "linux");
        assert_eq!(properties["browser"], "Discord Client");
        assert_eq!(properties["design_id"], 4);
        assert!(properties["client_launch_id"].as_str().is_some());
        assert!(properties["client_heartbeat_session_id"].as_str().is_some());
        let keys: Vec<_> = properties.as_object().unwrap().keys().collect();
        let ordered = [
            "os",
            "browser",
            "release_channel",
            "client_version",
            "os_version",
            "os_arch",
            "app_arch",
            "system_locale",
            "design_id",
            "client_launch_id",
            "browser_user_agent",
            "browser_version",
            "runtime_environment",
            "client_build_number",
            "client_event_source",
            "launch_signature",
            "client_app_state",
        ];
        let positions: Vec<_> = ordered
            .iter()
            .map(|key| keys.iter().position(|actual| actual == key).unwrap())
            .collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
        send(&mut ws, ready(&server_url)).await;
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut g = Gateway::connect_with_url_and_config(Token::new("synthetic-secret"), &url, config)
        .await
        .unwrap();
    assert!(matches!(next(&mut g).await.unwrap(), Event::Ready(_)));
    assert!(!format!("{g:?}").contains("synthetic-secret"));
    server.await.unwrap();
}

#[tokio::test]
async fn identify_accepts_custom_presence_and_configurable_capabilities() {
    let (listener, url) = listener().await;
    let server_url = url.clone();
    let server = tokio::spawn(async move {
        let mut ws = accept(&listener).await;
        let identify = recv(&mut ws).await;
        assert_eq!(identify["d"]["capabilities"], 42);
        assert_eq!(
            identify["d"]["presence"],
            json!({
                "status":"idle",
                "since":1234,
                "activities":[{"name":"reading","type":0}],
                "afk":true
            })
        );
        send(&mut ws, ready(&server_url)).await;
    });
    let config = GatewayConfig {
        capabilities: 42,
        compression: Compression::None,
        presence: Some(PresenceUpdate {
            status: "idle".into(),
            since: 1234,
            activities: vec![json!({"name":"reading","type":0})],
            afk: true,
        }),
        ..Default::default()
    };
    let mut gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config)
        .await
        .unwrap();
    assert!(matches!(next(&mut gateway).await.unwrap(), Event::Ready(_)));
    server.await.unwrap();
}

#[tokio::test]
async fn identify_serializes_absent_presence_as_null() {
    let (listener, url) = listener().await;
    let server_url = url.clone();
    let server = tokio::spawn(async move {
        let mut ws = accept(&listener).await;
        let identify = recv(&mut ws).await;
        assert!(identify["d"]["capabilities"].is_u64());
        assert!(identify["d"]["presence"].is_null());
        send(&mut ws, ready(&server_url)).await;
    });
    let config = GatewayConfig {
        presence: None,
        compression: Compression::None,
        ..Default::default()
    };
    let mut gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config)
        .await
        .unwrap();
    assert!(matches!(next(&mut gateway).await.unwrap(), Event::Ready(_)));
    server.await.unwrap();
}

#[tokio::test]
async fn resumes_after_disconnect() {
    log::set_logger(&LOGS).unwrap();
    log::set_max_level(log::LevelFilter::Trace);
    log::info!("capture-active");
    let (l, url) = listener().await;
    let (resume_listener, resume_url) = listener().await;
    let server = tokio::spawn(async move {
        let mut ws = accept(&l).await;
        assert_eq!(recv(&mut ws).await["op"], 2);
        send(&mut ws, ready(&resume_url)).await;
        drop(ws);
        let mut ws = accept(&resume_listener).await;
        assert_eq!(
            recv(&mut ws).await,
            json!({"op":6,"d":{"token":"synthetic-secret","session_id":"session","seq":42}})
        );
        send(&mut ws, json!({"op":0,"s":43,"t":"RESUMED","d":{}})).await;
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut g = Gateway::connect_with_url_and_config(Token::new("synthetic-secret"), &url, config)
        .await
        .unwrap();
    next(&mut g).await.unwrap();
    assert!(
        matches!(next(&mut g).await.unwrap(), Event::Unknown { name, .. } if name == "RESUMED")
    );
    server.await.unwrap();
    let logs = LOGS.0.lock().unwrap().join("\n");
    assert!(logs.contains("capture-active"));
    let secret = "synthetic-secret";
    let hex: String = secret.bytes().map(|b| format!("{b:02x}")).collect();
    assert!(!logs.contains(secret), "plaintext credential leaked");
    assert!(!logs.to_lowercase().contains(&hex), "hex credential leaked");
}

#[tokio::test]
async fn transient_dial_failure_preserves_resume() {
    let (l, url) = listener().await;
    let unused = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let closed_address = unused.local_addr().unwrap();
    drop(unused);
    let server = tokio::spawn(async move {
        let mut ws = accept(&l).await;
        recv(&mut ws).await;
        send(&mut ws, ready(&format!("ws://{closed_address}"))).await;
        drop(ws);
        // The unreachable resume host must fall back to the initial URL without losing session.
        let mut ws = accept(&l).await;
        let auth = recv(&mut ws).await;
        assert_eq!(auth["op"], 6);
        assert_eq!(auth["d"]["session_id"], "session");
        assert_eq!(auth["d"]["seq"], 42);
        send(&mut ws, json!({"op":0,"s":43,"t":"RESUMED","d":{}})).await;
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut g = Gateway::connect_with_url_and_config(Token::new("synthetic-secret"), &url, config)
        .await
        .unwrap();
    next(&mut g).await.unwrap();
    let result = next(&mut g).await;
    server.await.unwrap();
    assert!(result.is_ok());
}

#[tokio::test]
async fn reidentifies_on_invalid_session() {
    let (l, url) = listener().await;
    let server_url = url.clone();
    let server = tokio::spawn(async move {
        let mut ws = accept(&l).await;
        let first = recv(&mut ws).await;
        send(&mut ws, ready(&server_url)).await;
        send(&mut ws, json!({"op":7,"d":null})).await;
        drop(ws);
        let mut ws = accept(&l).await;
        assert_eq!(recv(&mut ws).await["op"], 6);
        send(&mut ws, json!({"op":9,"d":false})).await;
        drop(ws);
        let mut ws = accept(&l).await;
        let identify = recv(&mut ws).await;
        assert_eq!(identify["op"], 2);
        assert_ne!(
            identify["d"]["properties"]["client_heartbeat_session_id"],
            first["d"]["properties"]["client_heartbeat_session_id"]
        );
        send(&mut ws, ready(&server_url)).await;
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut g = Gateway::connect_with_url_and_config(Token::new("synthetic-secret"), &url, config)
        .await
        .unwrap();
    next(&mut g).await.unwrap();
    assert!(matches!(next(&mut g).await.unwrap(), Event::Ready(_)));
    server.await.unwrap();
}

#[tokio::test]
async fn close_4004_is_fatal() {
    let (l, url) = listener().await;
    let server = tokio::spawn(async move {
        let mut ws = accept(&l).await;
        recv(&mut ws).await;
        ws.send(Message::Close(Some(CloseFrame {
            code: CloseCode::Library(4004),
            reason: "synthetic-secret".into(),
        })))
        .await
        .unwrap();
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut g = Gateway::connect_with_url_and_config(Token::new("synthetic-secret"), &url, config)
        .await
        .unwrap();
    assert!(matches!(
        next(&mut g).await,
        Err(GatewayError::Unauthorized)
    ));
    assert!(matches!(
        next(&mut g).await,
        Err(GatewayError::Unauthorized)
    ));
    server.await.unwrap();
}

#[tokio::test]
async fn unknown_event_is_not_error() {
    let (l, url) = listener().await;
    let server = tokio::spawn(async move {
        let mut ws = accept(&l).await;
        recv(&mut ws).await;
        send(&mut ws, json!({"op":222,"d":{"future":true}})).await;
        send(
            &mut ws,
            json!({"op":0,"s":1,"t":"FUTURE_EVENT","d":{"x":1},"future":true}),
        )
        .await;
        send(
            &mut ws,
            json!({"op":0,"s":2,"t":"MESSAGE_UPDATE","d":{"id":"30","channel_id":"20","future":1}}),
        )
        .await;
        send(
            &mut ws,
            json!({"op":0,"s":3,"t":"MESSAGE_DELETE","d":{"id":"30","channel_id":"20"}}),
        )
        .await;
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut g = Gateway::connect_with_url_and_config(Token::new("synthetic-secret"), &url, config)
        .await
        .unwrap();
    assert!(
        matches!(next(&mut g).await.unwrap(), Event::Unknown { name, data } if name == "FUTURE_EVENT" && data["x"] == 1)
    );
    assert!(matches!(next(&mut g).await.unwrap(), Event::MessageUpdate(m) if m.content.is_none()));
    assert!(matches!(
        next(&mut g).await.unwrap(),
        Event::MessageDelete(_)
    ));
    server.await.unwrap();
}

#[tokio::test]
async fn heartbeats_track_sequence_and_ack() {
    let (l, url) = listener().await;
    let server_url = url.clone();
    let server = tokio::spawn(async move {
        let mut ws = accept_async(l.accept().await.unwrap().0).await.unwrap();
        send(&mut ws, json!({"op":10,"d":{"heartbeat_interval":100}})).await;
        assert_eq!(recv(&mut ws).await["op"], 2);
        send(&mut ws, ready(&server_url)).await;
        assert_eq!(recv(&mut ws).await, json!({"op":1,"d":42}));
        send(&mut ws, json!({"op":11})).await;
        send(&mut ws, json!({"op":1})).await;
        assert_eq!(recv(&mut ws).await, json!({"op":1,"d":42}));
        send(&mut ws, json!({"op":11})).await;
        send(&mut ws, json!({"op":0,"s":43,"t":"DONE","d":{}})).await;
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut g = Gateway::connect_with_url_and_config(Token::new("synthetic-secret"), &url, config)
        .await
        .unwrap();
    next(&mut g).await.unwrap();
    assert!(matches!(next(&mut g).await.unwrap(), Event::Unknown { name, .. } if name == "DONE"));
    server.await.unwrap();
}
