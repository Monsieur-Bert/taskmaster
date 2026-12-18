//! Requêtes : chaque méthode du catalogue (§5.2.2), dans les deux sens, et
//! les lignes que le daemon doit refuser.

mod common;

use common::{line, request_error};
use serde_json::error::Category;
use taskmaster_ipc::{Method, Name, Request, Stream, TailParams, decode_line, encode_line};

/// Vérifie l'encodage exact, puis que le décodage redonne la même valeur.
fn assert_wire(request: Request, json: &str) {
    assert_eq!(encode_line(&request).unwrap(), line(json), "encodage");
    assert_eq!(
        decode_line::<Request>(&line(json)).unwrap(),
        request,
        "décodage"
    );
}

fn nginx() -> Option<Name> {
    Some(Name::new("nginx"))
}

// --- Encodage et décodage de chaque méthode -------------------------------

#[test]
fn status_all_has_null_params() {
    assert_wire(
        Request::new(Method::Status(None), 1),
        r#"{"jsonrpc":"2.0","method":"status","params":null,"id":1}"#,
    );
}

#[test]
fn methods_with_optional_name() {
    let cases = [
        (Method::Status(nginx()), "status"),
        (Method::Start(nginx()), "start"),
        (Method::Stop(nginx()), "stop"),
        (Method::Restart(nginx()), "restart"),
    ];
    for (method, wire) in cases {
        assert_wire(
            Request::new(method, 7),
            &format!(r#"{{"jsonrpc":"2.0","method":"{wire}","params":{{"name":"nginx"}},"id":7}}"#),
        );
    }
}

#[test]
fn methods_with_optional_name_targeting_all() {
    for (method, wire) in [
        (Method::Start(None), "start"),
        (Method::Stop(None), "stop"),
        (Method::Restart(None), "restart"),
    ] {
        assert_wire(
            Request::new(method, 3),
            &format!(r#"{{"jsonrpc":"2.0","method":"{wire}","params":null,"id":3}}"#),
        );
    }
}

#[test]
fn methods_without_params_omit_params() {
    for (method, wire) in [
        (Method::Reread, "reread"),
        (Method::Update, "update"),
        (Method::Shutdown, "shutdown"),
    ] {
        assert_wire(
            Request::new(method, 4),
            &format!(r#"{{"jsonrpc":"2.0","method":"{wire}","id":4}}"#),
        );
    }
}

#[test]
fn tail_with_defaults() {
    assert_wire(
        Request::new(
            Method::Tail(TailParams::new(Name::new("nginx"), None, None)),
            5,
        ),
        r#"{"jsonrpc":"2.0","method":"tail","params":{"name":"nginx","stream":"stdout","lines":10},"id":5}"#,
    );
}

#[test]
fn tail_with_every_param() {
    let params = TailParams::new(Name::new("nginx"), Some(Stream::Stderr), Some(42));
    assert_wire(
        Request::new(Method::Tail(params), 6),
        r#"{"jsonrpc":"2.0","method":"tail","params":{"name":"nginx","stream":"stderr","lines":42},"id":6}"#,
    );
}

// --- Tolérances au décodage -----------------------------------------------

#[test]
fn optional_name_accepts_missing_params() {
    let req: Request = decode_line(r#"{"jsonrpc":"2.0","method":"status","id":1}"#).unwrap();
    assert_eq!(req.method(), &Method::Status(None));
}

#[test]
fn no_param_methods_accept_null_params() {
    let req: Request =
        decode_line(r#"{"jsonrpc":"2.0","method":"reread","params":null,"id":1}"#).unwrap();
    assert_eq!(req.method(), &Method::Reread);
}

#[test]
fn tail_applies_each_default_independently() {
    let req: Request =
        decode_line(r#"{"jsonrpc":"2.0","method":"tail","params":{"name":"a","lines":3},"id":1}"#)
            .unwrap();
    let Method::Tail(params) = req.method() else {
        panic!("tail attendu")
    };
    assert_eq!((params.stream(), params.lines()), (Stream::Stdout, 3));

    let req: Request = decode_line(
        r#"{"jsonrpc":"2.0","method":"tail","params":{"name":"a","stream":"stderr"},"id":1}"#,
    )
    .unwrap();
    let Method::Tail(params) = req.method() else {
        panic!("tail attendu")
    };
    assert_eq!(
        (params.stream(), params.lines()),
        (Stream::Stderr, TailParams::DEFAULT_LINES)
    );
}

#[test]
fn field_order_does_not_matter() {
    let req: Request =
        decode_line(r#"{"id":9,"params":{"name":"x"},"method":"stop","jsonrpc":"2.0"}"#).unwrap();
    assert_eq!(req, Request::new(Method::Stop(Some(Name::new("x"))), 9));
}

#[test]
fn accessors_expose_content() {
    let req = Request::new(Method::Stop(nginx()), 12);
    assert_eq!(req.id(), 12);
    match req.method() {
        Method::Stop(Some(name)) => assert_eq!(name.as_str(), "nginx"),
        other => panic!("inattendu : {other:?}"),
    }
}

#[test]
fn utf8_and_escaped_names_survive() {
    for name in ["café", "a\"b", "back\\slash", "ligne\nsuivante", "🚀"] {
        let req = Request::new(Method::Status(Some(Name::new(name))), 1);
        let encoded = encode_line(&req).unwrap();
        assert_eq!(decode_line::<Request>(&encoded).unwrap(), req, "{name:?}");
    }
}

#[test]
fn id_extremes() {
    for id in [0, u64::MAX] {
        let req = Request::new(Method::Reread, id);
        assert_eq!(
            decode_line::<Request>(&encode_line(&req).unwrap())
                .unwrap()
                .id(),
            id
        );
    }
}

// --- Lignes refusées ------------------------------------------------------

#[test]
fn rejects_invalid_json_as_syntax() {
    assert_eq!(request_error("pas du json"), Category::Syntax);
    assert_eq!(
        request_error(r#"{"jsonrpc":"2.0","method":"status,"id":1}"#),
        Category::Syntax
    );
}

#[test]
fn rejects_truncated_line_as_eof() {
    assert_eq!(
        request_error(r#"{"jsonrpc":"2.0","method":"status","id":"#),
        Category::Eof
    );
    assert_eq!(request_error(""), Category::Eof);
}

#[test]
fn rejects_wrong_version() {
    for v in [r#""1.0""#, r#""2""#, "2.0", "null"] {
        let json = format!(r#"{{"jsonrpc":{v},"method":"status","params":null,"id":1}}"#);
        assert_eq!(request_error(&json), Category::Data, "{json}");
    }
    assert_eq!(
        request_error(r#"{"method":"status","params":null,"id":1}"#),
        Category::Data
    );
}

#[test]
fn rejects_unknown_or_badly_cased_method() {
    for m in ["foobar", "Status", "STOP", ""] {
        let json = format!(r#"{{"jsonrpc":"2.0","method":"{m}","id":1}}"#);
        assert_eq!(request_error(&json), Category::Data, "{json}");
    }
    assert_eq!(
        request_error(r#"{"jsonrpc":"2.0","method":1,"id":1}"#),
        Category::Data
    );
    assert_eq!(request_error(r#"{"jsonrpc":"2.0","id":1}"#), Category::Data);
}

#[test]
fn rejects_bad_or_missing_id() {
    for id in [r#""1""#, "-1", "1.5", "null"] {
        let json = format!(r#"{{"jsonrpc":"2.0","method":"reread","id":{id}}}"#);
        assert_eq!(request_error(&json), Category::Data, "{json}");
    }
    // Pas de notification (§5.1) : l'id est obligatoire.
    assert_eq!(
        request_error(r#"{"jsonrpc":"2.0","method":"reread"}"#),
        Category::Data
    );
}

#[test]
fn rejects_batch() {
    assert_eq!(
        request_error(r#"[{"jsonrpc":"2.0","method":"reread","id":1}]"#),
        Category::Data
    );
}

#[test]
fn rejects_two_messages_on_one_line() {
    let two =
        r#"{"jsonrpc":"2.0","method":"reread","id":1}{"jsonrpc":"2.0","method":"reread","id":2}"#;
    assert_eq!(request_error(two), Category::Syntax);
}

#[test]
fn rejects_bad_params() {
    let cases = [
        r#"{"jsonrpc":"2.0","method":"stop","params":{},"id":1}"#,
        r#"{"jsonrpc":"2.0","method":"stop","params":{"name":42},"id":1}"#,
        r#"{"jsonrpc":"2.0","method":"stop","params":"nginx","id":1}"#,
        r#"{"jsonrpc":"2.0","method":"reread","params":{"name":"x"},"id":1}"#,
        r#"{"jsonrpc":"2.0","method":"tail","id":1}"#,
        r#"{"jsonrpc":"2.0","method":"tail","params":null,"id":1}"#,
        r#"{"jsonrpc":"2.0","method":"tail","params":{"stream":"stderr"},"id":1}"#,
        r#"{"jsonrpc":"2.0","method":"tail","params":{"name":"x","stream":"stdin"},"id":1}"#,
        r#"{"jsonrpc":"2.0","method":"tail","params":{"name":"x","lines":-1},"id":1}"#,
    ];
    for json in cases {
        assert_eq!(request_error(json), Category::Data, "{json}");
    }
}

// --- Comportements à trancher ---------------------------------------------
// Ces tests figent le comportement ACTUEL. S'il change, c'est une décision
// de contrat : mets à jour le SDD et le test ensemble.

#[test]
fn current_behaviour_unknown_fields_are_ignored() {
    let req: Request = decode_line(
        r#"{"jsonrpc":"2.0","method":"stop","params":{"name":"x","extra":1},"id":1,"other":2}"#,
    )
    .unwrap();
    assert_eq!(req, Request::new(Method::Stop(Some(Name::new("x"))), 1));
}

#[test]
fn current_behaviour_positional_params_are_accepted() {
    // §5.1 dit « jamais par position », mais serde accepte un tableau pour une struct.
    let req: Request =
        decode_line(r#"{"jsonrpc":"2.0","method":"stop","params":["x"],"id":1}"#).unwrap();
    assert_eq!(req, Request::new(Method::Stop(Some(Name::new("x"))), 1));
}
