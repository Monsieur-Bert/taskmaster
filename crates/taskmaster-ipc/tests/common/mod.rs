//! Aides partagées par les tests d'intégration.
#![allow(dead_code)]

use serde_json::error::Category;
use taskmaster_ipc::{Request, Response, decode_line};

/// Ajoute le `\n` final d'une ligne du protocole.
pub fn line(json: &str) -> String {
    format!("{json}\n")
}

/// Décode une requête qui doit être refusée, et renvoie la catégorie de l'erreur.
pub fn request_error(json: &str) -> Category {
    match decode_line::<Request>(&line(json)) {
        Ok(req) => panic!("la ligne aurait dû être refusée : {json}\n  décodée en {req:?}"),
        Err(e) => e.classify(),
    }
}

/// Idem pour une réponse.
pub fn response_error(json: &str) -> Category {
    match decode_line::<Response>(&line(json)) {
        Ok(resp) => panic!("la ligne aurait dû être refusée : {json}\n  décodée en {resp:?}"),
        Err(e) => e.classify(),
    }
}
