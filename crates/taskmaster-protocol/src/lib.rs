use serde::{Deserialize, Serialize, Serializer};
use std::convert::TryFrom;

// ######################################################################### //
// JSON RPC VERSION
// ######################################################################### //
const JSON_RPC_VERSION: &str = "2.0";

#[derive(Debug, PartialEq, Deserialize)]
#[serde(try_from = "String")]
struct JsonRpcVersion;

impl Serialize for JsonRpcVersion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(JSON_RPC_VERSION)
    }
}

impl TryFrom<String> for JsonRpcVersion {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value != JSON_RPC_VERSION {
            Err(format!(
                "Only jsonrpc version {} is suported.",
                JSON_RPC_VERSION
            ))
        } else {
            Ok(JsonRpcVersion)
        }
    }
}

// ######################################################################### //
// REQUEST
// ######################################################################### //

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Request {
    jsonrpc: JsonRpcVersion,
    method: Methods,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<Name>,
    id: u64,
}

impl Request {
    fn new(method: Methods, params: Option<Name>, id: u64) -> Request {
        Self {
            jsonrpc: JsonRpcVersion,
            method,
            params,
            id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Methods {
    Status,
    Start,
    Stop,
    Restart,
    Reread,
    Update,
    Tail,
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Name {
    name: String,
}

impl Name {
    fn new(name: String) -> Name {
        Self { name }
    }
}

// ######################################################################### //
// RESPONSE
// ######################################################################### //

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Response {
    jsonrpc: JsonRpcVersion,
    result: Vec<Process>,
    id: u64,
}

impl Response {
    fn new(result: Vec<Process>, id: u64) -> Response {
        Self {
            jsonrpc: JsonRpcVersion,
            result,
            id,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Process {
    name: String,
    state: State,
    pid: Option<u32>,
    uptime: Option<u64>,
}

impl Process {
    pub fn new(name: String, state: State, pid: Option<u32>, uptime: Option<u64>) -> Process {
        Self {
            name,
            state,
            pid,
            uptime,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Stopped,
    Starting,
    Running,
    Backoff,
    Stopping,
    Exited,
    Fatal,
}

// ######################################################################### //
// Methodes
// ######################################################################### //

pub fn encode_line<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let mut line = serde_json::to_string(value)?;
    line.push('\n');
    Ok(line)
}

pub fn decode_line<T: for<'a> Deserialize<'a>>(line: &String) -> Result<T, serde_json::Error> {
    serde_json::from_str(line)
}

// ######################################################################### //
// TESTS
// ######################################################################### //

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_status_request() {
        let req = Request::new(Methods::Status, Some(Name::new(String::from("nginx"))), 1);
        let res = encode_line(&req).unwrap();
        let expected = "{\"jsonrpc\":\"2.0\",\"method\":\"status\",\"params\":{\"name\":\"nginx\"},\"id\":1}\n";
        println!("[DEBUG] REQUEST {:?}", res);
        println!("[DEBUG] EXPECTD {:?}", expected);
        assert_eq!(res, expected);
    }

    #[test]
    fn test_decode_status_request() {
        let res: Request = decode_line(&String::from(
            "{\"jsonrpc\":\"2.0\",\"method\":\"status\",\"params\":{\"name\":\"nginx\"},\"id\":1}\n",
        ))
        .unwrap();
        let expected: Request =
            Request::new(Methods::Status, Some(Name::new(String::from("nginx"))), 1);
        println!("[DEBUG] REQUEST {:?}", res);
        println!("[DEBUG] EXPECTD {:?}", expected);
        assert_eq!(res, expected);
    }

    #[test]
    fn test_encode_status_response() {
        let process = Process::new(String::from("nginx"), State::Stopped, None, None);
        let response = Response::new(vec![process], 1);
        let res = encode_line(&response).unwrap();
        let expected = "{\"jsonrpc\":\"2.0\",\"result\":[{\"name\":\"nginx\",\"state\":\"stopped\",\"pid\":null,\"uptime\":null}],\"id\":1}\n";
        println!("[DEBUG] RESPNSE {:?}", res);
        println!("[DEBUG] EXPECTD {:?}", expected);
        assert_eq!(res, expected);
    }

    #[test]
    fn test_decode_status_reponse() {
        let res : Response = decode_line(&String::from(
            "{\"jsonrpc\":\"2.0\",\"result\":[{\"name\":\"nginx\",\"state\":\"stopped\",\"pid\":4242,\"uptime\":128}],\"id\":1}\n",
        ))
        .unwrap();
        let process = Process::new(String::from("nginx"), State::Stopped, Some(4242), Some(128));
        let expected = Response::new(vec![process], 1);
        println!("[DEBUG] RESPNSE {:?}", res);
        println!("[DEBUG] EXPECTD {:?}", expected);
        assert_eq!(res, expected);
    }
}
