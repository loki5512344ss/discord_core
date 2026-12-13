//! One raw zstd context for the lifetime of a WebSocket connection.
use zstd::stream::raw::{Decoder, InBuffer, Operation, OutBuffer};

pub(crate) struct ZstdStream {
    decoder: Decoder<'static>,
}

impl ZstdStream {
    pub(crate) fn new() -> Result<Self, crate::GatewayError> {
        Decoder::new()
            .map(|decoder| Self { decoder })
            .map_err(|_| crate::GatewayError::Protocol)
    }

    pub(crate) fn feed(&mut self, chunk: &[u8]) -> Result<Vec<u8>, crate::GatewayError> {
        let mut input = InBuffer::around(chunk);
        let mut output = Vec::new();
        loop {
            let mut buffer = [0_u8; 16 * 1024];
            let mut out = OutBuffer::around(&mut buffer[..]);
            self.decoder
                .run(&mut input, &mut out)
                .map_err(|_| crate::GatewayError::Protocol)?;
            let written = out.pos();
            output.extend_from_slice(&buffer[..written]);
            // A full output buffer may leave decoded bytes inside zstd even
            // when all input was consumed. Drain them using the same context.
            if input.pos() == input.src.len() && written < buffer.len() {
                break;
            }
        }
        Ok(output)
    }

    pub(crate) fn reset(&mut self) -> Result<(), crate::GatewayError> {
        self.decoder
            .reinit()
            .map_err(|_| crate::GatewayError::Protocol)
    }
}

/// One zlib context for the lifetime of a WebSocket connection.
pub(crate) struct ZlibStream {
    decoder: flate2::Decompress,
}

impl ZlibStream {
    pub(crate) fn new() -> Self {
        Self {
            decoder: flate2::Decompress::new(true),
        }
    }

    pub(crate) fn feed(&mut self, chunk: &[u8]) -> Result<Vec<u8>, crate::GatewayError> {
        use flate2::{FlushDecompress, Status};

        let mut input_offset = 0;
        let mut output = Vec::new();
        loop {
            let mut buffer = [0_u8; 16 * 1024];
            let input_before = self.decoder.total_in();
            let output_before = self.decoder.total_out();
            let status = self
                .decoder
                .decompress(&chunk[input_offset..], &mut buffer, FlushDecompress::Sync)
                .map_err(|_| crate::GatewayError::Protocol)?;
            let consumed = (self.decoder.total_in() - input_before) as usize;
            let written = (self.decoder.total_out() - output_before) as usize;
            input_offset += consumed;
            output.extend_from_slice(&buffer[..written]);

            // If the chunk is consumed and this call did not fill the output
            // buffer, the decoder has no pending output for this feed call.
            if input_offset == chunk.len() && written < buffer.len() {
                break;
            }
            if consumed == 0 && written == 0 {
                if status == Status::StreamEnd {
                    break;
                }
                return Err(crate::GatewayError::Protocol);
            }
        }
        Ok(output)
    }

    pub(crate) fn reset(&mut self) {
        self.decoder.reset(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn zlib_arbitrary_chunks_flush_reset_and_corruption() {
        let original = b"continuous zlib document".repeat(20_000);
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&original).unwrap();
        encoder.flush().unwrap();
        let compressed = std::mem::take(encoder.get_mut());
        for size in [1, 2, 7, compressed.len()] {
            let mut decoder = ZlibStream::new();
            let mut output = Vec::new();
            for chunk in compressed.chunks(size) {
                output.extend(decoder.feed(chunk).unwrap());
            }
            assert_eq!(output, original);
            assert!(decoder.feed(&[]).unwrap().is_empty());
            encoder.write_all(b"next message").unwrap();
            encoder.flush().unwrap();
            // A separate encoder keeps this test's continuation valid per decoder.
            decoder.reset();
            assert!(decoder.feed(b"invalid secret bytes").is_err());
            decoder.reset();
            assert_eq!(decoder.feed(&compressed).unwrap(), original);
        }
    }

    #[test]
    fn zlib_retains_dictionary_between_flushes() {
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        let mut decoder = ZlibStream::new();
        for text in [
            b"first message".as_slice(),
            b"second message",
            b"first message",
        ] {
            encoder.write_all(text).unwrap();
            encoder.flush().unwrap();
            assert_eq!(
                decoder.feed(&std::mem::take(encoder.get_mut())).unwrap(),
                text
            );
        }
    }

    #[test]
    fn zlib_accepts_output_that_exactly_fills_a_buffer() {
        let original = b"x".repeat(16 * 1024);
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&original).unwrap();
        encoder.flush().unwrap();
        let compressed = std::mem::take(encoder.get_mut());

        let mut decoder = ZlibStream::new();
        assert_eq!(decoder.feed(&compressed).unwrap(), original);
    }

    #[test]
    fn arbitrary_chunks_of_one_frame_produce_all_bytes() {
        let original = b"first document\x83second document\x83third document".repeat(20_000);
        let compressed = zstd::encode_all(original.as_slice(), 3).unwrap();
        for size in [1, 2, 7, compressed.len()] {
            let mut decoder = ZstdStream::new().unwrap();
            let mut output = Vec::new();
            assert!(decoder.feed(&[]).unwrap().is_empty());
            for chunk in compressed.chunks(size) {
                output.extend(decoder.feed(chunk).unwrap());
            }
            assert_eq!(output, original);
            assert!(decoder.feed(&[]).unwrap().is_empty());
        }
    }

    #[test]
    fn flush_delivers_output_before_frame_end_and_reset_discards_old_state() {
        let mut encoder = zstd::stream::write::Encoder::new(Vec::new(), 3).unwrap();
        let mut decoder = ZstdStream::new().unwrap();
        for text in [b"first message".as_slice(), b"second message"] {
            encoder.write_all(text).unwrap();
            encoder.flush().unwrap();
            assert_eq!(
                decoder.feed(&std::mem::take(encoder.get_mut())).unwrap(),
                text
            );
        }
        // Reset an unfinished frame, then accept the header of a new one.
        decoder.reset().unwrap();
        let fresh = zstd::encode_all(b"fresh connection".as_slice(), 3).unwrap();
        assert_eq!(decoder.feed(&fresh).unwrap(), b"fresh connection");
    }

    #[test]
    fn corrupt_stream_returns_protocol_error_and_can_be_reset() {
        let mut decoder = ZstdStream::new().unwrap();
        assert!(matches!(
            decoder.feed(b"invalid secret bytes"),
            Err(crate::GatewayError::Protocol)
        ));
        decoder.reset().unwrap();
        let fresh = zstd::encode_all(b"ok".as_slice(), 3).unwrap();
        assert_eq!(decoder.feed(&fresh).unwrap(), b"ok");
    }
}
