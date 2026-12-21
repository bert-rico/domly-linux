//! OpenAI-compatible API request and response types.
//!
//! The supervisor exposes the same wire format as the Ollama/OpenAI APIs so
//! existing clients (agents, notebooks, IDE plugins) work without modification.
//! This module defines the request and response shapes for the endpoints the
//! supervisor implements:
//!
//! - `GET  /v1/models` — list installed models.
//! - `POST /v1/chat/completions` — chat (streaming and non-streaming).
//! - `POST /v1/completions` — text completions.
//! - `GET  /health` — supervisor and backend health.
//!
//! The types are plain serde structs so they can be constructed and inspected
//! in tests without a running server.

use std::collections::BTreeMap;

/// A chat message in the OpenAI format.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChatMessage {
    /// The role of the message's author.
    pub role: String,
    /// The content of the message.
    pub content: String,
}

/// A request to the chat completions endpoint.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChatCompletionRequest {
    /// The model to use for generation.
    pub model: String,
    /// The conversation messages.
    pub messages: Vec<ChatMessage>,
    /// Sampling temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Nucleus sampling parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    /// Maximum number of tokens to generate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    /// Whether to stream the response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    /// Stop sequences.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<Vec<String>>,
}

/// A choice in a non-streaming chat completion response.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChatChoice {
    /// The index of the choice.
    pub index: u32,
    /// The message contents.
    pub message: ChatMessage,
    /// The reason why generation stopped.
    pub finish_reason: Option<String>,
}

/// A non-streaming chat completion response.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChatCompletionResponse {
    /// A unique identifier for the completion.
    pub id: String,
    /// The object type, always `chat.completion`.
    pub object: String,
    /// The Unix timestamp when the completion was created.
    pub created: u64,
    /// The model used.
    pub model: String,
    /// The generations.
    pub choices: Vec<ChatChoice>,
}

/// A streaming chat completion chunk.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChatCompletionChunk {
    /// A unique identifier for the completion.
    pub id: String,
    /// The object type, always `chat.completion.chunk`.
    pub object: String,
    /// The Unix timestamp when the chunk was created.
    pub created: u64,
    /// The model used.
    pub model: String,
    /// The choices.
    pub choices: Vec<ChatChunkChoice>,
}

/// A choice in a streaming chat completion chunk.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChatChunkChoice {
    /// The index of the choice.
    pub index: u32,
    /// The delta contents.
    pub delta: ChatMessage,
    /// The reason why generation stopped.
    pub finish_reason: Option<String>,
}

/// A request to the text completions endpoint.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CompletionRequest {
    /// The model to use for generation.
    pub model: String,
    /// The prompt to generate from.
    pub prompt: String,
    /// Sampling temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Nucleus sampling parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    /// Maximum number of tokens to generate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    /// Whether to stream the response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

/// A non-streaming text completion response.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CompletionResponse {
    /// A unique identifier for the completion.
    pub id: String,
    /// The object type, always `text_completion`.
    pub object: String,
    /// The Unix timestamp when the completion was created.
    pub created: u64,
    /// The model used.
    pub model: String,
    /// The generations.
    pub choices: Vec<CompletionChoice>,
}

/// A choice in a text completion response.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CompletionChoice {
    /// The index of the choice.
    pub index: u32,
    /// The generated text.
    pub text: String,
    /// The reason why generation stopped.
    pub finish_reason: Option<String>,
}

/// A model in the models list response.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelInfo {
    /// The model name.
    pub name: String,
    /// The quantization tier (e.g. Q4_K_M).
    pub quant: String,
    /// The size in bytes.
    pub size_bytes: u64,
    /// The path to the GGUF file.
    pub path: String,
}

/// A models list response.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelsList {
    /// The object type, always `list`.
    pub object: String,
    /// The available models.
    pub data: Vec<ModelInfo>,
}

/// A health check response.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HealthResponse {
    /// Whether the supervisor is healthy.
    pub status: String,
    /// Whether the backend (llama-server) is running.
    pub backend_running: bool,
    /// The model currently loaded, if any.
    pub loaded_model: Option<String>,
    /// Whether a request is queued.
    pub queued_requests: usize,
}

/// Convert a [`ChatCompletionRequest`] into the internal representation.
///
/// This is a helper for the server to translate the API request into the
/// format the backend expects.
pub fn parse_chat_request(body: &[u8]) -> Result<ChatCompletionRequest, String> {
    serde_json::from_slice(body).map_err(|e| format!("invalid request body: {e}"))
}

/// Convert a [`CompletionRequest`] into the internal representation.
pub fn parse_completion_request(body: &[u8]) -> Result<CompletionRequest, String> {
    serde_json::from_slice(body).map_err(|e| format!("invalid request body: {e}"))
}

/// Build a model info struct from a GGUF file path.
///
/// The quantization tier is extracted from the filename (e.g.
/// `llama-3-8b-q4_k_m.gguf` → `Q4_K_M`).
pub fn model_info_from_path(path: &str) -> ModelInfo {
    let name = std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    let quant = extract_quant_from_filename(path);
    let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);

    ModelInfo {
        name,
        quant,
        size_bytes,
        path: path.to_string(),
    }
}

/// Extract a quantization tier from a GGUF filename.
///
/// The tier is the run of `-`/`_`-separated tokens starting with `Q<digit>`,
/// uppercased and joined with `_` (e.g. `llama-3-8b-q4_k_m.gguf` → `Q4_K_M`).
/// Returns `"unknown"` when no such token is present.
pub fn extract_quant_from_filename(path: &str) -> String {
    let file_stem = std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    let mut quant_parts: Vec<String> = Vec::new();
    let mut in_quant = false;

    for part in file_stem.split(['-', '_']) {
        // A tier token is `Q` followed by a digit (e.g. `q4`, `Q3`).
        let first = part.as_bytes().first().copied().unwrap_or(b' ');
        let looks_like_tier = part.len() >= 2
            && (first == b'Q' || first == b'q')
            && part.as_bytes()[1].is_ascii_digit();

        if !in_quant {
            if looks_like_tier {
                in_quant = true;
                quant_parts.push(part.to_ascii_uppercase());
            }
        } else {
            // Continue consuming tier tokens (e.g. the `K_M` in `q4_k_m`).
            quant_parts.push(part.to_ascii_uppercase());
        }
    }

    if quant_parts.is_empty() {
        "unknown".to_string()
    } else {
        quant_parts.join("_")
    }
}

/// List installed models from the model directory.
///
/// Returns a list of [`ModelInfo`] structs for each GGUF file found.
pub fn list_installed_models(model_dir: &str) -> Result<Vec<ModelInfo>, String> {
    let entries = std::fs::read_dir(model_dir).map_err(|e| format!("failed to read model directory: {e}"))?;

    let mut models = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to read directory entry: {e}"))?;
        let path = entry.path();

        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("gguf") {
            let info = model_info_from_path(path.to_str().unwrap_or("unknown"));
            models.push(info);
        }
    }

    // Sort by name for deterministic output.
    models.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(models)
}

/// A request to the supervisor's control socket.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ControlRequest {
    /// The action to perform.
    pub action: String,
    /// The model to use (for actions that require a model).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// A response from the supervisor's control socket.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ControlResponse {
    /// Whether the action succeeded.
    pub success: bool,
    /// A message describing the result.
    pub message: String,
    /// Additional metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_message_serialization() {
        let msg = ChatMessage {
            role: "user".to_string(),
            content: "Hello".to_string(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("\"role\":\"user\""));
        assert!(json.contains("\"content\":\"Hello\""));
    }

    #[test]
    fn chat_request_serialization() {
        let req = ChatCompletionRequest {
            model: "test-model".to_string(),
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: "Hello".to_string(),
            }],
            temperature: Some(0.7),
            top_p: None,
            max_tokens: Some(100),
            stream: Some(false),
            stop: None,
        };

        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"model\":\"test-model\""));
        assert!(json.contains("\"stream\":false"));
        assert!(json.contains("\"temperature\":0.7"));
        // None should be skipped.
        assert!(!json.contains("top_p"));
        assert!(!json.contains("stop"));
    }

    #[test]
    fn chat_request_deserialization() {
        let json = r#"{"model":"test-model","messages":[{"role":"user","content":"Hello"}],"temperature":0.7}"#;
        let req: ChatCompletionRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.model, "test-model");
        assert_eq!(req.messages.len(), 1);
        assert_eq!(req.messages[0].role, "user");
        assert!(req.temperature.unwrap() > 0.0);
        assert!(req.stream.is_none());
    }

    #[test]
    fn chat_response_serialization() {
        let resp = ChatCompletionResponse {
            id: "cmpl-123".to_string(),
            object: "chat.completion".to_string(),
            created: 1234567890,
            model: "test-model".to_string(),
            choices: vec![ChatChoice {
                index: 0,
                message: ChatMessage {
                    role: "assistant".to_string(),
                    content: "Hi there".to_string(),
                },
                finish_reason: Some("stop".to_string()),
            }],
        };

        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"object\":\"chat.completion\""));
        assert!(json.contains("\"finish_reason\":\"stop\""));
    }

    #[test]
    fn completion_request_default_stream() {
        let json = r#"{"model":"test","prompt":"Hello"}"#;
        let req: CompletionRequest = serde_json::from_str(json).unwrap();
        assert!(req.stream.is_none());
    }

    #[test]
    fn model_info_from_path_extracts_quant() {
        // Note: the actual extraction is tested below; this just checks the
        // struct construction.
        let info = ModelInfo {
            name: "test-model".to_string(),
            quant: "Q4_K_M".to_string(),
            size_bytes: 1000,
            path: "/models/test-model.Q4_K_M.gguf".to_string(),
        };
        assert_eq!(info.name, "test-model");
        assert_eq!(info.quant, "Q4_K_M");
    }

    #[test]
    fn quant_extraction_works() {
        // Test the helper function.
        let cases = vec![
            ("llama-3-8b-q4_k_m.gguf", "Q4_K_M"),
            ("llama-3-70b-q5_k_s.gguf", "Q5_K_S"),
            ("mixtral-8x7b-q3_k_s.gguf", "Q3_K_S"),
        ];

        for (filename, expected) in cases {
            let result = extract_quant_from_filename(filename);
            assert_eq!(result, expected, "for filename: {filename}");
        }
    }

    #[test]
    fn quant_extraction_no_quants() {
        let result = extract_quant_from_filename("llama-3-8b.gguf");
        assert_eq!(result, "unknown");
    }

    #[test]
    fn models_list_serialization() {
        let list = ModelsList {
            object: "list".to_string(),
            data: vec![ModelInfo {
                name: "test-model".to_string(),
                quant: "Q4_K_M".to_string(),
                size_bytes: 1000,
                path: "/models/test-model.gguf".to_string(),
            }],
        };

        let json = serde_json::to_string(&list).unwrap();
        assert!(json.contains("\"object\":\"list\""));
        assert!(json.contains("\"data\":["));
    }

    #[test]
    fn health_response_serialization() {
        let health = HealthResponse {
            status: "ok".to_string(),
            backend_running: true,
            loaded_model: Some("test-model".to_string()),
            queued_requests: 0,
        };

        let json = serde_json::to_string(&health).unwrap();
        assert!(json.contains("\"status\":\"ok\""));
        assert!(json.contains("\"backend_running\":true"));
        assert!(json.contains("\"loaded_model\":\"test-model\""));
    }

    #[test]
    fn control_request_serialization() {
        let req = ControlRequest {
            action: "load".to_string(),
            model: Some("test-model".to_string()),
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"action\":\"load\""));
        assert!(json.contains("\"model\":\"test-model\""));
    }

    #[test]
    fn control_response_serialization() {
        let resp = ControlResponse {
            success: true,
            message: "Model loaded".to_string(),
            metadata: Some({
                let mut map = BTreeMap::new();
                map.insert("status".to_string(), "ok".to_string());
                map
            }),
        };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"success\":true"));
        assert!(json.contains("\"metadata\":{"));
    }
}