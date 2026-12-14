//! The Crewboard token lives in the macOS login Keychain, never in the repo.
//!
//! Save it once (the value is typed at the prompt, not on the command line):
//! `security add-generic-password -U -s ai.unclejobs.crewboard -a X-Crewboard-Token -w`

use std::process::Command;

use crate::api::Token;

pub const SERVICE: &str = "ai.unclejobs.crewboard";
pub const ACCOUNT: &str = "X-Crewboard-Token";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum KeychainError {
    #[error(
        "No Crewboard token in Keychain (service {SERVICE}). Save it with security add-generic-password."
    )]
    Missing,
    #[error("Keychain could not be read: {0}")]
    Unavailable(String),
}

/// Read the token. The value is never logged.
///
/// # Errors
/// [`KeychainError::Missing`] when no item exists; `Unavailable` otherwise.
pub fn read_token() -> Result<Token, KeychainError> {
    let out = Command::new("/usr/bin/security")
        .args(["find-generic-password", "-s", SERVICE, "-a", ACCOUNT, "-w"])
        .output()
        .map_err(|e| KeychainError::Unavailable(e.to_string()))?;
    if !out.status.success() {
        return Err(KeychainError::Missing);
    }
    let value = String::from_utf8(out.stdout)
        .map_err(|_| KeychainError::Unavailable("token is not UTF-8".into()))?;
    let value = value.trim();
    if value.is_empty() {
        Err(KeychainError::Missing)
    } else {
        Ok(Token::new(value))
    }
}
