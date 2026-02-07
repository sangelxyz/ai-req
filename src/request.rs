use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::custom_errors::{GeminiClientError, GeminiErrorResponse};
use crate::response::GeminiResponse;
use crate::shared::{Chat, GenerationConfig};

const GEMINI_ENDPOINT_BASE: &str = "https://generativelanguage.googleapis.com/v1beta/models";

#[derive(Debug, Serialize, Deserialize)]
pub struct RequestBuilder {
    #[serde(skip_serializing)]
    model_name: Option<String>,
    #[serde(skip_serializing)]
    api_key: Option<String>,
    pub contents: Vec<Chat>,
    #[serde(rename = "generationConfig")]
    pub generation_config: GenerationConfig,
}

impl RequestBuilder {
    pub fn new() -> Self {
        Self {
            model_name: None,
            api_key: None,
            contents: Vec::new(),
            generation_config: GenerationConfig::default(),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model_name = Some(model.into());
        self
    }

    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    pub fn user(mut self, text: impl Into<String>) -> Self {
        self.contents.push(Chat {
            role: crate::shared::Role::User,
            parts: vec![crate::shared::Part { text: text.into() }],
        });
        self
    }

    pub fn model(mut self, text: impl Into<String>) -> Self {
        self.contents.push(Chat {
            role: crate::shared::Role::Model,
            parts: vec![crate::shared::Part { text: text.into() }],
        });
        self
    }

    pub fn generation_config(mut self, config: GenerationConfig) -> Self {
        self.generation_config = config;
        self
    }

    pub fn build(self) -> Self {
        self
    }

    pub async fn send(self, client: &Client) -> Result<GeminiResponse, GeminiClientError> {
        let model = self
            .model_name
            .as_ref()
            .map(|s| s.as_str())
            .unwrap_or("gemini-2.0-flash-exp");
        let api_key = self.api_key.as_ref().ok_or_else(|| GeminiClientError::MissingApiKey)?;

        let url = format!("{}/{}:generateContent", GEMINI_ENDPOINT_BASE, model);
        println!("{}", serde_json::to_string(&self).unwrap());
        let response = client
            .post(&url)
            .header("x-goog-api-key", api_key.as_str())
            .header("Content-Type", "application/json")
            .json(&self)
            .send()
            .await?;

        if !response.status().is_success() {
            let err = response.json::<GeminiErrorResponse>().await?;
            return Err(GeminiClientError::Api {
                code: err.error.code,
                message: err.error.message,
            });
        }

        Ok(response.json::<GeminiResponse>().await?)
    }
}
