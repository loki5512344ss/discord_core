use dc_gateway::{Compression, Encoding, Event, Gateway, GatewayConfig, GatewayError, Token};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::io::Write;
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

struct ServerStream(zstd::stream::write::Encoder<'static, Vec<u8>>);
impl ServerStream {
    fn new() -> Self {
        Self(zstd::stream::write::Encoder::new(Vec::new(), 3).unwrap())
    }
    fn encode(&mut self, encoding: Encoding, values: &[Value]) -> Vec<u8> {
        for value in values {
            self.0.write_all(&encoding.encode(value).unwrap()).unwrap();
        }
        self.0.flush().unwrap(); // Flush a block, never finish the continuous frame.
        std::mem::take(self.0.get_mut())
    }
}

#[tokio::test]
async fn zstd_stream_identify_multiple_documents_and_fresh_stream_on_resume() {
    for encoding in [Encoding::Etf, Encoding::Json] {
        timeout(Duration::from_secs(5), async {
            let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).await.unwrap();
            let url = format!("ws://{}", listener.local_addr().unwrap());
            let server_url = url.clone();
            let server = tokio::spawn(async move {
                for resumed in [false, true] {
                    let mut ws = accept_hdr_async(listener.accept().await.unwrap().0,
                        move |request: &Request, response: Response| {
                            let e = if encoding == Encoding::Etf { "etf" } else { "json" };
                            assert_eq!(request.uri().query(), Some(format!("v=9&encoding={e}&compress=zstd-stream").as_str()));
                            Ok(response)
                        }).await.unwrap();
                    let mut stream = ServerStream::new();
                    let hello = stream.encode(encoding, &[json!({"op":10,"d":{"heartbeat_interval":41250}})]);
                    for chunk in hello.chunks(2) {
                        ws.send(Message::Binary(chunk.to_vec().into())).await.unwrap();
                    }
                    let auth = ws.next().await.unwrap().unwrap().into_data();
                    let auth = encoding.decode(&auth).unwrap();
                    assert_eq!(auth["op"], if resumed { 6 } else { 2 });
                    if resumed {
                        assert_eq!(auth["d"]["seq"], 2);
                        assert_eq!(auth["d"]["session_id"], "session");
                        let bytes = stream.encode(encoding, &[json!({"op":0,"s":3,"t":"RESUMED","d":{}})]);
                        ws.send(Message::Binary(bytes.into())).await.unwrap();
                    } else {
                        let bytes = stream.encode(encoding, &[
                            json!({"op":0,"s":1,"t":"READY","d":{"user":{"id":"1","username":"synthetic"},"session_id":"session","resume_gateway_url":server_url}}),
                            json!({"op":0,"s":2,"t":"SECOND","d":{"text":"contains version byte: ƃ"}}),
                            json!({"op":7}),
                            json!({"op":0,"s":999,"t":"STALE","d":{}}),
                        ]);
                        // Put the partial document into the same WS chunk, so the
                        // client buffers it before processing the reconnect opcode.
                        let partial = encoding.encode(&json!({"op":0,"t":"PARTIAL","d":{}})).unwrap();
                        stream.0.write_all(&partial[..partial.len() / 2]).unwrap();
                        stream.0.flush().unwrap();
                        let mut bytes = bytes;
                        bytes.extend(std::mem::take(stream.0.get_mut()));
                        ws.send(Message::Binary(bytes.into())).await.unwrap();
                    }
                }
            });
            let config = GatewayConfig { encoding, compression: Compression::ZstdStream, ..Default::default() };
            let mut gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config).await.unwrap();
            assert!(matches!(gateway.next_event().await.unwrap(), Event::Ready(_)));
            assert!(matches!(gateway.next_event().await.unwrap(), Event::Unknown { name, .. } if name == "SECOND"));
            assert!(matches!(gateway.next_event().await.unwrap(), Event::Unknown { name, .. } if name == "RESUMED"));
            server.await.unwrap();
        }).await.unwrap();
    }
}

#[tokio::test]
async fn corrupt_zstd_is_a_redacted_protocol_error() {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (first, _) = listener.accept().await.unwrap();
        let mut first = tokio_tungstenite::accept_async(first).await.unwrap();
        first
            .send(Message::Binary(b"invalid synthetic secret".to_vec().into()))
            .await
            .unwrap();
        let (second, _) = listener.accept().await.unwrap();
        let mut second = accept_hdr_async(second, |request: &Request, response: Response| {
            assert!(
                request
                    .uri()
                    .query()
                    .unwrap()
                    .contains("compress=zlib-stream")
            );
            Ok(response)
        })
        .await
        .unwrap();
        second
            .send(Message::Binary(
                b"invalid zlib synthetic secret".to_vec().into(),
            ))
            .await
            .unwrap();
    });
    let config = GatewayConfig {
        compression: Compression::ZstdStream,
        ..Default::default()
    };
    let mut gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config)
        .await
        .unwrap();
    let error = timeout(Duration::from_secs(2), gateway.next_event())
        .await
        .unwrap()
        .unwrap_err();
    assert!(matches!(error, GatewayError::Protocol));
    assert!(!format!("{error:?} {error}").contains("secret"));
    server.await.unwrap();
}

#[tokio::test]
async fn corrupt_zstd_reconnects_once_with_zlib_stream() {
    timeout(Duration::from_secs(5), async {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let server_url = url.clone();
        let server = tokio::spawn(async move {
            let (first, _) = listener.accept().await.unwrap();
            let mut first = accept_hdr_async(first, |request: &Request, response: Response| {
                assert!(request.uri().query().unwrap().contains("compress=zstd-stream"));
                Ok(response)
            })
            .await
            .unwrap();
            first
                .send(Message::Binary(b"corrupt zstd".to_vec().into()))
                .await
                .unwrap();

            let (second, _) = listener.accept().await.unwrap();
            let mut second = accept_hdr_async(second, |request: &Request, response: Response| {
                assert!(request.uri().query().unwrap().contains("compress=zlib-stream"));
                Ok(response)
            })
            .await
            .unwrap();
            let mut encoder = flate2::write::ZlibEncoder::new(
                Vec::new(),
                flate2::Compression::default(),
            );
            for payload in [
                json!({"op":10,"d":{"heartbeat_interval":41250}}),
                json!({"op":0,"s":1,"t":"READY","d":{"user":{"id":"1","username":"synthetic"},"session_id":"session","resume_gateway_url":server_url}}),
            ] {
                encoder
                    .write_all(&Encoding::Json.encode(&payload).unwrap())
                    .unwrap();
                encoder.flush().unwrap();
                second
                    .send(Message::Binary(
                        std::mem::take(encoder.get_mut()).into(),
                    ))
                    .await
                    .unwrap();
                if payload["op"] == 10 {
                    let identify = second.next().await.unwrap().unwrap().into_data();
                    let identify: Value = serde_json::from_slice(&identify).unwrap();
                    assert_eq!(identify["op"], 2);
                }
            }
        });
        let config = GatewayConfig {
            encoding: Encoding::Json,
            compression: Compression::ZstdStream,
            ..Default::default()
        };
        let mut gateway = Gateway::connect_with_url_and_config(Token::new("synthetic"), &url, config)
            .await
            .unwrap();
        assert!(matches!(gateway.next_event().await.unwrap(), Event::Ready(_)));
        server.await.unwrap();
    })
    .await
    .unwrap();
}
