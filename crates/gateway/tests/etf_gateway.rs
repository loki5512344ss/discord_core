use dc_gateway::{
    Compression, Encoding, Event, Gateway, GatewayConfig, GatewayError, GatewayVersion, Token,
};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::{
    net::{TcpListener, TcpStream},
    time::{Duration, timeout},
};
use tokio_tungstenite::{
    WebSocketStream, accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Request, Response},
    },
};

type Socket = WebSocketStream<TcpStream>;

async fn accept(listener: &TcpListener, query: &'static str) -> Socket {
    accept_hdr_async(
        listener.accept().await.unwrap().0,
        move |request: &Request, response: Response| {
            assert_eq!(request.uri().query(), Some(query));
            Ok(response)
        },
    )
    .await
    .unwrap()
}

async fn send(ws: &mut Socket, value: Value) {
    ws.send(Message::Binary(
        Encoding::Etf.encode(&value).unwrap().into(),
    ))
    .await
    .unwrap();
}

async fn recv(ws: &mut Socket) -> Value {
    let message = timeout(Duration::from_secs(3), ws.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let Message::Binary(bytes) = message else {
        panic!("ETF must use a binary WebSocket message");
    };
    assert_eq!(bytes[0], 131);
    Encoding::Etf.decode(&bytes).unwrap()
}

#[tokio::test]
async fn default_v9_etf_hello_identify_heartbeat_and_resume() {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let resume = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!(
        "ws://{}?v=10&encoding=json&compress=old",
        listener.local_addr().unwrap()
    );
    let resume_url = format!("ws://{}?v=10&encoding=json", resume.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let mut ws = accept(&listener, "v=9&encoding=etf").await;
        // Hand-authored ETF HELLO, independent of the production encoder.
        ws.send(Message::Binary(
            vec![
                131, 116, 0, 0, 0, 2, 119, 2, 111, 112, 97, 10, 119, 1, 100, 116, 0, 0, 0, 1, 119,
                18, 104, 101, 97, 114, 116, 98, 101, 97, 116, 95, 105, 110, 116, 101, 114, 118, 97,
                108, 98, 0, 0, 161, 34,
            ]
            .into(),
        ))
        .await
        .unwrap();
        let identify = recv(&mut ws).await;
        assert_eq!(identify["op"], 2);
        assert_eq!(identify["d"]["token"], "synthetic");
        assert_eq!(identify["d"]["compress"], false);
        send(&mut ws, json!({"op":1})).await;
        assert_eq!(recv(&mut ws).await, json!({"op":1,"d":null}));
        send(&mut ws, json!({"op":11})).await;
        send(&mut ws, json!({"op":0,"s":4294967296_u64,"t":"READY","d":{"user":{"id":"1","username":"synthetic"},"session_id":"session","resume_gateway_url":resume_url}})).await;
        send(&mut ws, json!({"op":1})).await;
        assert_eq!(recv(&mut ws).await, json!({"op":1,"d":4294967296_u64}));
        send(&mut ws, json!({"op":11})).await;
        send(&mut ws, json!({"op":7})).await;
        drop(ws);
        let mut ws = accept(&resume, "v=9&encoding=etf").await;
        send(&mut ws, json!({"op":10,"d":{"heartbeat_interval":41250}})).await;
        assert_eq!(
            recv(&mut ws).await,
            json!({"op":6,"d":{"token":"synthetic","session_id":"session","seq":4294967296_u64}})
        );
        send(
            &mut ws,
            json!({"op":0,"s":4294967297_u64,"t":"RESUMED","d":{}}),
        )
        .await;
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config)
        .await
        .unwrap();
    timeout(Duration::from_secs(5), async {
        assert!(matches!(gateway.next_event().await.unwrap(), Event::Ready(_)));
        assert!(matches!(gateway.next_event().await.unwrap(), Event::Unknown { name, .. } if name == "RESUMED"));
        server.await.unwrap();
    }).await.unwrap();
}

#[tokio::test]
async fn selected_v10_etf_survives_resume() {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server_url = url.clone();
    let server = tokio::spawn(async move {
        let mut ws = accept(&listener, "v=10&encoding=etf").await;
        send(&mut ws, json!({"op":10,"d":{"heartbeat_interval":41250}})).await;
        assert_eq!(recv(&mut ws).await["op"], 2);
        send(&mut ws, json!({"op":0,"s":1,"t":"READY","d":{"user":{"id":"1","username":"synthetic"},"session_id":"s","resume_gateway_url":server_url}})).await;
        send(&mut ws, json!({"op":7})).await;
        drop(ws);
        let mut ws = accept(&listener, "v=10&encoding=etf").await;
        send(&mut ws, json!({"op":10,"d":{"heartbeat_interval":41250}})).await;
        assert_eq!(recv(&mut ws).await["op"], 6);
        send(&mut ws, json!({"op":0,"s":2,"t":"RESUMED","d":{}})).await;
    });
    let config = GatewayConfig {
        version: GatewayVersion::V10,
        compression: Compression::None,
        ..Default::default()
    };
    let mut gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config)
        .await
        .unwrap();
    timeout(Duration::from_secs(5), async {
        gateway.next_event().await.unwrap();
        gateway.next_event().await.unwrap();
        server.await.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn malformed_etf_is_a_terminal_protocol_error() {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let mut ws = accept(&listener, "v=9&encoding=etf").await;
        ws.send(Message::Binary(vec![131, 82].into()))
            .await
            .unwrap();
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let mut gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config)
        .await
        .unwrap();
    assert!(matches!(
        timeout(Duration::from_secs(2), gateway.next_event())
            .await
            .unwrap(),
        Err(GatewayError::Protocol)
    ));
    server.await.unwrap();
}
