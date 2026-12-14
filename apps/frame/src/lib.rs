//! Frame: an Explorer-like reader for Crewboard's Library. This tracer opens
//! one Library item over Crewboard's HTTP API as native Markdown text, with an
//! Original / 한국어 toggle served by Crewboard's translate endpoint.

pub mod doc;
pub mod view;

use native_core::shell::AppSpec;

/// The window Frame opens.
pub const SPEC: AppSpec = AppSpec {
    theme: &native_ds::FRAME,
    title: "Frame",
    width: 1280.0,
    height: 800.0,
};
