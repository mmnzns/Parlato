// Anthropic Messages API.
//
// Reference VoiceInk : LLMkit AnthropicLLMClient.swift + AIService.swift
// (case .anthropic).
// POST https://api.anthropic.com/v1/messages
// Headers:
//   x-api-key: {api_key}
//   anthropic-version: 2023-06-01
//   content-type: application/json
// Body:
//   {
//     "model": ...,
//     "system": system_prompt,
//     "messages": [{"role": "user", "content": user_message}],
//     "max_tokens": 4096,
//     "temperature": f32,
//     ["output_config": {"effort": "low"}]
//   }
// Response : { "content": [{"type":"text","text": "..."}], ... }

use anyhow::{anyhow, Result};
use async_trait::async_trait;
use serde_json::{json, Value};

use crate::enhancement::provider::{
    EnhancementRequest, EnhancementResponse, LLMProvider,
};

pub struct AnthropicProvider;

// VoiceInk 2.13 AIService.availableModels (.anthropic).
// Parlato : liste mise a jour d'apres platform.claude.com/docs (models
// overview, 2026-09). Haiku 5.5 remplace Haiku 4.5 (retraite annoncee au
// plus tot le 2026-10-15 ; Parla 517837b fait de meme). Un identifiant
// plus ancien reste possible via "identifiant personnalise".
// 2026-12-30 : Sonnet 5.6 et Opus 5.6 remplacent les 5.5.
const MODELS: &[&str] = &[
    "claude-haiku-5-5",
    "claude-sonnet-5-6",
    "claude-opus-5-6",
    "claude-fable-5-2",
];

const ANTHROPIC_VERSION: &str = "2023-06-01";
const DEFAULT_MAX_TOKENS: u32 = 4096;

/// Corps de la requete Messages. Parlato : aucun bloc "thinking" n'est
/// envoye (Sonnet / Opus 5.6 repondent 400 a `{type: disabled}`).
fn request_body(req: &EnhancementRequest) -> Value {
    let mut body = json!({
        "model": req.model,
        "system": req.system_prompt,
        "messages": [{"role": "user", "content": req.user_message}],
        "max_tokens": DEFAULT_MAX_TOKENS,
    });
    // Parlato : les Claude recents refusent toute temperature non par
    // defaut (400) ; service::temperature_for renvoie alors None.
    if let Some(temperature) = req.temperature {
        body["temperature"] = json!(temperature);
    }
    if let Some(effort) = req.reasoning.effort.as_ref() {
        body["output_config"] = json!({ "effort": effort });
    }
    body
}

#[async_trait]
impl LLMProvider for AnthropicProvider {
    fn id(&self) -> &'static str {
        "anthropic"
    }
    fn label(&self) -> &'static str {
        "Anthropic"
    }
    fn default_models(&self) -> &'static [&'static str] {
        MODELS
    }
    fn default_model(&self) -> &'static str {
        "claude-haiku-5-5"
    }
    fn endpoint(&self) -> &'static str {
        "https://api.anthropic.com/v1/messages"
    }

    /// Parlato : liste des modeles, sans cout.
    async fn verify_api_key(&self, api_key: &str) -> Result<()> {
        super::openai_compat::check_key(
            "https://api.anthropic.com/v1/models",
            &[
                ("x-api-key", api_key),
                ("anthropic-version", ANTHROPIC_VERSION),
            ],
        )
        .await
    }

    async fn chat_completion(
        &self,
        api_key: &str,
        req: &EnhancementRequest,
    ) -> Result<EnhancementResponse> {
        let body = request_body(req);

        let client = crate::transcription::cloud::http::shared_client();

        let resp = client
            .post(self.endpoint())
            .timeout(req.timeout)
            .header("x-api-key", api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    anyhow!("timeout: {e}")
                } else if e.is_connect() {
                    anyhow!("network_error: {e}")
                } else {
                    anyhow!("http: {e}")
                }
            })?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            let truncated: String = body.chars().take(500).collect();
            if status.as_u16() == 429 {
                return Err(anyhow!("rate_limit ({status}): {truncated}"));
            }
            if status.is_server_error() {
                return Err(anyhow!("server_error ({status}): {truncated}"));
            }
            return Err(anyhow!("http {status}: {truncated}"));
        }

        let json: Value = resp.json().await.map_err(|e| anyhow!("json parse: {e}"))?;
        // Concatene tous les blocs content de type text (VoiceInk ne prend que
        // le premier mais Anthropic peut en renvoyer plusieurs).
        let mut out = String::new();
        if let Some(arr) = json.get("content").and_then(|v| v.as_array()) {
            for item in arr {
                if item.get("type").and_then(|v| v.as_str()) == Some("text") {
                    if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
                        out.push_str(t);
                    }
                }
            }
        }
        if out.is_empty() {
            return Err(anyhow!("reponse Anthropic sans content.text"));
        }
        Ok(EnhancementResponse { text: out })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enhancement::provider::ReasoningConfig;

    fn request(effort: Option<&str>) -> EnhancementRequest {
        EnhancementRequest {
            system_prompt: "s".into(),
            user_message: "u".into(),
            model: "m".into(),
            temperature: None,
            reasoning: ReasoningConfig {
                effort: effort.map(Into::into),
                extra_body: None,
            },
            timeout: std::time::Duration::from_secs(1),
            endpoint_override: None,
        }
    }

    #[test]
    fn effort_goes_in_output_config_without_thinking_or_sampling() {
        let body = request_body(&request(Some("low")));
        assert_eq!(body["output_config"]["effort"], "low");
        for key in ["thinking", "temperature", "top_p", "top_k", "reasoning_effort"] {
            assert!(body.get(key).is_none(), "{key}");
        }
    }

    #[test]
    fn no_effort_leaves_the_body_as_before() {
        let body = request_body(&request(None));
        assert!(body.get("output_config").is_none());
        assert!(body.get("thinking").is_none());
    }
}
