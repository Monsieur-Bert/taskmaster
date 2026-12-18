//! Protocole IPC entre `taskmasterctl` (contrôleur) et `taskmasterd` (daemon).
//!
//! Cette crate implémente le contrat d'interface client/serveur : des
//! messages JSON-RPC 2.0 échangés sur une socket UNIX, **une ligne JSON par
//! message** (format JSON Lines).
//!
//! Elle ne fait que transformer des valeurs Rust en lignes de texte et
//! inversement : elle n'ouvre aucune socket et n'exécute aucune commande.
//!
//! # Vue d'ensemble
//!
//! | Rôle        | Envoie                 | Reçoit                 |
//! |-------------|------------------------|------------------------|
//! | contrôleur  | [`Request`]            | [`Response`]           |
//! | daemon      | [`Response`]           | [`Request`]            |
//!
//! - [`encode_line`] sérialise un message en une ligne terminée par `\n` ;
//! - [`decode_line`] fait l'inverse, `\n` final compris.
//!
//! # Exemple : un aller-retour complet
//!
//! ```
//! use taskmaster_ipc::{
//!     decode_line, encode_line, Content, Method, Name, Payload, Process, Request, Response, State,
//! };
//!
//! // Côté contrôleur : construire et envoyer la requête.
//! let request = Request::new(Method::Stop(Some(Name::new("nginx"))), 2);
//! let line = encode_line(&request)?;
//! assert_eq!(line, "{\"jsonrpc\":\"2.0\",\"method\":\"stop\",\"params\":{\"name\":\"nginx\"},\"id\":2}\n");
//!
//! // Côté daemon : lire la ligne et choisir l'action.
//! let received: Request = decode_line(&line)?;
//! let target = match received.method() {
//!     Method::Stop(target) => target.clone(),
//!     _ => unreachable!(),
//! };
//! # assert_eq!(target, Some(Name::new("nginx")));
//!
//! // Le daemon répond avec le même id.
//! let process = Process { name: "nginx".into(), state: State::Stopped, pid: None, uptime: None };
//! let response = Response::success(Payload::Processes(vec![process]), received.id());
//! let line = encode_line(&response)?;
//!
//! // Côté contrôleur : lire la réponse.
//! let response: Response = decode_line(&line)?;
//! assert_eq!(response.id(), Some(2));
//! assert!(matches!(response.content(), Content::Success(Payload::Processes(_))));
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! # Erreurs
//!
//! Les codes d'erreur du contrat sont représentés par [`ErrorCode`].
//! Sur le fil, une erreur voyage sous la forme d'un [`ErrorObject`] ; voir
//! [`ErrorObject::kind`] pour retrouver l'[`ErrorCode`] à la réception.
#![warn(missing_docs)]

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize, Serializer};
use std::fmt;

// ######################################################################### //
// JSON RPC VERSION (privé : invisible pour l'utilisateur)
// ######################################################################### //

const JSON_RPC_VERSION: &str = "2.0";

/// Marqueur de version. Toujours sérialisé en `"2.0"` ; toute autre valeur
/// est refusée au décodage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
struct JsonRpcVersion;

impl Serialize for JsonRpcVersion {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(JSON_RPC_VERSION)
    }
}

impl TryFrom<String> for JsonRpcVersion {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value == JSON_RPC_VERSION {
            Ok(JsonRpcVersion)
        } else {
            Err(format!(
                "only jsonrpc version {JSON_RPC_VERSION} is supported"
            ))
        }
    }
}

// ######################################################################### //
// REQUEST
// ######################################################################### //

/// Requête envoyée par le contrôleur au daemon.
///
/// Les champs sont privés : `jsonrpc` vaut toujours `"2.0"` et n'est donc
/// pas exposé. On construit une requête avec [`Request::new`] et on la lit
/// avec [`Request::method`] et [`Request::id`].
///
/// # Exemples
///
/// ```
/// use taskmaster_ipc::{encode_line, Method, Request};
///
/// // `status` sans nom : tous les programmes, `params` vaut null.
/// let request = Request::new(Method::Status(None), 1);
/// assert_eq!(
///     encode_line(&request)?,
///     "{\"jsonrpc\":\"2.0\",\"method\":\"status\",\"params\":null,\"id\":1}\n"
/// );
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    jsonrpc: JsonRpcVersion,
    #[serde(flatten)]
    method: Method,
    id: u64,
}

impl Request {
    /// Construit une requête pour `method`, identifiée par `id`.
    ///
    /// L'`id` est choisi par le contrôleur ; le daemon le recopie dans sa
    /// réponse.
    pub fn new(method: Method, id: u64) -> Self {
        Self {
            jsonrpc: JsonRpcVersion,
            method,
            id,
        }
    }

    /// La méthode demandée et ses paramètres.
    pub fn method(&self) -> &Method {
        &self.method
    }

    /// L'identifiant de la requête.
    pub fn id(&self) -> u64 {
        self.id
    }
}

/// Méthodes du catalogue (§5.2.2), avec leurs paramètres.
///
/// Sur le fil, le nom de la variante devient le champ `method` (en
/// minuscules) et son contenu le champ `params`.
///
/// | Variante                  | `params` encodé                     |
/// |---------------------------|-------------------------------------|
/// | `Status(None)`            | `null` (tous les programmes)        |
/// | `Status(Some(name))`      | `{"name":"…"}`                      |
/// | `Reread`, `Update`, `Shutdown` | absent                         |
/// | `Tail(params)`            | `{"name":"…","stream":"…","lines":…}` |
///
/// Au décodage, `params` absent ou `null` sont acceptés pour les méthodes à
/// nom facultatif comme pour celles sans paramètres.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "method", content = "params", rename_all = "lowercase")]
pub enum Method {
    /// Lire l'état d'un programme, ou de tous si `None`.
    Status(Option<Name>),
    /// Démarrer un programme, ou tous si `None`.
    Start(Option<Name>),
    /// Arrêter un programme, ou tous si `None`.
    Stop(Option<Name>),
    /// Redémarrer un programme, ou tous si `None`.
    Restart(Option<Name>),
    /// Relire le fichier de configuration sans l'appliquer.
    Reread,
    /// Relire et appliquer le fichier de configuration.
    Update,
    /// Lire la fin d'un fichier de sortie d'un programme.
    Tail(TailParams),
    /// Arrêter tous les processus puis le daemon.
    Shutdown,
}

/// Nom d'un programme, tel que renvoyé par `status`.
///
/// Encodé `{"name":"…"}`.
///
/// ```
/// use taskmaster_ipc::Name;
///
/// let name = Name::new("nginx");
/// assert_eq!(name.as_str(), "nginx");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Name {
    name: String,
}

impl Name {
    /// Construit un nom à partir de tout ce qui se convertit en `String`
    /// (`&str`, `String`…).
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Le nom, en lecture seule.
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

/// Flux de sortie lu par `tail`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stream {
    /// Sortie standard (valeur par défaut).
    #[default]
    Stdout,
    /// Sortie d'erreur.
    Stderr,
}

/// Paramètres de `tail`.
///
/// Seul `name` est obligatoire ; à défaut, `stream` vaut
/// [`Stream::Stdout`] et `lines` vaut [`TailParams::DEFAULT_LINES`], aussi
/// bien avec [`TailParams::new`] qu'au décodage.
///
/// # Exemples
///
/// ```
/// use taskmaster_ipc::{Name, Stream, TailParams};
///
/// let params = TailParams::new(Name::new("nginx"), Some(Stream::Stderr), Some(50));
/// assert_eq!(params.stream(), Stream::Stderr);
/// assert_eq!(params.lines(), 50);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TailParams {
    #[serde(flatten)]
    name: Name,
    #[serde(default)]
    stream: Stream,
    #[serde(default = "TailParams::default_lines")]
    lines: u64,
}

impl TailParams {
    /// Nombre de lignes renvoyées lorsque `lines` n'est pas précisé.
    pub const DEFAULT_LINES: u64 = 10;

    fn default_lines() -> u64 {
        Self::DEFAULT_LINES
    }

    /// Paramètres de `tail` pour le programme `name`.
    ///
    /// `None` signifie « non précisé » : la valeur par défaut s'applique.
    pub fn new(name: Name, stream: Option<Stream>, lines: Option<u64>) -> Self {
        Self {
            name,
            stream: stream.unwrap_or_default(),
            lines: lines.unwrap_or(Self::DEFAULT_LINES),
        }
    }

    /// Le programme visé.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// Le flux lu.
    pub fn stream(&self) -> Stream {
        self.stream
    }

    /// Le nombre de lignes demandées.
    pub fn lines(&self) -> u64 {
        self.lines
    }
}

// }
// ######################################################################### //
// RESPONSE
// ######################################################################### //

/// Réponse envoyée par le daemon au contrôleur.
///
/// Une réponse contient soit un résultat, soit une erreur, jamais les deux :
/// c'est garanti à la construction par [`Response::success`] et
/// [`Response::failure`].
///
/// L'`id` est un `Option<u64>` : la spécification JSON-RPC impose `null`
/// lorsque l'id de la requête n'a pas pu être lu (ligne non JSON, requête
/// invalide).
///
/// # Exemples
///
/// ```
/// use taskmaster_ipc::{encode_line, ErrorCode, ErrorObject, Response};
///
/// // Ligne illisible : l'id est inconnu, il vaut null.
/// let response = Response::failure(ErrorObject::from(ErrorCode::ParseError), None);
/// assert_eq!(
///     encode_line(&response)?,
///     "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32700,\"message\":\"parse error\"},\"id\":null}\n"
/// );
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Response {
    jsonrpc: JsonRpcVersion,
    #[serde(flatten)]
    content: Content,
    // `deserialize_with` désactive la règle de serde « Option absente = None » :
    // le champ `id` reste obligatoire, même s'il peut valoir `null`.
    #[serde(deserialize_with = "Option::deserialize")]
    id: Option<u64>,
}

impl Response {
    /// Réponse de succès à la requête `id`.
    pub fn success(payload: Payload, id: u64) -> Self {
        Self {
            jsonrpc: JsonRpcVersion,
            content: Content::Success(payload),
            id: Some(id),
        }
    }

    /// Réponse d'erreur. `id` vaut `None` si l'id de la requête n'a pas pu
    /// être lu.
    pub fn failure(error: ErrorObject, id: Option<u64>) -> Self {
        Self {
            jsonrpc: JsonRpcVersion,
            content: Content::Failure(error),
            id,
        }
    }

    /// Le contenu : résultat ou erreur.
    pub fn content(&self) -> &Content {
        &self.content
    }

    /// Consomme la réponse et rend son contenu, sans copie.
    pub fn into_content(self) -> Content {
        self.content
    }

    /// L'id de la requête à laquelle on répond, ou `None` s'il était
    /// illisible.
    pub fn id(&self) -> Option<u64> {
        self.id
    }
}

/// Contenu d'une [`Response`] : encodé en champ `result` ou `error`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Content {
    /// La requête a été exécutée ; encodé `"result": …`.
    #[serde(rename = "result")]
    Success(Payload),
    /// La requête n'a pas pu être exécutée ; encodé `"error": {…}`.
    #[serde(rename = "error")]
    Failure(ErrorObject),
}

/// Résultat d'une requête réussie. Sa forme dépend de la méthode (§5.2.2).
///
/// Encodé sans étiquette : la variante est reconnue d'après la forme du
/// JSON (tableau, ou objet avec `added`, ou objet avec `lines`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Payload {
    /// `status`, `start`, `stop`, `restart`, `shutdown`.
    Processes(Vec<Process>),
    /// `reread`, `update`.
    ConfigDiff(ConfigDiff),
    /// `tail`.
    Tail(TailOutput),
}

/// État d'un programme, élément du résultat de `status`, `start`, `stop`,
/// `restart` et `shutdown`.
///
/// Les champs sont publics : c'est une donnée passive, sans règle à
/// protéger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Process {
    /// Nom du programme.
    pub name: String,
    /// État courant.
    pub state: State,
    /// PID, ou `None` si le processus ne tourne pas.
    pub pid: Option<u32>,
    /// Durée d'exécution en secondes, ou `None` si le processus ne tourne
    /// pas.
    pub uptime: Option<u64>,
}

/// États possibles d'un programme, encodés en minuscules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Arrêté suite à demande d'arrêt ou n'a jamais été démarré
    Stopped,
    /// En cours de démarrage
    Starting,
    /// En cours d'exécution
    Running,
    /// Passé à l'état STARTING, mais s'est arrêté avant le délai défini par startsecs
    Backoff,
    /// En cours d'arrêt
    Stopping,
    /// A quitté l'état RUNNING, normalement ou de manière inattendue
    Exited,
    /// N'a pas pu être démarré correctement
    Fatal,
}

/// Résultat de `reread` et `update` : noms des programmes concernés.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigDiff {
    /// Programmes apparus dans la configuration.
    pub added: Vec<String>,
    /// Programmes dont la configuration a changé.
    pub changed: Vec<String>,
    /// Programmes retirés de la configuration.
    pub removed: Vec<String>,
}

/// Résultat de `tail`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TailOutput {
    /// Dernières lignes du flux, sans leur `\n` final.
    pub lines: Vec<String>,
}

// ######################################################################### //
// Errors
// ######################################################################### //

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

// ######################################################################### //
// Methodes
// ######################################################################### //

/// Sérialise `value` en une ligne JSON compacte terminée par `\n`.
///
/// Le résultat ne contient qu'un seul `\n`, à la fin : les retours à la
/// ligne présents dans les chaînes sont échappés par JSON.
///
/// # Erreurs
///
/// Renvoie l'erreur de `serde_json` si la sérialisation échoue, ce qui ne
/// se produit pas pour les types de cette crate.
pub fn encode_line<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let mut line = serde_json::to_string(value)?;
    line.push('\n');
    Ok(line)
}

/// Désérialise une ligne reçue. Le `\n` final est accepté.
///
/// La ligne doit contenir **un seul** message : découper le flux en lignes
/// est le rôle de l'appelant (§5.2.1).
///
/// # Erreurs
///
/// Renvoie l'erreur de `serde_json`. Sa méthode `classify()` distingue une
/// ligne qui n'est pas du JSON (`Syntax`, `Eof`) d'un JSON qui ne correspond
/// pas au contrat (`Data`).
///
/// ```
/// use taskmaster_ipc::{decode_line, Request};
/// use serde_json::error::Category;
///
/// let err = decode_line::<Request>("pas du json\n").unwrap_err();
/// assert_eq!(err.classify(), Category::Syntax);
/// ```
pub fn decode_line<T: DeserializeOwned>(line: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(line)
}

// ######################################################################### //
// TESTS UNITAIRES (éléments privés uniquement)
// ######################################################################### //

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_roundtrip() {
        assert_eq!(serde_json::to_string(&JsonRpcVersion).unwrap(), "\"2.0\"");
        assert_eq!(
            serde_json::from_str::<JsonRpcVersion>("\"2.0\"").unwrap(),
            JsonRpcVersion
        );
    }

    #[test]
    fn version_rejects_other_values() {
        for bad in ["\"1.0\"", "\"2\"", "\"\"", "2.0"] {
            let err = serde_json::from_str::<JsonRpcVersion>(bad).unwrap_err();
            assert!(err.is_data(), "{bad}");
        }
    }

    #[test]
    fn version_error_message_follows_convention() {
        let err = serde_json::from_str::<JsonRpcVersion>("\"1.0\"").unwrap_err();
        assert!(
            err.to_string()
                .starts_with("only jsonrpc version 2.0 is supported")
        );
    }

    #[test]
    fn default_lines_matches_constant() {
        assert_eq!(TailParams::default_lines(), TailParams::DEFAULT_LINES);
    }
}
