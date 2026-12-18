use serde::{Deserialize, Serialize};

use crate::error::ErrorObject;
use crate::jsonrpc::JsonRpcVersion;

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
