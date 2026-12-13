use dc_gateway::{Compression, Encoding, GatewayConfig, GatewayError, GatewayVersion};

#[test]
fn default_config_negotiates_zstd_stream() {
    let config = GatewayConfig::default();
    assert_eq!(config.compression, Compression::ZstdStream);
    assert_eq!(
        config.url("wss://gateway.example/").unwrap(),
        "wss://gateway.example/?v=9&encoding=etf&compress=zstd-stream"
    );
}

#[test]
fn url_uses_selected_protocol_and_replaces_stale_query() {
    for (version, v) in [(GatewayVersion::V9, "9"), (GatewayVersion::V10, "10")] {
        for (encoding, e) in [(Encoding::Etf, "etf"), (Encoding::Json, "json")] {
            for (compression, suffix) in [
                (Compression::None, ""),
                (Compression::ZstdStream, "&compress=zstd-stream"),
                (Compression::ZlibStream, "&compress=zlib-stream"),
            ] {
                let config = GatewayConfig {
                    version,
                    encoding,
                    compression,
                    ..Default::default()
                };
                assert_eq!(
                    config
                        .url("ws://localhost/path?v=1&encoding=wrong&compress=wrong")
                        .unwrap(),
                    format!("ws://localhost/path?v={v}&encoding={e}{suffix}")
                );
            }
        }
    }
    for url in [
        "https://localhost",
        "ws://user:secret@localhost",
        "ws://localhost/#fragment",
        "invalid",
    ] {
        assert!(matches!(
            GatewayConfig::default().url(url),
            Err(GatewayError::InvalidUrl)
        ));
    }
}
