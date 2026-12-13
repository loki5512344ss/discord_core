use crate::{GatewayError, etf};
use serde_json::Value;
use std::collections::VecDeque;

#[derive(Default)]
pub(crate) struct Documents {
    bytes: Vec<u8>,
    pub(crate) ready: VecDeque<Value>,
}

impl Documents {
    pub(crate) fn feed(&mut self, encoding: Encoding, bytes: &[u8]) -> Result<(), GatewayError> {
        self.bytes.extend_from_slice(bytes);
        let mut consumed = 0;
        while consumed < self.bytes.len() {
            let bytes = &self.bytes[consumed..];
            let parsed = match encoding {
                Encoding::Etf => etf::decode_prefix(bytes)?,
                Encoding::Json => {
                    let mut stream =
                        serde_json::Deserializer::from_slice(bytes).into_iter::<Value>();
                    match stream.next() {
                        Some(Ok(value)) => Some((value, stream.byte_offset())),
                        Some(Err(error)) if error.is_eof() => None,
                        Some(Err(_)) => return Err(GatewayError::Protocol),
                        None => {
                            consumed = self.bytes.len();
                            break;
                        }
                    }
                }
            };
            let Some((value, length)) = parsed else {
                break;
            };
            self.ready.push_back(value);
            consumed += length;
        }
        self.bytes.drain(..consumed);
        Ok(())
    }
}

/// Gateway wire encoding. ETF is sent in binary WebSocket messages.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Encoding {
    #[default]
    Etf,
    Json,
}

impl Encoding {
    /// Encode a Gateway value. Errors never include payload contents.
    pub fn encode(self, value: &Value) -> Result<Vec<u8>, GatewayError> {
        match self {
            Self::Etf => etf::encode(value),
            Self::Json => serde_json::to_vec(value).map_err(|_| GatewayError::Protocol),
        }
    }

    /// Decode one complete uncompressed Gateway message.
    /// ETF tuples become arrays, STRING_EXT becomes a byte array, NIL_EXT an empty array;
    /// binary strings must be UTF-8. Non-JSON terms and excessive nesting are rejected.
    pub fn decode(self, bytes: &[u8]) -> Result<Value, GatewayError> {
        match self {
            Self::Etf => etf::decode(bytes),
            Self::Json => serde_json::from_slice(bytes).map_err(|_| GatewayError::Protocol),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn documents_survive_every_split_and_preserve_complete_prefixes() {
        for encoding in [Encoding::Etf, Encoding::Json] {
            let first = json!({"op":0,"d":{"list":[true, null, "ƃ"],"number":u64::MAX}});
            let second = json!({"op":11});
            let a = encoding.encode(&first).unwrap();
            let b = encoding.encode(&second).unwrap();
            let bytes = [a.as_slice(), b.as_slice()].concat();
            for split in 0..=bytes.len() {
                let mut documents = Documents::default();
                documents.feed(encoding, &bytes[..split]).unwrap();
                documents.feed(encoding, &bytes[split..]).unwrap();
                assert_eq!(documents.ready, [first.clone(), second.clone()]);
                assert!(documents.bytes.is_empty());
            }
            let mut documents = Documents::default();
            for byte in bytes {
                documents.feed(encoding, &[byte]).unwrap();
            }
            assert_eq!(documents.ready, [first, second]);
        }
    }

    #[test]
    fn invalid_stream_documents_are_rejected_without_waiting() {
        for (encoding, bytes) in [
            (Encoding::Etf, b"\x83\x52".as_slice()),
            (Encoding::Etf, b"\x83\x6e\x09\x00"),
            (Encoding::Etf, b"\x83\x6c\x00\x00\x00\x02\xff"),
            (Encoding::Etf, b"\x83\x74\x00\x00\x00\x02\xff"),
            (Encoding::Json, b"{\"op\":?}"),
        ] {
            assert!(matches!(
                Documents::default().feed(encoding, bytes),
                Err(GatewayError::Protocol)
            ));
        }
    }
}
