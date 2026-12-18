use serde::{Deserialize, Serialize};

use crate::jsonrpc::JsonRpcVersion;
use crate::method::Method;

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
