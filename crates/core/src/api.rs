//! Crewboard HTTP API client (loopback only, `X-Crewboard-Token`).

use std::{fmt, time::Duration};

use serde::{Deserialize, Serialize};

/// Crewboard's default address.
pub const DEFAULT_BASE: &str = "http://127.0.0.1:3700";
const TOKEN_HEADER: &str = "X-Crewboard-Token";

/// The Crewboard token. Its `Debug` never shows the value.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
    fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

/// Why a call failed. Messages are written for the screen (cause + recovery).
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ApiError {
    #[error("Crewboard refused the token (401). Re-save it in Keychain.")]
    Unauthorized,
    #[error("Not found in Crewboard (404).")]
    NotFound,
    #[error("Crewboard answered {0}.")]
    Status(u16),
    #[error("Crewboard is not reachable: {0}")]
    Transport(String),
    #[error("Crewboard sent something unexpected: {0}")]
    Decode(String),
}

/// One Library document as `GET /api/library/doc` returns it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct LibraryDoc {
    pub doc: DocMeta,
    pub kind: String,
    pub body: String,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default)]
    pub headings: Vec<Heading>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct DocMeta {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub root_label: String,
    #[serde(default)]
    pub rel_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Heading {
    pub level: u8,
    pub text: String,
    #[serde(default)]
    pub slug: String,
}

/// One block to translate.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Block {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Serialize)]
struct TranslateRequest<'a> {
    target_lang: &'a str,
    blocks: &'a [Block],
}

/// `POST /api/media/translate` answer (fields this app reads).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Translation {
    pub target_lang: String,
    #[serde(default)]
    pub model: String,
    pub results: Vec<Block>,
}

/// A blocking client. Call it off the UI thread.
#[derive(Debug, Clone)]
pub struct Client {
    base: String,
    token: Option<Token>,
    agent: ureq::Agent,
}

impl Client {
    pub fn new(base: impl Into<String>, token: Option<Token>) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            base: base.into().trim_end_matches('/').to_owned(),
            token,
            agent,
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    /// `GET /api/library/doc?id=`.
    ///
    /// # Errors
    /// [`ApiError`] for transport, status or decode failures.
    pub fn library_doc(&self, id: &str) -> Result<LibraryDoc, ApiError> {
        let url = format!("{}/api/library/doc", self.base);
        let mut request = self.agent.get(&url).query("id", id);
        if let Some(token) = &self.token {
            request = request.header(TOKEN_HEADER, token.expose());
        }
        decode(request.call())
    }

    /// `POST /api/media/translate`.
    ///
    /// # Errors
    /// [`ApiError`] for transport, status or decode failures.
    pub fn translate(&self, target_lang: &str, blocks: &[Block]) -> Result<Translation, ApiError> {
        let url = format!("{}/api/media/translate", self.base);
        let mut request = self.agent.post(&url);
        if let Some(token) = &self.token {
            request = request.header(TOKEN_HEADER, token.expose());
        }
        decode(request.send_json(TranslateRequest {
            target_lang,
            blocks,
        }))
    }
}

fn decode<T: serde::de::DeserializeOwned>(
    result: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<T, ApiError> {
    let mut response = result.map_err(|e| ApiError::Transport(e.to_string()))?;
    match response.status().as_u16() {
        200..=299 => response
            .body_mut()
            .read_json::<T>()
            .map_err(|e| ApiError::Decode(e.to_string())),
        401 | 403 => Err(ApiError::Unauthorized),
        404 => Err(ApiError::NotFound),
        code => Err(ApiError::Status(code)),
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::*;
    use crate::mock::{MockCrewboard, sample_doc};

    #[test]
    fn reads_a_library_doc_with_the_token() {
        let server = MockCrewboard::start("secret");
        let client = Client::new(server.base(), Some(Token::new("secret")));
        let doc = client.library_doc("doc-1").unwrap();
        assert_eq!(doc, sample_doc());
        assert_eq!(server.hits("/api/library/doc"), 1);
    }

    #[test]
    fn wrong_token_and_missing_doc_are_named() {
        let server = MockCrewboard::start("secret");
        let bad = Client::new(server.base(), Some(Token::new("nope")));
        assert_eq!(bad.library_doc("doc-1"), Err(ApiError::Unauthorized));
        let good = Client::new(server.base(), Some(Token::new("secret")));
        assert_eq!(good.library_doc("missing"), Err(ApiError::NotFound));
    }

    #[test]
    fn translates_blocks_in_order() {
        let server = MockCrewboard::start("secret");
        let client = Client::new(server.base(), Some(Token::new("secret")));
        let blocks = [
            Block {
                id: "0".into(),
                text: "Hello".into(),
            },
            Block {
                id: "1".into(),
                text: "World".into(),
            },
        ];
        let t = client.translate("ko", &blocks).unwrap();
        assert_eq!(t.results.len(), 2);
        assert_eq!(t.results[0].text, "[ko] Hello");
    }

    #[test]
    fn unreachable_server_is_a_transport_error() {
        let client = Client::new("http://127.0.0.1:9", None);
        assert!(matches!(
            client.library_doc("x"),
            Err(ApiError::Transport(_))
        ));
    }

    #[test]
    fn token_debug_is_redacted() {
        assert_eq!(format!("{:?}", Token::new("abc")), "Token(<redacted>)");
    }
}
