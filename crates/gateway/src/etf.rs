//! The JSON-compatible subset of ETF used by Gateway. No compression or distribution terms.
use crate::GatewayError;
use serde_json::{Map, Number, Value};

const MAX_DEPTH: usize = 128;
type Result<T> = std::result::Result<T, GatewayError>;

pub(crate) fn encode(value: &Value) -> Result<Vec<u8>> {
    let mut bytes = vec![131];
    write(value, &mut bytes, 0)?;
    Ok(bytes)
}

fn length(bytes: &mut Vec<u8>, len: usize) -> Result<()> {
    bytes.extend(
        u32::try_from(len)
            .map_err(|_| GatewayError::Protocol)?
            .to_be_bytes(),
    );
    Ok(())
}

fn binary(value: &str, bytes: &mut Vec<u8>) -> Result<()> {
    bytes.push(109);
    length(bytes, value.len())?;
    bytes.extend(value.as_bytes());
    Ok(())
}

fn write(value: &Value, bytes: &mut Vec<u8>, depth: usize) -> Result<()> {
    if depth > MAX_DEPTH {
        return Err(GatewayError::Protocol);
    }
    match value {
        Value::Null => bytes.extend([119, 3, b'n', b'i', b'l']),
        Value::Bool(value) => {
            let atom: &[u8] = if *value { b"true" } else { b"false" };
            bytes.extend([119, atom.len() as u8]);
            bytes.extend(atom);
        }
        Value::String(value) => binary(value, bytes)?,
        Value::Number(value) => {
            if let Some(n) = value.as_i64().and_then(|n| i32::try_from(n).ok()) {
                if let Ok(n) = u8::try_from(n) {
                    bytes.extend([97, n]);
                } else {
                    bytes.push(98);
                    bytes.extend(n.to_be_bytes());
                }
            } else if value.is_i64() || value.is_u64() {
                let (negative, magnitude) = if let Some(n) = value.as_i64() {
                    (n < 0, n.unsigned_abs())
                } else {
                    (false, value.as_u64().ok_or(GatewayError::Protocol)?)
                };
                let digits = magnitude.to_le_bytes();
                let count = digits.iter().rposition(|b| *b != 0).map_or(0, |n| n + 1);
                bytes.extend([110, count as u8, u8::from(negative)]);
                bytes.extend(&digits[..count]);
            } else {
                bytes.push(70);
                bytes.extend(value.as_f64().ok_or(GatewayError::Protocol)?.to_be_bytes());
            }
        }
        Value::Array(values) => {
            if !values.is_empty() {
                bytes.push(108);
                length(bytes, values.len())?;
                for value in values {
                    write(value, bytes, depth + 1)?;
                }
            }
            bytes.push(106);
        }
        Value::Object(values) => {
            bytes.push(116);
            length(bytes, values.len())?;
            for (key, value) in values {
                binary(key, bytes)?;
                write(value, bytes, depth + 1)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn decode(mut bytes: &[u8]) -> Result<Value> {
    if take(&mut bytes, 1).map_err(|_| GatewayError::Protocol)? != [131] {
        return Err(GatewayError::Protocol);
    }
    let value = read(&mut bytes, 0).map_err(|_| GatewayError::Protocol)?;
    if !bytes.is_empty() {
        return Err(GatewayError::Protocol);
    }
    Ok(value)
}

enum ParseError {
    Incomplete,
    Invalid,
}

impl From<GatewayError> for ParseError {
    fn from(_: GatewayError) -> Self {
        Self::Invalid
    }
}

/// Decode a prefix, retaining incomplete documents until more bytes arrive.
pub(crate) fn decode_prefix(bytes: &[u8]) -> Result<Option<(Value, usize)>> {
    let mut remaining = bytes;
    let parsed = (|| {
        if take(&mut remaining, 1)? != [131] {
            return Err(ParseError::Invalid);
        }
        read(&mut remaining, 0)
    })();
    match parsed {
        Ok(value) => Ok(Some((value, bytes.len() - remaining.len()))),
        Err(ParseError::Incomplete) => Ok(None),
        Err(ParseError::Invalid) => Err(GatewayError::Protocol),
    }
}

fn take<'a>(bytes: &mut &'a [u8], count: usize) -> std::result::Result<&'a [u8], ParseError> {
    if count > bytes.len() {
        return Err(ParseError::Incomplete);
    }
    let (head, tail) = bytes.split_at(count);
    *bytes = tail;
    Ok(head)
}

fn uint(bytes: &mut &[u8], count: usize) -> std::result::Result<usize, ParseError> {
    Ok(take(bytes, count)?
        .iter()
        .fold(0, |n, b| (n << 8) | usize::from(*b)))
}

fn read(bytes: &mut &[u8], depth: usize) -> std::result::Result<Value, ParseError> {
    if depth > MAX_DEPTH {
        return Err(ParseError::Invalid);
    }
    let tag = uint(bytes, 1)?;
    Ok(match tag {
        97 => Value::from(uint(bytes, 1)?),
        98 => Value::from(i32::from_be_bytes(
            take(bytes, 4)?
                .try_into()
                .map_err(|_| GatewayError::Protocol)?,
        )),
        70 => {
            let n = f64::from_be_bytes(
                take(bytes, 8)?
                    .try_into()
                    .map_err(|_| GatewayError::Protocol)?,
            );
            Value::Number(Number::from_f64(n).ok_or(GatewayError::Protocol)?)
        }
        100 | 118 | 119 | 109 | 107 => {
            let size = uint(
                bytes,
                match tag {
                    119 => 1,
                    109 => 4,
                    _ => 2,
                },
            )?;
            let raw = take(bytes, size)?;
            if tag == 107 {
                Value::Array(raw.iter().map(|b| Value::from(*b)).collect())
            } else {
                let text = if tag == 100 {
                    raw.iter().map(|b| char::from(*b)).collect()
                } else {
                    std::str::from_utf8(raw)
                        .map_err(|_| GatewayError::Protocol)?
                        .to_owned()
                };
                if tag == 109 {
                    Value::String(text)
                } else {
                    match text.as_str() {
                        "true" => Value::Bool(true),
                        "false" => Value::Bool(false),
                        "nil" | "null" => Value::Null,
                        _ => Value::String(text),
                    }
                }
            }
        }
        106 => Value::Array(Vec::new()),
        104 | 105 | 108 => {
            let count = uint(bytes, if tag == 104 { 1 } else { 4 })?;
            // Do not allocate from the declared count. Parse available children
            // so invalid tags are rejected even before the rest has arrived.
            let mut values = Vec::new();
            for _ in 0..count {
                values.push(read(bytes, depth + 1)?);
            }
            if tag == 108 && take(bytes, 1)? != [106] {
                return Err(ParseError::Invalid);
            }
            Value::Array(values)
        }
        116 => {
            let count = uint(bytes, 4)?;
            let mut values = Map::new();
            for _ in 0..count {
                let Value::String(key) = read(bytes, depth + 1)? else {
                    return Err(ParseError::Invalid);
                };
                let value = read(bytes, depth + 1)?;
                if values.insert(key, value).is_some() {
                    return Err(ParseError::Invalid);
                }
            }
            Value::Object(values)
        }
        110 | 111 => {
            let count = uint(bytes, if tag == 110 { 1 } else { 4 })?;
            let sign = uint(bytes, 1)?;
            if sign > 1 || count > 8 {
                return Err(ParseError::Invalid);
            }
            let mut digits = [0; 8];
            digits[..count].copy_from_slice(take(bytes, count)?);
            let magnitude = u64::from_le_bytes(digits);
            if sign == 0 {
                Value::from(magnitude)
            } else if magnitude == 1_u64 << 63 {
                Value::from(i64::MIN)
            } else {
                Value::from(-i64::try_from(magnitude).map_err(|_| GatewayError::Protocol)?)
            }
        }
        _ => return Err(ParseError::Invalid),
    })
}
