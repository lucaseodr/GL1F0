//! Local, line-delimited MCP over stdin/stdout. Keep diagnostics off stdout.
mod tools;
use glifo::project::Session;
use serde_json::{Value, json};
use std::{
    env,
    io::{self, BufRead, Read, Write},
    path::PathBuf,
};

const MODERN: &str = "2026-07-28";
const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
fn rpc(request: Value, session: &mut Session) -> Option<Value> {
    let id = &request["id"];
    let err = |code: i32, message: &str| {
        Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}}))
    };
    let Some(method) = request["method"].as_str() else {
        return err(-32600, "Invalid request");
    };
    if request["jsonrpc"] != "2.0" {
        return err(-32600, "Invalid request");
    }
    if id.is_null() {
        return None;
    }
    let params = &request["params"];
    let meta = &params["_meta"];
    let version = &meta["io.modelcontextprotocol/protocolVersion"];
    let modern = !version.is_null() || method == "server/discover";
    if modern {
        if !version.is_string() || !meta["io.modelcontextprotocol/clientCapabilities"].is_object() {
            return err(-32602, "Missing protocol metadata");
        }
        if version != MODERN {
            return Some(
                json!({"jsonrpc":"2.0","id":id,"error":{"code":-32022,"message":"Unsupported protocol version","data":{"supported":[MODERN],"requested":version}}}),
            );
        }
    }
    let info = json!({"name":"glifo-studio","version":env!("CARGO_PKG_VERSION")});
    let mut result = match method {
        "server/discover" => json!({"supportedVersions":[MODERN],"capabilities":{"tools":{}}}),
        "initialize" if !modern => {
            let Some(requested) = params["protocolVersion"].as_str() else {
                return err(-32602, "Missing protocolVersion");
            };
            let selected = if LEGACY.contains(&requested) {
                requested
            } else {
                LEGACY[0]
            };
            json!({"protocolVersion":selected,"capabilities":{"tools":{}},"serverInfo":info})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools":tools::list()}),
        "tools/call" => {
            let Some(name) = params["name"].as_str() else {
                return err(-32602, "Missing tool name");
            };
            let Some(tool) = tools::list().into_iter().find(|t| t["name"] == name) else {
                return err(-32602, "Unknown tool");
            };
            let empty = json!({});
            let args = params.get("arguments").unwrap_or(&empty);
            match tools::call(session, name, args, &tool["inputSchema"]) {
                Ok(content) => json!({"content":[content],"isError":false}),
                Err(e) => json!({"content":[{"type":"text","text":e.to_string()}],"isError":true}),
            }
        }
        _ => return err(-32601, "Method not found"),
    };
    if modern {
        result["resultType"] = json!("complete");
        result["_meta"] = json!({"io.modelcontextprotocol/serverInfo":info})
    }
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let root = match &args[..] {
        [] => env::current_exe()?.with_file_name("Wallpapers"),
        [flag, path] if flag == "--workspace" => std::path::absolute(PathBuf::from(path))?,
        _ => return Err(io::Error::other("glifo-mcp [--workspace pasta]")),
    };
    let mut session = Session::open(root)?;
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        if input
            .by_ref()
            .take(2 * 1024 * 1024)
            .read_until(b'\n', &mut line)?
            == 0
        {
            break;
        }
        if !line.ends_with(b"\n") {
            return Err(io::Error::other("Mensagem incompleta ou maior que 2 MiB"));
        }
        let response = match serde_json::from_slice(&line) {
            Ok(request) => rpc(request, &mut session),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(value) = response {
            serde_json::to_writer(&mut out, &value)?;
            out.write_all(b"\n")?;
            out.flush()?;
        }
    }
    Ok(())
}
