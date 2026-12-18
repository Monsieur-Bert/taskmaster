use serde::Serialize;
use serde::de::DeserializeOwned;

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
