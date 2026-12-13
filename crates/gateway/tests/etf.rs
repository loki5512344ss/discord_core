use dc_gateway::{Encoding, GatewayError};
use serde_json::{Value, json};

#[test]
fn decodes_required_etf_tags_from_wire_fixtures() {
    let fixtures: Vec<(Vec<u8>, Value)> = vec![
        (vec![131, 97, 42], json!(42)),
        (vec![131, 98, 255, 255, 255, 254], json!(-2)),
        (vec![131, 100, 0, 2, 111, 107], json!("ok")),
        (vec![131, 119, 4, 116, 114, 117, 101], json!(true)),
        (vec![131, 118, 0, 5, 102, 97, 108, 115, 101], json!(false)),
        (vec![131, 119, 3, 110, 105, 108], Value::Null),
        (vec![131, 109, 0, 0, 0, 2, 104, 105], json!("hi")),
        (vec![131, 107, 0, 2, 0, 255], json!([0, 255])),
        (vec![131, 108, 0, 0, 0, 2, 97, 1, 97, 2, 106], json!([1, 2])),
        (vec![131, 106], json!([])),
        (
            vec![131, 116, 0, 0, 0, 1, 119, 2, 111, 112, 97, 10],
            json!({"op":10}),
        ),
        (vec![131, 104, 2, 97, 1, 97, 2], json!([1, 2])),
        (vec![131, 105, 0, 0, 0, 1, 97, 3], json!([3])),
        (vec![131, 70, 63, 248, 0, 0, 0, 0, 0, 0], json!(1.5)),
        (vec![131, 100, 0, 1, 233], json!("é")),
    ];
    for (bytes, expected) in fixtures {
        assert_eq!(Encoding::Etf.decode(&bytes).unwrap(), expected, "{bytes:?}");
    }
}

#[test]
fn encodes_canonical_gateway_values_and_roundtrips() {
    for (value, expected) in [
        (json!(42), vec![131, 97, 42]),
        (json!(-2), vec![131, 98, 255, 255, 255, 254]),
        (json!(null), vec![131, 119, 3, 110, 105, 108]),
        (json!(true), vec![131, 119, 4, 116, 114, 117, 101]),
        (json!("hi"), vec![131, 109, 0, 0, 0, 2, 104, 105]),
        (json!([]), vec![131, 106]),
        (json!([1]), vec![131, 108, 0, 0, 0, 1, 97, 1, 106]),
        (
            json!({"op":10}),
            vec![131, 116, 0, 0, 0, 1, 109, 0, 0, 0, 2, 111, 112, 97, 10],
        ),
        (json!(1.5), vec![131, 70, 63, 248, 0, 0, 0, 0, 0, 0]),
    ] {
        assert_eq!(Encoding::Etf.encode(&value).unwrap(), expected);
    }
    for value in [
        json!({"op":2,"d":{"token":"synthetic","properties":{"os":"linux"},"compress":false},"s":null}),
        json!([null, true, false, "Привет 🦀", [], {}, -256, 256, 1.5]),
        json!([
            i64::MIN,
            i64::MAX,
            u64::MAX,
            2147483648_u64,
            -2147483649_i64
        ]),
    ] {
        assert_eq!(
            Encoding::Etf
                .decode(&Encoding::Etf.encode(&value).unwrap())
                .unwrap(),
            value
        );
    }
}

#[test]
fn rejects_malformed_or_unrepresentable_etf_without_payload_in_error() {
    for bytes in [
        vec![],
        vec![130, 106],
        vec![131, 106, 106],
        vec![131, 68],
        vec![131, 82],
        vec![131, 109, 255, 255, 255, 255],
        vec![131, 108, 255, 255, 255, 255],
        vec![131, 116, 255, 255, 255, 255],
        vec![131, 105, 255, 255, 255, 255],
        vec![131, 109, 0, 0, 0, 1, 255],
        vec![131, 108, 0, 0, 0, 0, 97, 1],
        vec![131, 116, 0, 0, 0, 1, 97, 1, 97, 2],
        vec![131, 70, 127, 248, 0, 0, 0, 0, 0, 0],
    ] {
        assert!(matches!(
            Encoding::Etf.decode(&bytes),
            Err(GatewayError::Protocol)
        ));
    }
    let mut nested = vec![131];
    for _ in 0..200 {
        nested.extend([104, 1]);
    }
    nested.push(106);
    assert!(Encoding::Etf.decode(&nested).is_err());
    let mut value = json!(null);
    for _ in 0..200 {
        value = json!([value]);
    }
    assert!(Encoding::Etf.encode(&value).is_err());
}
