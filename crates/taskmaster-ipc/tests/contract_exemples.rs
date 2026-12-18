//! Exemples de la §5.2.5, octet pour octet, dans les deux sens.
//!
//! Ces lignes doivent être identiques à celles du SDD. Si un test échoue,
//! soit le code, soit le contrat est à corriger.

use serde_json::json;
use taskmaster_ipc::{
    ErrorCode, ErrorObject, Method, Name, Payload, Process, Request, Response, State, decode_line,
    encode_line,
};

fn check_request(request: Request, wire: &str) {
    let wire = format!("{wire}\n");
    assert_eq!(encode_line(&request).unwrap(), wire);
    assert_eq!(decode_line::<Request>(&wire).unwrap(), request);
}

fn check_response(response: Response, wire: &str) {
    let wire = format!("{wire}\n");
    assert_eq!(encode_line(&response).unwrap(), wire);
    assert_eq!(decode_line::<Response>(&wire).unwrap(), response);
}

#[test]
fn immediate_response_status() {
    check_request(
        Request::new(Method::Status(None), 1),
        r#"{"jsonrpc":"2.0","method":"status","params":null,"id":1}"#,
    );
    check_response(
        Response::success(
            Payload::Processes(vec![Process {
                name: "nginx".into(),
                state: State::Running,
                pid: Some(4242),
                uptime: Some(128),
            }]),
            1,
        ),
        r#"{"jsonrpc":"2.0","result":[{"name":"nginx","state":"running","pid":4242,"uptime":128}],"id":1}"#,
    );
}

#[test]
fn delayed_response_stop() {
    check_request(
        Request::new(Method::Stop(Some(Name::new("nginx"))), 2),
        r#"{"jsonrpc":"2.0","method":"stop","params":{"name":"nginx"},"id":2}"#,
    );
    check_response(
        Response::success(
            Payload::Processes(vec![Process {
                name: "nginx".into(),
                state: State::Stopped,
                pid: None,
                uptime: None,
            }]),
            2,
        ),
        r#"{"jsonrpc":"2.0","result":[{"name":"nginx","state":"stopped","pid":null,"uptime":null}],"id":2}"#,
    );
}

#[test]
fn request_error_unknown_program() {
    check_request(
        Request::new(Method::Stop(Some(Name::new("foo"))), 3),
        r#"{"jsonrpc":"2.0","method":"stop","params":{"name":"foo"},"id":3}"#,
    );
    // Le SDD écrit encore "Unknown program" : à mettre en minuscules.
    check_response(
        Response::failure(
            ErrorObject::from(ErrorCode::UnknownProgram).with_data(json!({"name": "foo"})),
            Some(3),
        ),
        r#"{"jsonrpc":"2.0","error":{"code":-32001,"message":"unknown program","data":{"name":"foo"}},"id":3}"#,
    );
}

#[test]
fn unfavourable_outcome_is_a_result_not_an_error() {
    check_request(
        Request::new(Method::Start(Some(Name::new("vogsphere"))), 4),
        r#"{"jsonrpc":"2.0","method":"start","params":{"name":"vogsphere"},"id":4}"#,
    );
    check_response(
        Response::success(
            Payload::Processes(vec![Process {
                name: "vogsphere".into(),
                state: State::Fatal,
                pid: None,
                uptime: None,
            }]),
            4,
        ),
        r#"{"jsonrpc":"2.0","result":[{"name":"vogsphere","state":"fatal","pid":null,"uptime":null}],"id":4}"#,
    );
}
