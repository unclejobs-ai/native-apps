# folio-runner (stub)

Runs one Folio block (shell, Python, JavaScript) and returns stdout, stderr and the exit code.
This crate is a stub: `run` returns `RunError::NotBuilt`. The types are fixed so the Folio app can be written against them.

## Sandbox plan
1. One child process per run, started with `sandbox-exec` and a deny-by-default profile: no network, read-only system paths, write access only to a fresh temp folder that is deleted afterwards.
2. Hard limits: wall clock (`timeout_ms`, then SIGKILL of the process group), CPU via `setrlimit(RLIMIT_CPU)`, memory via `RLIMIT_AS`, output capped at 1 MiB per stream.
3. Environment cleared; only `PATH`, `HOME` (the temp folder) and `LANG` are set. No Keychain, no Crewboard token.
4. Results go back to Crewboard through the core API client, never by writing into the user's folders.
5. Later: a WASI runtime for JavaScript and Python so the same block runs without a system interpreter.
