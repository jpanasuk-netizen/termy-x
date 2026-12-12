//! MCP (Model Context Protocol) client over the stateless JSON-RPC transport.
//!
//! Talk to an MCP server (e.g. manicule) with plain bearer auth: initialize,
//! list tools, call a tool. Pure request-building and response-parsing here;
//! the HTTP goes through the same `Http` trait every other client uses, so
//! tests script responses instead of hitting the network.

use crate::io::{Http, HttpRequest};
use serde_json::{Value, json};

pub const DEFAULT_MCP_URL: &str = "https://api.manicule.com/mcp";
pub const DEFAULT_MCP_TOKEN_ENV: &str = "MANICULE_TOKEN";
const PROTOCOL_VERSION: &str = "2025-03-26";
const CLIENT_NAME: &str = "Ignition";
const CLIENT_VERSION: &str = "1.0";

pub fn initialize_request() -> String {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {"name": CLIENT_NAME, "version": CLIENT_VERSION},
        },
    })
    .to_string()
}

pub fn tools_list_request() -> String {
    json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}).to_string()
}

pub fn tools_call_request(name: &str, arguments: &Value) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {"name": name, "arguments": arguments},
    })
    .to_string()
}

/// POST one JSON-RPC body with the bearer token.
fn post_rpc(http: &dyn Http, url: &str, token: &str, body: &str) -> Result<String, String> {
    http.request(HttpRequest {
        method: "POST",
        url: url.to_string(),
        body: Some(body.to_string()),
        bearer: Some(token.to_string()),
        content_type: Some("application/json".to_string()),
        headers: Vec::new(),
    })
}

/// Parse a JSON-RPC response: `Err` carries the server's error message (or a
/// non-JSON explanation, which is usually an auth page).
pub fn parse_rpc(body: &str) -> Result<Value, String> {
    let value = serde_json::from_str::<Value>(body.trim())
        .map_err(|_| format!("MCP replied with non-JSON: {}", first_line(body)))?;
    if let Some(error) = value.get("error") {
        let message = error
            .get("message")
            .and_then(|message| message.as_str())
            .unwrap_or("unknown MCP error");
        return Err(message.to_string());
    }
    // Callers care about the payload, not the transport envelope.
    Ok(value.get("result").cloned().unwrap_or(value))
}

fn first_line(body: &str) -> String {
    body.lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .chars()
        .take(160)
        .collect()
}

/// Tool names from a `tools/list` result.
pub fn parse_tool_names(result: &Value) -> Vec<String> {
    result
        .get("tools")
        .and_then(|tools| tools.as_array())
        .map(|tools| {
            tools
                .iter()
                .filter_map(|tool| tool.get("name").and_then(|name| name.as_str()))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The text payload of a `tools/call` result, flattened for the status line.
pub fn parse_tool_text(result: &Value) -> Option<String> {
    let content = result.get("content")?.as_array()?;
    let mut out = String::new();
    for item in content {
        if let Some(text) = item.get("text").and_then(|text| text.as_str()) {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(text);
        }
    }
    let trimmed = out.trim().to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

/// Initialize, then list tools. Two round-trips, stateless server.
pub fn connect_and_list_tools(
    http: &dyn Http,
    url: &str,
    token: &str,
) -> Result<Vec<String>, String> {
    let init = post_rpc(http, url, token, &initialize_request())?;
    parse_rpc(&init)?;
    let list = post_rpc(http, url, token, &tools_list_request())?;
    let value = parse_rpc(&list)?;
    Ok(parse_tool_names(&value))
}

/// Call one tool by name with JSON arguments; returns the flattened text.
pub fn call_tool(
    http: &dyn Http,
    url: &str,
    token: &str,
    name: &str,
    arguments: &Value,
) -> Result<String, String> {
    let body = post_rpc(http, url, token, &tools_call_request(name, arguments))?;
    let value = parse_rpc(&body)?;
    parse_tool_text(&value).ok_or_else(|| {
        "MCP returned no text content — the tool may have failed silently.".to_string()
    })
}

pub fn post_json(http: &dyn Http, url: &str, token: &str, body: &str) -> Result<String, String> {
    post_rpc(http, url, token, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scripted double so connect/list runs without a network.
    struct FakeMcp;
    impl Http for FakeMcp {
        fn request(&self, request: HttpRequest) -> Result<String, String> {
            let body = request.body.unwrap_or_default();
            if body.contains("\"initialize\"") {
                return Ok(json!({
                    "jsonrpc": "2.0", "id": 1,
                    "result": {"protocolVersion": PROTOCOL_VERSION,
                               "serverInfo": {"name": "manicule", "version": "2.0"}}
                })
                .to_string());
            }
            if body.contains("\"tools/list\"") {
                return Ok(json!({
                    "jsonrpc": "2.0", "id": 2,
                    "result": {"tools": [
                        {"name": "search_posts", "description": "search X"},
                        {"name": "get_profile", "description": "profile stats"}
                    ]}
                })
                .to_string());
            }
            Err(format!("unexpected body: {body}"))
        }
    }

    struct Authless;
    impl Http for Authless {
        fn request(&self, _request: HttpRequest) -> Result<String, String> {
            Ok(json!({"jsonrpc": "2.0", "id": 1, "error": {"code": -32000,
                       "message": "The access token is invalid."}})
            .to_string())
        }
    }

    #[test]
    fn connect_lists_the_servers_tools() {
        let tools = connect_and_list_tools(&FakeMcp, DEFAULT_MCP_URL, "token").unwrap();
        assert_eq!(tools, vec!["search_posts", "get_profile"]);
    }

    #[test]
    fn auth_failures_surface_the_servers_message() {
        let error = connect_and_list_tools(&Authless, DEFAULT_MCP_URL, "bad").unwrap_err();
        assert!(error.contains("access token is invalid"), "{error}");
    }

    #[test]
    fn non_json_replies_explain_themselves() {
        let error = parse_rpc("<html>login page</html>").unwrap_err();
        assert!(error.contains("non-JSON"), "{error}");
        assert!(error.contains("login page"), "{error}");
    }

    #[test]
    fn tool_call_requests_carry_name_and_arguments() {
        let body = tools_call_request("search_posts", &json!({"query": "AI law"}));
        assert!(body.contains("\"tools/call\""));
        assert!(body.contains("search_posts"));
        assert!(body.contains("AI law"));
        let text = parse_tool_text(&json!({
            "content": [
                {"type": "text", "text": "first part"},
                {"type": "text", "text": "second part"}
            ]
        }))
        .unwrap();
        assert_eq!(text, "first part\nsecond part");
    }
}
