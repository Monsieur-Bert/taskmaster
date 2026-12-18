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

mod codec;
mod error;
mod jsonrpc;
mod method;
mod request;
mod response;

pub use method::{Method, Name, Stream, TailParams};
pub use request::Request;

pub use response::{ConfigDiff, Content, Payload, Process, Response, State, TailOutput};

pub use error::{ErrorCode, ErrorObject, UnknownCode};

pub use codec::{decode_line, encode_line};
