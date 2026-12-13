use dc_gateway::{Compression, Encoding, Gateway, GatewayConfig, Token};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::{
    net::TcpListener,
    time::{Duration, timeout},
};
use tokio_tungstenite::{accept_async, tungstenite::Message};

#[tokio::test]
async fn heartbeat_runs_without_polling_events() {
    let l = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", l.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let mut ws = accept_async(l.accept().await.unwrap().0).await.unwrap();
        ws.send(Message::Binary(
            Encoding::Etf
                .encode(&json!({"op":10,"d":{"heartbeat_interval":50}}))
                .unwrap()
                .into(),
        ))
        .await
        .unwrap();
        let identify = ws.next().await.unwrap().unwrap();
        assert_eq!(
            Encoding::Etf.decode(&identify.into_data()).unwrap()["op"],
            2
        );
        let heartbeat = ws.next().await.unwrap().unwrap();
        assert_eq!(
            Encoding::Etf.decode(&heartbeat.into_data()).unwrap(),
            json!({"op":1,"d":null})
        );
    });
    let config = GatewayConfig {
        compression: Compression::None,
        ..Default::default()
    };
    let gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config)
        .await
        .unwrap();
    timeout(Duration::from_secs(3), server)
        .await
        .unwrap()
        .unwrap();
    drop(gateway);
}
