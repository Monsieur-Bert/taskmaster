//! Codes d'erreur : table du contrat (§5.2.3), conversions, conventions Rust.

use std::collections::HashSet;
use taskmaster_ipc::{ErrorCode, ErrorObject, UnknownCode};

/// Copie de la table du contrat. Si le contrat change, ce test doit changer.
const CONTRACT: [(ErrorCode, i32, &str); 12] = [
    (ErrorCode::ParseError, -32700, "parse error"),
    (ErrorCode::InvalidRequest, -32600, "invalid request"),
    (ErrorCode::MethodNotFound, -32601, "method not found"),
    (ErrorCode::InvalidParams, -32602, "invalid params"),
    (ErrorCode::InternalError, -32603, "internal error"),
    (ErrorCode::UnknownProgram, -32001, "unknown program"),
    (ErrorCode::AlreadyStarted, -32002, "program already started"),
    (ErrorCode::AlreadyStopped, -32003, "program already stopped"),
    (
        ErrorCode::ConfigReadFailed,
        -32004,
        "error while reading configuration file",
    ),
    (
        ErrorCode::ShutdownFailed,
        -32005,
        "error while shutting down daemon",
    ),
    (
        ErrorCode::ShuttingDownDaemon,
        -32006,
        "daemon is shutting down",
    ),
    (ErrorCode::LogUnavailable, -32007, "log not available"),
];

#[test]
fn matches_contract_table() {
    for (variant, code, message) in CONTRACT {
        assert_eq!(variant.code(), code, "{variant:?}");
        assert_eq!(variant.message(), message, "{variant:?}");
    }
}

#[test]
fn all_lists_exactly_the_contract_variants() {
    let all: Vec<_> = ErrorCode::ALL.to_vec();
    let contract: Vec<_> = CONTRACT.iter().map(|(v, _, _)| *v).collect();
    assert_eq!(all, contract);
}

#[test]
fn codes_are_unique() {
    let mut seen = HashSet::new();
    for c in ErrorCode::ALL {
        assert!(seen.insert(c.code()), "code en double : {}", c.code());
    }
}

#[test]
fn codes_are_in_allowed_ranges() {
    for c in ErrorCode::ALL {
        let code = c.code();
        let standard = (-32768..=-32000).contains(&code);
        assert!(
            standard,
            "{c:?} = {code} hors de la plage réservée JSON-RPC"
        );
    }
}

#[test]
fn try_from_roundtrips_every_variant() {
    for c in ErrorCode::ALL {
        assert_eq!(ErrorCode::try_from(c.code()), Ok(c));
    }
}

#[test]
fn try_from_rejects_unknown_codes() {
    for code in [0, 42, -32000, -32008, -32099, -32604, i32::MIN, i32::MAX] {
        assert_eq!(ErrorCode::try_from(code), Err(UnknownCode(code)));
    }
}

#[test]
fn error_object_from_code() {
    for c in ErrorCode::ALL {
        let obj = ErrorObject::from(c);
        assert_eq!(
            (obj.code(), obj.message(), obj.data()),
            (c.code(), c.message(), None)
        );
        assert_eq!(obj.kind(), Ok(c));
    }
}

#[test]
fn display_follows_rust_convention() {
    for c in ErrorCode::ALL {
        let text = c.to_string();
        assert_eq!(text, c.message());
        assert!(!text.is_empty());
        assert_eq!(text, text.to_lowercase(), "{c:?} doit être en minuscules");
        assert!(
            !text.ends_with(['.', '!', '?', ':']),
            "{c:?} ne doit pas finir par une ponctuation"
        );
    }
    assert_eq!(UnknownCode(42).to_string(), "unknown error code 42");
}

#[test]
fn error_types_are_thread_safe_errors() {
    fn is_good_error<E: std::error::Error + Send + Sync + 'static>() {}
    is_good_error::<ErrorCode>();
    is_good_error::<UnknownCode>();
}

#[test]
fn error_code_works_with_question_mark() {
    fn fails() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Err(ErrorCode::LogUnavailable)?
    }
    assert_eq!(fails().unwrap_err().to_string(), "log not available");
}
