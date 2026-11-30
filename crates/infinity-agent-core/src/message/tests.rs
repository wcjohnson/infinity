use super::InfinityMessage;

// Exact existing JSON shapes, including omitted and present optional fields.
const MESSAGES: &[&str] = &[
    r#"{"kind":"user","content":{"type":"text","text":"hi"}}"#,
    r#"{"kind":"user","content":{"type":"image","data":{"type":"url","value":"https://example.com/image"}}}"#,
    r#"{"kind":"user","content":{"type":"image","data":{"type":"base64","value":"aGk="},"media_type":"png"}}"#,
    r#"{"kind":"user","content":{"type":"toolresult","id":"call","call_id":"provider","content":[{"type":"text","text":"ok"},{"type":"image","data":{"type":"url","value":"https://example.com/image"},"media_type":"jpeg"}]}}"#,
    r#"{"kind":"assistant","content":{"text":"hello"}}"#,
    r#"{"kind":"assistant","content":{"id":"call","function":{"name":"tool","arguments":null}}}"#,
    r#"{"kind":"assistant","content":{"id":null,"content":[{"type":"text","content":{"text":"thinking"}},{"type":"text","content":{"text":"signed","signature":"sig"}},{"type":"encrypted","content":"encrypted"},{"type":"redacted","content":{"data":"redacted"}},{"type":"summary","content":"summary"}]}}"#,
    r#"{"kind":"assistant","content":{"id":"reasoning","content":[]}}"#,
    r#"{"kind":"tool_call","call":{"id":"call","function":{"name":"tool","arguments":{"a":[null,true,-1,18446744073709551615,1.5,{"nested":"value"}]}}}}"#,
    r#"{"kind":"tool_call","call":{"id":"call","call_id":"provider","function":{"name":"tool","arguments":[]}},"display_as":"Running tool"}"#,
    r#"{"kind":"tool_result","result":{"id":"call","content":[]}}"#,
    r#"{"kind":"tool_result","result":{"id":"call","call_id":"provider","content":[{"type":"text","text":"ok"}]},"display_segments":[]}"#,
    r#"{"kind":"tool_result","result":{"id":"call","content":[{"type":"image","data":{"type":"base64","value":"aGk="}}]},"display_segments":[{"type":"text","content":"ok"},{"type":"diff","content":{"path":"file.rs","patch":"+new"}},{"type":"image","content":{"data":"aGk=","mediaType":"image/png"}}]}"#,
    r#"{"kind":"subscription_event","result":{"id":"call","content":[{"type":"text","text":"event"}]},"tool_call_id":"subscription"}"#,
    r#"{"kind":"subscription_event","result":{"id":"call","call_id":"provider","content":[]},"tool_call_id":"subscription","child_thread_id":"child","invocation":{"id":"receive","function":{"name":"receive_event__injected","arguments":{"event":"payload"}}}}"#,
];

#[test]
fn json_encoding_preserves_existing_shapes() {
    for json in MESSAGES {
        let message: InfinityMessage =
            serde_json::from_str(json).expect("deserialize existing JSON message");
        assert_eq!(
            serde_json::to_string(&message).expect("serialize JSON message"),
            *json
        );
    }
}

#[test]
fn postcard_round_trips_all_message_payloads() {
    for json in MESSAGES {
        let message: InfinityMessage =
            serde_json::from_str(json).expect("deserialize JSON fixture");
        let bytes = postcard::to_stdvec(&message).expect("serialize Postcard message");
        let decoded: InfinityMessage =
            postcard::from_bytes(&bytes).expect("deserialize Postcard message");
        assert_eq!(
            serde_json::to_string(&decoded).expect("serialize decoded message as JSON"),
            *json
        );
        assert_eq!(decoded.into_messages(), message.into_messages());
    }
}

#[test]
fn postcard_encodes_typed_discriminants_and_payloads() {
    let message: InfinityMessage =
        serde_json::from_str(MESSAGES[0]).expect("deserialize text message");
    assert_eq!(
        postcard::to_stdvec(&message).expect("serialize text message"),
        [0, 0, 2, b'h', b'i']
    );
}

#[test]
fn postcard_rejects_truncated_payloads_and_unknown_variants() {
    for json in MESSAGES {
        let message: InfinityMessage =
            serde_json::from_str(json).expect("deserialize JSON fixture");
        let bytes = postcard::to_stdvec(&message).expect("serialize Postcard message");
        assert!(postcard::from_bytes::<InfinityMessage>(&bytes[..bytes.len() - 1]).is_err());
    }
    assert!(postcard::from_bytes::<InfinityMessage>(&[5]).is_err());
}
