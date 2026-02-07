use serde::Deserialize;

use std::{error::Error, fmt};

#[derive(Debug)]
pub enum GeminiClientError {
    /// Network / reqwest error
    Http(reqwest::Error),

    /// Gemini returned a structured API error
    Api { code: u16, message: String },

    /// No candidates in response
    NoCandidates,

    /// No text in response
    NoText,

    /// API key not set
    MissingApiKey,

    /// JSON parse error (model returned invalid JSON)
    Json(serde_json::Error),
}

impl fmt::Display for GeminiClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GeminiClientError::Http(e) => write!(f, "HTTP error: {}", e),
            GeminiClientError::Api { code, message } => {
                write!(f, "Gemini API error {}: {}", code, message)
            }
            GeminiClientError::NoCandidates => write!(f, "No candidates returned"),
            GeminiClientError::NoText => write!(f, "No text returned"),
            GeminiClientError::MissingApiKey => write!(f, "API key not set"),
            GeminiClientError::Json(e) => write!(f, "JSON parse error: {}", e),
        }
    }
}

impl Error for GeminiClientError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            GeminiClientError::Http(e) => Some(e),
            GeminiClientError::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for GeminiClientError {
    fn from(err: reqwest::Error) -> Self {
        GeminiClientError::Http(err)
    }
}

impl From<serde_json::Error> for GeminiClientError {
    fn from(err: serde_json::Error) -> Self {
        GeminiClientError::Json(err)
    }
}

#[derive(Debug, Deserialize)]
pub struct GeminiErrorResponse {
    pub error: GeminiError,
}

#[derive(Debug, Deserialize)]
pub struct GeminiError {
    pub code: u16,
    pub message: String,
}
