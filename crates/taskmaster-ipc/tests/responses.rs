//! Réponses : chaque forme de résultat, les erreurs, l'id null.

mod common;

use common::{line, response_error};
use serde_json::{error::Category, json};
use taskmaster_ipc::{
    ConfigDiff, Content, ErrorCode, ErrorObject, Payload, Process, Response, State, TailOutput,
    decode_line, encode_line,
};

fn assert_wire(response: Response, json: &str) {
    assert_eq!(encode_line(&response).unwrap(), line(json), "encodage");
    assert_eq!(
        decode_line::<Response>(&line(json)).unwrap(),
        response,
        "décodage"
    );
}

fn running(name: &str) -> Process {
    Process {
        name: name.into(),
        state: State::Running,
        pid: Some(4242),
        uptime: Some(128),
    }
}

// --- Succès ---------------------------------------------------------------

#[test]
fn process_list() {
    assert_wire(
        Response::success(Payload::Processes(vec![running("nginx")]), 1),
        r#"{"jsonrpc":"2.0","result":[{"name":"nginx","state":"running","pid":4242,"uptime":128}],"id":1}"#,
    );
}

#[test]
fn stopped_process_has_null_pid_and_uptime() {
    let p = Process {
        name: "nginx".into(),
        state: State::Stopped,
        pid: None,
        uptime: None,
    };
    assert_wire(
        Response::success(Payload::Processes(vec![p]), 2),
        r#"{"jsonrpc":"2.0","result":[{"name":"nginx","state":"stopped","pid":null,"uptime":null}],"id":2}"#,
    );
}

#[test]
fn empty_process_list() {
    assert_wire(
        Response::success(Payload::Processes(vec![]), 1),
        r#"{"jsonrpc":"2.0","result":[],"id":1}"#,
    );
}

#[test]
fn every_state_roundtrips() {
    let states = [
        (State::Stopped, "stopped"),
        (State::Starting, "starting"),
        (State::Running, "running"),
        (State::Backoff, "backoff"),
        (State::Stopping, "stopping"),
        (State::Exited, "exited"),
        (State::Fatal, "fatal"),
    ];
    for (state, wire) in states {
        let p = Process {
            name: "a".into(),
            state,
            pid: None,
            uptime: None,
        };
        assert_wire(
            Response::success(Payload::Processes(vec![p]), 1),
            &format!(
                r#"{{"jsonrpc":"2.0","result":[{{"name":"a","state":"{wire}","pid":null,"uptime":null}}],"id":1}}"#
            ),
        );
    }
}

#[test]
fn config_diff() {
    let diff = ConfigDiff {
        added: vec!["a".into()],
        changed: vec![],
        removed: vec!["b".into(), "c".into()],
    };
    assert_wire(
        Response::success(Payload::ConfigDiff(diff), 3),
        r#"{"jsonrpc":"2.0","result":{"added":["a"],"changed":[],"removed":["b","c"]},"id":3}"#,
    );
}

#[test]
fn tail_output() {
    let out = TailOutput {
        lines: vec!["first".into(), "second".into()],
    };
    assert_wire(
        Response::success(Payload::Tail(out), 4),
        r#"{"jsonrpc":"2.0","result":{"lines":["first","second"]},"id":4}"#,
    );
}

// --- Erreurs --------------------------------------------------------------

#[test]
fn failure_without_data_omits_data() {
    assert_wire(
        Response::failure(ErrorObject::from(ErrorCode::UnknownProgram), Some(3)),
        r#"{"jsonrpc":"2.0","error":{"code":-32001,"message":"unknown program"},"id":3}"#,
    );
}

#[test]
fn failure_with_data() {
    let error = ErrorObject::from(ErrorCode::UnknownProgram).with_data(json!({ "name": "foo" }));
    assert_wire(
        Response::failure(error, Some(3)),
        r#"{"jsonrpc":"2.0","error":{"code":-32001,"message":"unknown program","data":{"name":"foo"}},"id":3}"#,
    );
}

#[test]
fn failure_with_null_id() {
    assert_wire(
        Response::failure(ErrorObject::from(ErrorCode::ParseError), None),
        r#"{"jsonrpc":"2.0","error":{"code":-32700,"message":"parse error"},"id":null}"#,
    );
}

#[test]
fn received_unknown_code_is_kept_raw() {
    let resp: Response =
        decode_line(r#"{"jsonrpc":"2.0","error":{"code":-32099,"message":"future error"},"id":1}"#)
            .unwrap();
    let Content::Failure(error) = resp.content() else {
        panic!("erreur attendue")
    };
    assert_eq!(error.code(), -32099);
    assert_eq!(error.message(), "future error");
    assert!(error.kind().is_err());
}

#[test]
fn received_error_exposes_kind_and_data() {
    let resp: Response = decode_line(
        r#"{"jsonrpc":"2.0","error":{"code":-32001,"message":"unknown program","data":{"name":"foo"}},"id":5}"#,
    )
    .unwrap();
    assert_eq!(resp.id(), Some(5));
    match resp.into_content() {
        Content::Failure(error) => {
            assert_eq!(error.kind(), Ok(ErrorCode::UnknownProgram));
            assert_eq!(error.data(), Some(&json!({ "name": "foo" })));
        }
        other => panic!("inattendu : {other:?}"),
    }
}

// --- Lignes refusées ------------------------------------------------------

#[test]
fn rejects_response_without_result_or_error() {
    assert_eq!(
        response_error(r#"{"jsonrpc":"2.0","id":1}"#),
        Category::Data
    );
}

#[test]
fn rejects_malformed_responses() {
    let cases = [
        r#"{"jsonrpc":"1.0","result":[],"id":1}"#,
        r#"{"jsonrpc":"2.0","result":[]}"#,
        r#"{"jsonrpc":"2.0","result":[{"name":"a","state":"zombie","pid":null,"uptime":null}],"id":1}"#,
        r#"{"jsonrpc":"2.0","result":[{"name":"a","state":"running","pid":-3,"uptime":null}],"id":1}"#,
        r#"{"jsonrpc":"2.0","result":{"other":1},"id":1}"#,
        r#"{"jsonrpc":"2.0","error":{"code":-32001},"id":1}"#,
        r#"{"jsonrpc":"2.0","error":{"message":"x"},"id":1}"#,
    ];
    for json in cases {
        assert_eq!(response_error(json), Category::Data, "{json}");
    }
}

// --- Comportement à trancher ----------------------------------------------

#[test]
fn current_behaviour_result_and_error_together_keeps_result() {
    let resp: Response = decode_line(
        r#"{"jsonrpc":"2.0","result":[],"error":{"code":-32603,"message":"internal error"},"id":1}"#,
    )
    .unwrap();
    assert_eq!(
        resp.content(),
        &Content::Success(Payload::Processes(vec![]))
    );
}
