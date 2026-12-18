use serde::{Deserialize, Serialize, Serializer};

const JSON_RPC_VERSION: &str = "2.0";

/// Marqueur de version. Toujours sérialisé en `"2.0"` ; toute autre valeur
/// est refusée au décodage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct JsonRpcVersion;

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
}
