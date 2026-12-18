use serde::{Deserialize, Serialize};
use std::fmt;

/// Objet `error` d'une réponse, tel qu'il circule sur le fil.
///
/// Le `code` est un entier brut, pour ne rien perdre si un code inconnu
/// arrive. Côté daemon, on le construit depuis un [`ErrorCode`], ce qui
/// garantit un code et un message cohérents.
///
/// # Exemples
///
/// ```
/// use taskmaster_ipc::{ErrorCode, ErrorObject};
///
/// let error = ErrorObject::from(ErrorCode::UnknownProgram)
///     .with_data(serde_json::json!({ "name": "foo" }));
/// assert_eq!(error.code(), -32001);
/// assert_eq!(error.kind(), Ok(ErrorCode::UnknownProgram));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ErrorObject {
    code: i32,
    message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    data: Option<serde_json::Value>,
}

impl ErrorObject {
    /// Ajoute du contexte (par exemple `{"name":"foo"}`).
    pub fn with_data(mut self, data: serde_json::Value) -> Self {
        self.data = Some(data);
        self
    }

    /// Le code numérique reçu.
    pub fn code(&self) -> i32 {
        self.code
    }

    /// Le message reçu.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Le contexte facultatif.
    pub fn data(&self) -> Option<&serde_json::Value> {
        self.data.as_ref()
    }

    /// Traduit le code en [`ErrorCode`].
    ///
    /// # Erreurs
    ///
    /// Renvoie [`UnknownCode`] si le code n'appartient pas au contrat ; le
    /// contrôleur peut alors afficher [`code`](Self::code) et
    /// [`message`](Self::message) tels quels.
    pub fn kind(&self) -> Result<ErrorCode, UnknownCode> {
        ErrorCode::try_from(self.code)
    }
}

impl From<ErrorCode> for ErrorObject {
    fn from(error: ErrorCode) -> Self {
        Self {
            code: error.code(),
            message: error.message().to_string(),
            data: None,
        }
    }
}

/// Codes d'erreur du contrat (§5.2.3).
///
/// | Variante             | Code   | Message                                  |
/// |----------------------|--------|------------------------------------------|
/// | `ParseError`         | -32700 | parse error                              |
/// | `InvalidRequest`     | -32600 | invalid request                          |
/// | `MethodNotFound`     | -32601 | method not found                         |
/// | `InvalidParams`      | -32602 | invalid params                           |
/// | `InternalError`      | -32603 | internal error                           |
/// | `UnknownProgram`     | -32001 | unknown program                          |
/// | `AlreadyStarted`     | -32002 | program already started                  |
/// | `AlreadyStopped`     | -32003 | program already stopped                  |
/// | `ConfigReadFailed`   | -32004 | error while reading configuration file   |
/// | `ShutdownFailed`     | -32005 | error while shutting down daemon         |
/// | `ShuttingDownDaemon` | -32006 | daemon is shutting down                  |
/// | `LogUnavailable`     | -32007 | log not available                        |
///
/// # Exemples
///
/// ```
/// use taskmaster_ipc::{ErrorCode, UnknownCode};
///
/// assert_eq!(ErrorCode::try_from(-32001), Ok(ErrorCode::UnknownProgram));
/// assert_eq!(ErrorCode::try_from(42), Err(UnknownCode(42)));
/// assert_eq!(ErrorCode::UnknownProgram.to_string(), "unknown program");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)] // le tableau ci-dessus documente chaque variante
pub enum ErrorCode {
    ParseError,
    InvalidRequest,
    MethodNotFound,
    InvalidParams,
    InternalError,
    UnknownProgram,
    AlreadyStarted,
    AlreadyStopped,
    ConfigReadFailed,
    ShutdownFailed,
    ShuttingDownDaemon,
    LogUnavailable,
}

impl ErrorCode {
    /// Toutes les variantes, dans l'ordre du contrat.
    ///
    /// À tenir à jour à la main : le compilateur ne le vérifie pas.
    pub const ALL: [ErrorCode; 12] = [
        ErrorCode::ParseError,
        ErrorCode::InvalidRequest,
        ErrorCode::MethodNotFound,
        ErrorCode::InvalidParams,
        ErrorCode::InternalError,
        ErrorCode::UnknownProgram,
        ErrorCode::AlreadyStarted,
        ErrorCode::AlreadyStopped,
        ErrorCode::ConfigReadFailed,
        ErrorCode::ShutdownFailed,
        ErrorCode::ShuttingDownDaemon,
        ErrorCode::LogUnavailable,
    ];

    /// Le code numérique envoyé sur le fil.
    pub fn code(&self) -> i32 {
        match self {
            Self::ParseError => -32700,
            Self::InvalidRequest => -32600,
            Self::MethodNotFound => -32601,
            Self::InvalidParams => -32602,
            Self::InternalError => -32603,
            Self::UnknownProgram => -32001,
            Self::AlreadyStarted => -32002,
            Self::AlreadyStopped => -32003,
            Self::ConfigReadFailed => -32004,
            Self::ShutdownFailed => -32005,
            Self::ShuttingDownDaemon => -32006,
            Self::LogUnavailable => -32007,
        }
    }

    /// Le message envoyé sur le fil, aussi utilisé par `Display`.
    pub fn message(&self) -> &'static str {
        match self {
            Self::ParseError => "parse error",
            Self::InvalidRequest => "invalid request",
            Self::MethodNotFound => "method not found",
            Self::InvalidParams => "invalid params",
            Self::InternalError => "internal error",
            Self::UnknownProgram => "unknown program",
            Self::AlreadyStarted => "program already started",
            Self::AlreadyStopped => "program already stopped",
            Self::ConfigReadFailed => "error while reading configuration file",
            Self::ShutdownFailed => "error while shutting down daemon",
            Self::ShuttingDownDaemon => "daemon is shutting down",
            Self::LogUnavailable => "log not available",
        }
    }
}

impl TryFrom<i32> for ErrorCode {
    type Error = UnknownCode;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        Self::ALL
            .into_iter()
            .find(|c| c.code() == value)
            .ok_or(UnknownCode(value))
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for ErrorCode {}

/// Code reçu qui n'appartient pas au contrat. Porte la valeur reçue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownCode(pub i32);

impl fmt::Display for UnknownCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown error code {}", self.0)
    }
}

impl std::error::Error for UnknownCode {}
