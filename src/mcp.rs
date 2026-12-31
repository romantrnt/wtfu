use crate::store::Store;
use anyhow::Result;
use serde_json::{Value, json};
use std::io::{BufRead, stdin};

fn reply(req: Value) -> Option<Value> {
    let id = req.get("id")?;
    let err = |code: i32, msg: &str| {
        Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":msg}}))
    };
    if req["jsonrpc"] != "2.0" {
        return err(-32600, "Invalid request");
    }
    let result = match req["method"].as_str()? {
        "initialize" => {
            json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"wtfu","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => {
            json!({"tools":[{"name":"stop_alarm","description":"Dismiss ringing WTFU alarms if explicitly enabled. Ask the user first.","inputSchema":{"type":"object","properties":{},"additionalProperties":false}}]})
        }
        "tools/call" => {
            let p = &req["params"];
            if p["name"] != "stop_alarm" || p.get("arguments").is_some_and(|v| v != &json!({})) {
                return err(-32602, "Invalid tool or arguments");
            }
            let r = Store::open().and_then(|s| s.control(true, true, None));
            json!({"isError":r.is_err(),"content":[{"type":"text","text":r.unwrap_or_else(|e|e.to_string())}]})
        }
        _ => return err(-32601, "Method not found"),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub fn serve() -> Result<()> {
    for line in stdin().lock().lines() {
        let result = match serde_json::from_str(&line?) {
            Ok(req) => reply(req),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(v) = result {
            println!("{v}")
        }
    }
    Ok(())
}
