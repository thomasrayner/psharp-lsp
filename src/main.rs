mod language_server;

use language_server::LanguageServer;
use lsp_types::*;
use serde_json::{json, from_value, to_value};
use std::io::{self, BufRead, Write};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let server = LanguageServer::new();
    
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut input_lock = stdin.lock();
    let mut output_lock = stdout.lock();
    
    let mut message_buffer = String::new();

    loop {
        message_buffer.clear();
        
        // Read headers
        loop {
            let mut line = String::new();
            input_lock.read_line(&mut line)?;
            
            if line == "\r\n" || line == "\n" {
                break;
            }
            
            if line.starts_with("Content-Length: ") {
                let len_str = line.strip_prefix("Content-Length: ").unwrap().trim();
                if let Ok(len) = len_str.parse::<usize>() {
                    let mut body = vec![0; len];
                    input_lock.read_exact(&mut body)?;
                    message_buffer = String::from_utf8(body)?;
                    break;
                }
            }
        }

        if message_buffer.is_empty() {
            continue;
        }

        match serde_json::from_str::<serde_json::Value>(&message_buffer) {
            Ok(message) => {
                if let Some(method) = message.get("method").and_then(|v| v.as_str()) {
                    let id = message.get("id").cloned();
                    let params = message.get("params").cloned();

                    let response = match method {
                        "initialize" => {
                            let params: InitializeParams = from_value(params.unwrap_or(json!({})))?;
                            let result = server.handle_initialize(params).await?;
                            json!({ "id": id, "result": to_value(result)? })
                        }
                        "textDocument/didOpen" => {
                            let params: DidOpenTextDocumentParams = from_value(params.unwrap_or(json!({})))?;
                            server.handle_did_open(params).await;
                            continue;
                        }
                        "textDocument/didChange" => {
                            let params: DidChangeTextDocumentParams = from_value(params.unwrap_or(json!({})))?;
                            server.handle_did_change(params).await;
                            continue;
                        }
                        "textDocument/didClose" => {
                            let params: DidCloseTextDocumentParams = from_value(params.unwrap_or(json!({})))?;
                            server.handle_did_close(params).await;
                            continue;
                        }
                        "textDocument/hover" => {
                            let params: HoverParams = from_value(params.unwrap_or(json!({})))?;
                            let result = server.handle_hover(params).await?;
                            json!({ "id": id, "result": result })
                        }
                        "textDocument/completion" => {
                            let params: CompletionParams = from_value(params.unwrap_or(json!({})))?;
                            let result = server.handle_completion(params).await?;
                            json!({ "id": id, "result": result })
                        }
                        "shutdown" => {
                            json!({ "id": id, "result": serde_json::Value::Null })
                        }
                        "exit" => {
                            break;
                        }
                        _ => continue,
                    };

                    let response_str = response.to_string();
                    let response_bytes = response_str.as_bytes();
                    let header = format!("Content-Length: {}\r\n\r\n", response_bytes.len());
                    
                    output_lock.write_all(header.as_bytes())?;
                    output_lock.write_all(response_bytes)?;
                    output_lock.flush()?;
                }
            }
            Err(_e) => {
                eprintln!("Failed to parse message: {}", message_buffer);
            }
        }
    }

    Ok(())
}
