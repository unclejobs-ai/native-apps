//! Folio's block runner. **Stub**: the sandbox plan is in `README.md`; this
//! crate only fixes the request and result types the Folio app will call.

/// A language a Folio block may run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Shell,
    Python,
    JavaScript,
}

/// One run request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub lang: Lang,
    pub source: String,
    /// Wall-clock limit in milliseconds.
    pub timeout_ms: u64,
}

/// What a run produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RunError {
    #[error("the sandboxed runner is not built yet (see folio-runner/README.md)")]
    NotBuilt,
}

/// Run a block in the sandbox.
///
/// # Errors
/// Always [`RunError::NotBuilt`] in this stub.
pub fn run(_request: &Run) -> Result<Output, RunError> {
    Err(RunError::NotBuilt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_says_it_is_not_built() {
        let request = Run {
            lang: Lang::Shell,
            source: "echo hi".into(),
            timeout_ms: 1000,
        };
        assert_eq!(run(&request), Err(RunError::NotBuilt));
    }
}
