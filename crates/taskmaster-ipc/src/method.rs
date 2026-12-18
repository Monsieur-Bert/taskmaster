use serde::{Deserialize, Serialize};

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_lines_matches_constant() {
        assert_eq!(TailParams::default_lines(), TailParams::DEFAULT_LINES);
    }
}
