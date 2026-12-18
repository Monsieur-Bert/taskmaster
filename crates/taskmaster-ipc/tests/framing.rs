//! Découpage en lignes (§5.2.1) : un message = une ligne, quoi qu'il contienne.

use taskmaster_ipc::{
    ErrorCode, ErrorObject, Method, Name, Payload, Request, Response, TailOutput, decode_line,
    encode_line,
};

fn assert_single_line(encoded: &str) {
    assert!(encoded.ends_with('\n'), "doit finir par \\n");
    assert_eq!(
        encoded.matches('\n').count(),
        1,
        "un seul \\n attendu : {encoded:?}"
    );
    assert!(!encoded.contains('\r'));
}

#[test]
fn newlines_inside_strings_are_escaped() {
    let out = TailOutput {
        lines: vec!["a\nb".into(), "c\r\nd".into(), "\n".into()],
    };
    let encoded = encode_line(&Response::success(Payload::Tail(out.clone()), 1)).unwrap();
    assert_single_line(&encoded);
    let back: Response = decode_line(&encoded).unwrap();
    assert_eq!(back, Response::success(Payload::Tail(out), 1));
}

#[test]
fn every_message_kind_is_single_line() {
    let encoded = [
        encode_line(&Request::new(Method::Status(None), 1)).unwrap(),
        encode_line(&Request::new(Method::Stop(Some(Name::new("x\ny"))), 1)).unwrap(),
        encode_line(&Response::failure(
            ErrorObject::from(ErrorCode::InternalError)
                .with_data(serde_json::json!({"trace": "l1\nl2"})),
            None,
        ))
        .unwrap(),
    ];
    for e in &encoded {
        assert_single_line(e);
    }
}

#[test]
fn decode_accepts_line_with_or_without_newline() {
    let json = r#"{"jsonrpc":"2.0","method":"reread","id":1}"#;
    let expected = Request::new(Method::Reread, 1);
    assert_eq!(decode_line::<Request>(json).unwrap(), expected);
    assert_eq!(
        decode_line::<Request>(&format!("{json}\n")).unwrap(),
        expected
    );
}

/// Simule ce que fait chaque extrémité : accumuler un flux et traiter les
/// lignes complètes une à une.
#[test]
fn stream_of_several_messages_splits_on_newline() {
    let sent = vec![
        Request::new(Method::Status(None), 1),
        Request::new(
            Method::Tail(taskmaster_ipc::TailParams::new(
                Name::new("a\nb"),
                None,
                None,
            )),
            2,
        ),
        Request::new(Method::Shutdown, 3),
    ];
    let stream: String = sent.iter().map(|r| encode_line(r).unwrap()).collect();

    let received: Vec<Request> = stream.lines().map(|l| decode_line(l).unwrap()).collect();
    assert_eq!(received, sent);
}
