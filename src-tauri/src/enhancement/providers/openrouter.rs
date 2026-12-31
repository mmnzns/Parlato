// OpenRouter chat completions.
//
// Reference VoiceInk : AIService.swift (case .openRouter) - baseURL
// https://openrouter.ai/api/v1/chat/completions.
// La liste de modeles est dynamique, fetched depuis /models cote VoiceInk.
// Ici on expose un modele par defaut et on laisse le user entrer librement.

use anyhow::Result;
use async_trait::async_trait;

use crate::enhancement::provider::{EnhancementRequest, EnhancementResponse, LLMProvider};

use super::openai_compat;

pub struct OpenRouterProvider;

// Parlato : slugs verifies sur openrouter.ai/api/v1/models (2026-09).
// L'ancien anthropic/claude-sonnet-4-6 n'existait pas (le slug utilise des points).
// 2026-12-30 : Sonnet / Opus 5.6, 6.2 Sol et Mistral Large 4 ajoutes ; les
// modeles remplaces, 3.8 Flash, 3.1 Pro Preview et Llama 4 Maverick sortent
// de la liste (un choix deja enregistre reste utilisable).
const MODELS: &[&str] = &[
    "openai/gpt-oss-120b",
    "anthropic/claude-haiku-5.5",
    "anthropic/claude-sonnet-5.6",
    "anthropic/claude-opus-5.6",
    "openai/gpt-6-luna",
    "openai/gpt-6.1-terra",
    "openai/gpt-6.2-sol",
    "google/gemini-4-hydrogen",
    "mistralai/mistral-large-4-0",
    "deepseek/deepseek-v4.1-flash",
    "qwen/qwen3.8-flash",
    "x-ai/grok-4.7",
];

#[async_trait]
impl LLMProvider for OpenRouterProvider {
    fn id(&self) -> &'static str {
        "openrouter"
    }
    fn label(&self) -> &'static str {
        "OpenRouter"
    }
    fn default_models(&self) -> &'static [&'static str] {
        MODELS
    }
    fn default_model(&self) -> &'static str {
        "openai/gpt-oss-120b"
    }
    fn endpoint(&self) -> &'static str {
        "https://openrouter.ai/api/v1/chat/completions"
    }

    /// Parlato : la liste des modeles d'OpenRouter est publique ; /key
    /// demande une cle valide.
    async fn verify_api_key(&self, api_key: &str) -> Result<()> {
        let auth = format!("Bearer {api_key}");
        openai_compat::check_key(
            "https://openrouter.ai/api/v1/key",
            &[("Authorization", auth.as_str())],
        )
        .await
    }

    async fn chat_completion(
        &self,
        api_key: &str,
        req: &EnhancementRequest,
    ) -> Result<EnhancementResponse> {
        openai_compat::chat_completion(self.endpoint(), api_key, req).await
    }
}
