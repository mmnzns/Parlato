// Gemini via shim OpenAI.
//
// Reference VoiceInk : AIService.swift (case .gemini) - baseURL
// https://generativelanguage.googleapis.com/v1beta/openai/chat/completions.

use anyhow::Result;
use async_trait::async_trait;

use crate::enhancement::provider::{EnhancementRequest, EnhancementResponse, LLMProvider};

use super::openai_compat;

pub struct GeminiProvider;

// VoiceInk 2.13 AIService.availableModels (.gemini), commits 304db11
// "Gemini 3.7 flash support" + 6afbd81.
// Parlato : 3.8 Flash ajoute, 2.5 Flash-Lite retire (reserve aux anciens
// utilisateurs), d'apres ai.google.dev/gemini-api/docs/models (2026-09).
// 2026-10-15 : 3.7 Flash et 3.5 Flash retires (deprecies le 2026-10-08,
// Google redirige les requetes vers un modele plus recent).
// 2026-12-30 : Helium ajoute ; 3.6 Flash, 3.1 Pro Preview et 3.1 Flash-Lite
// sortent de la liste.
const MODELS: &[&str] = &[
    "gemini-4-hydrogen",
    "gemini-helium",
    "gemini-3.8-flash",
    "gemini-3.5-flash-lite",
];

#[async_trait]
impl LLMProvider for GeminiProvider {
    fn id(&self) -> &'static str {
        "gemini"
    }
    fn label(&self) -> &'static str {
        "Google Gemini"
    }
    fn default_models(&self) -> &'static [&'static str] {
        MODELS
    }
    fn default_model(&self) -> &'static str {
        "gemini-4-hydrogen"
    }
    fn endpoint(&self) -> &'static str {
        "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"
    }

    async fn chat_completion(
        &self,
        api_key: &str,
        req: &EnhancementRequest,
    ) -> Result<EnhancementResponse> {
        openai_compat::chat_completion(self.endpoint(), api_key, req).await
    }
}
