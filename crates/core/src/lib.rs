//! Shared core for the native apps: the app shell, the Crewboard HTTP client,
//! deep links, settings and the perf helpers every app's perf test reuses.
//!
//! Crewboard stays the hub and source of truth; apps only read and write
//! through its HTTP API on loopback.

pub mod api;
pub mod deeplink;
#[cfg(feature = "test-support")]
pub mod headless;
pub mod keychain;
#[cfg(feature = "test-support")]
pub mod mock;
pub mod perf;
pub mod settings;
pub mod shell;
