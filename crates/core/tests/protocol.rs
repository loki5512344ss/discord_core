use dc_core::{DiscordCore, Encoding, GatewayConfig, GatewayVersion, Token};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::{
    net::TcpListener,
    time::{Duration, timeout},
};
use tokio_tungstenite::{
    accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Request, Response},
    },
};

#[tokio::test]
async fn facade_defaults_to_etf_v9_and_can_select_json_v10() {
    for (config, query) in [
        (GatewayConfig::default(), "v=9&encoding=etf"),
        (
            GatewayConfig {
                version: GatewayVersion::V10,
                encoding: Encoding::Json,
                ..Default::default()
            },
            "v=10&encoding=json",
        ),
    ] {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
            .await
            .unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let mut ws = accept_hdr_async(
                listener.accept().await.unwrap().0,
                move |request: &Request, response: Response| {
                    assert_eq!(request.uri().query(), Some(query));
                    Ok(response)
                },
            )
            .await
            .unwrap();
            for payload in [
                json!({"op":10,"d":{"heartbeat_interval":41250}}),
                json!({"op":1}),
            ] {
                let bytes = config.encoding.encode(&payload).unwrap();
                let frame = match config.encoding {
                    Encoding::Etf => Message::Binary(bytes.into()),
                    Encoding::Json => Message::Text(String::from_utf8(bytes).unwrap().into()),
                };
                ws.send(frame).await.unwrap();
                let frame = ws.next().await.unwrap().unwrap();
                assert_eq!(frame.is_binary(), config.encoding == Encoding::Etf);
                let value = config.encoding.decode(&frame.into_data()).unwrap();
                if payload["op"] == 10 {
                    assert_eq!(value["op"], 2);
                } else {
                    assert_eq!(value, json!({"op":1,"d":null}));
                }
            }
            let ready = json!({"op":0,"s":1,"t":"READY","d":{"session_id":"s","user":{"id":"1","username":"synthetic"}}});
            let bytes = config.encoding.encode(&ready).unwrap();
            ws.send(match config.encoding {
                Encoding::Etf => Message::Binary(bytes.into()),
                Encoding::Json => Message::Text(String::from_utf8(bytes).unwrap().into()),
            })
            .await
            .unwrap();
            while let Some(Ok(_)) = ws.next().await {}
        });
        let core = timeout(Duration::from_secs(3), async {
            if config == GatewayConfig::default() {
                DiscordCore::login_with_urls(Token::new("synthetic"), "http://localhost:1", &url)
                    .await
            } else {
                DiscordCore::login_with_urls_and_config(
                    Token::new("synthetic"),
                    "http://localhost:1",
                    &url,
                    config,
                )
                .await
            }
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!(core.state().await.user.unwrap().username, "synthetic");
        drop(core);
        server.abort();
    }
}
