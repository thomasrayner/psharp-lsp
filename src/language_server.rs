use lsp_types::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct Document {
    pub uri: String,
    pub text: String,
}

pub struct LanguageServer {
    documents: Arc<RwLock<HashMap<String, Document>>>,
}

impl LanguageServer {
    pub fn new() -> Self {
        Self {
            documents: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn handle_initialize(&self, _params: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                completion_provider: Some(CompletionOptions {
                    resolve_provider: Some(true),
                    trigger_characters: Some(vec![".".to_string(), "|".to_string()]),
                    ..Default::default()
                }),
                definition_provider: Some(OneOf::Left(true)),
                references_provider: Some(OneOf::Left(true)),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "P# Language Server".to_string(),
                version: Some("0.1.0".to_string()),
            }),
        })
    }

    pub async fn handle_did_open(&self, params: DidOpenTextDocumentParams) {
        let doc = Document {
            uri: params.text_document.uri.to_string(),
            text: params.text_document.text.clone(),
        };
        self.documents.write().await.insert(params.text_document.uri.to_string(), doc);
    }

    pub async fn handle_did_change(&self, params: DidChangeTextDocumentParams) {
        if let Some(change) = params.content_changes.first() {
            if let Some(doc) = self.documents.write().await.get_mut(&params.text_document.uri.to_string()) {
                if let Some(range) = change.range {
                    // Handle partial updates
                    doc.text.clone_from(&change.text);
                } else {
                    doc.text.clone_from(&change.text);
                }
            }
        }
    }

    pub async fn handle_hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri.to_string();
        let _line = params.text_document_position_params.position.line;
        let _character = params.text_document_position_params.position.character;

        let documents = self.documents.read().await;
        if let Some(_doc) = documents.get(&uri) {
            // TODO: Implement hover information
            return Ok(Some(Hover {
                contents: HoverContents::Markup(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: "P# Language Server".to_string(),
                }),
                range: None,
            }));
        }

        Ok(None)
    }

    pub async fn handle_completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let _uri = params.text_document_position.text_document.uri.to_string();

        let items = vec![
            // Keywords
            create_completion("let", "let x = "),
            create_completion("fn", "fn name(param) {\n\n}"),
            create_completion("if", "if condition {\n\n}"),
            create_completion("else", "else {\n\n}"),
            create_completion("while", "while condition {\n\n}"),
            create_completion("for", "for item in items {\n\n}"),
            create_completion("return", "return "),
            create_completion("break", "break"),
            create_completion("continue", "continue"),
            // Built-in functions
            create_completion("print", "print("),
            create_completion("len", "len("),
            create_completion("type", "type("),
            create_completion("range", "range("),
            create_completion("split", "split("),
            create_completion("join", "join("),
            create_completion("upper", "upper("),
            create_completion("lower", "lower("),
            create_completion("trim", "trim("),
            create_completion("reverse", "reverse("),
            create_completion("sum", "sum("),
            create_completion("min", "min("),
            create_completion("max", "max("),
            create_completion("sort", "sort("),
            create_completion("contains", "contains("),
            create_completion("replace", "replace("),
            create_completion("read_file", "read_file("),
            create_completion("write_file", "write_file("),
            create_completion("exec", "exec("),
            create_completion("exists", "exists("),
            create_completion("ls", "ls("),
            // Values
            create_completion("true", "true"),
            create_completion("false", "false"),
            create_completion("null", "null"),
        ];

        Ok(Some(CompletionResponse::Array(items)))
    }

    pub async fn handle_did_close(&self, params: DidCloseTextDocumentParams) {
        self.documents.write().await.remove(&params.text_document.uri.to_string());
    }
}

fn create_completion(label: &str, insert_text: &str) -> CompletionItem {
    CompletionItem {
        label: label.to_string(),
        kind: Some(CompletionItemKind::KEYWORD),
        insert_text: Some(insert_text.to_string()),
        ..Default::default()
    }
}
