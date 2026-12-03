//! JSON-RPC 2.0 handling for MCP: the initialize handshake, request dispatch and errors.

use std::path::PathBuf;

use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{schema, tools};

const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub(super) struct Session {
    repository: PathBuf,
    version: Option<&'static str>,
    ready: bool,
}

struct RpcError {
    code: i32,
    message: String,
}

#[derive(Deserialize)]
struct Initialize {
    #[serde(rename = "protocolVersion")]
    version: String,
    capabilities: Map<String, Value>,
    #[serde(rename = "clientInfo")]
    client: ClientInfo,
}

#[derive(Deserialize)]
struct ClientInfo {
    name: String,
    version: String,
}

#[derive(Deserialize)]
struct ToolCall {
    name: String,
    #[serde(default = "empty_object")]
    arguments: Value,
}

impl Session {
    pub(super) fn new(repository: PathBuf) -> Self {
        Self {
            repository,
            version: None,
            ready: false,
        }
    }

    pub(super) fn handle(&mut self, line: &[u8]) -> Option<Value> {
        let message: Value = match serde_json::from_slice(line) {
            Ok(message) => message,
            Err(_) => return Some(error(Value::Null, -32700, "Parse error")),
        };
        if let Some(batch) = message.as_array() {
            return self.handle_batch(batch);
        }
        self.handle_request(&message)
    }

    fn handle_batch(&mut self, batch: &[Value]) -> Option<Value> {
        if batch.is_empty() || self.version.is_none_or(|version| version >= "2025-06-18") {
            return Some(error(
                Value::Null,
                -32600,
                "Batch requests require a pre-2025-06-18 protocol",
            ));
        }
        let responses: Vec<_> = batch
            .iter()
            .filter_map(|message| self.handle_request(message))
            .collect();
        (!responses.is_empty()).then_some(Value::Array(responses))
    }

    fn handle_request(&mut self, message: &Value) -> Option<Value> {
        if !valid_message(message) {
            return Some(error(Value::Null, -32600, "Invalid JSON-RPC request"));
        }
        let method = message["method"].as_str()?;
        let params = message.get("params").cloned().unwrap_or_else(empty_object);
        let Some(id) = message.get("id") else {
            if method == "notifications/initialized" && self.version.is_some() && params.is_object()
            {
                self.ready = true;
            }
            return None;
        };
        let result = self.dispatch(method, params);
        Some(match result {
            Ok(result) => json!({"jsonrpc":"2.0", "id":id, "result":result}),
            Err(failure) => error(id.clone(), failure.code, &failure.message),
        })
    }

    fn dispatch(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        if !params.is_object() {
            return Err(invalid_params("params must be an object"));
        }
        match method {
            "initialize" => self.initialize(params),
            "ping" => Ok(json!({})),
            "tools/list" | "tools/call" if !self.ready => Err(RpcError {
                code: -32000,
                message: "Initialize, then send notifications/initialized before using tools"
                    .into(),
            }),
            "tools/list" => list_tools(&params),
            "tools/call" => self.call_tool(params),
            _ => Err(RpcError {
                code: -32601,
                message: "Method not found".into(),
            }),
        }
    }

    fn initialize(&mut self, params: Value) -> Result<Value, RpcError> {
        if self.version.is_some() {
            return Err(invalid_params("Session is already initialized"));
        }
        let init: Initialize = serde_json::from_value(params).map_err(|_| {
            invalid_params(
                "initialize requires protocolVersion, capabilities and clientInfo {name, version}",
            )
        })?;
        let _ = (init.capabilities, init.client.name, init.client.version);
        let version = VERSIONS
            .iter()
            .copied()
            .find(|version| *version == init.version)
            .unwrap_or(VERSIONS[0]);
        self.version = Some(version);
        Ok(json!({
            "protocolVersion":version,
            "capabilities":{"tools":{}},
            "serverInfo":{"name":"upgrade-anything","version":env!("CARGO_PKG_VERSION")},
            "instructions":"Plan and freeze the original repository before upgrading. Repair only in the supplied upgrade worktree, then gate it against the original baseline. Only verified is success. These tools never launch an agent or create worktrees; use the CLI up command for orchestration. Freeze and gate execute project commands."
        }))
    }

    fn call_tool(&self, params: Value) -> Result<Value, RpcError> {
        let call: ToolCall = serde_json::from_value(params).map_err(|_| {
            invalid_params("tools/call requires a string name and object arguments")
        })?;
        if !schema::contains(&call.name) {
            return Err(invalid_params(
                "Unknown tool; use plan, freeze, gate or status",
            ));
        }
        let structured = self.version.is_some_and(|version| version >= "2025-06-18");
        Ok(tools::call(
            &self.repository,
            &call.name,
            call.arguments,
            structured,
        ))
    }
}

fn valid_message(message: &Value) -> bool {
    message.is_object()
        && message["jsonrpc"] == "2.0"
        && message["method"].is_string()
        && message
            .get("id")
            .is_none_or(|id| id.is_string() || id.is_i64() || id.is_u64())
}

fn list_tools(params: &Value) -> Result<Value, RpcError> {
    if params.get("cursor").is_some() {
        return Err(invalid_params(
            "This server returns all tools in one page; omit cursor",
        ));
    }
    Ok(json!({"tools":schema::definitions()}))
}

fn empty_object() -> Value {
    json!({})
}

fn invalid_params(message: &str) -> RpcError {
    RpcError {
        code: -32602,
        message: message.to_owned(),
    }
}

pub(super) fn error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "error":{"code":code,"message":message}})
}
