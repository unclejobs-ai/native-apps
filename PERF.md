# PERF — Frame tracer

Release build, off-screen (Metal headless renderer, 1280×800 @2x), Apple Silicon. Each result is the median of 3 runs. Produced by `cargo test --release -p frame --test perf` (apps/frame/tests/perf.rs); later app PRs reuse `native_core::perf`.

| Measure | Budget | Result (median of 3) | Verdict |
|---|---|---|---|
| Cold start → first frame | ≤ 500 ms | 275 ms | PASS |
| Frame time p95, scrolling | ≤ 8.3 ms | 1.47 ms | PASS |
| Frame time p95, typing | ≤ 8.3 ms | 1.39 ms | PASS |
| Key-to-glyph p95, Hangul IME | ≤ 16 ms | 8.57 ms (p50 7.51) | PASS |
| Idle RAM after first frame | record | 77 MB | recorded |
| 10k-line doc: fresh process → first frame | ≤ 500 ms | 250 ms | PASS |
| 10k-line doc: RAM | record | 231 MB | recorded |

Raw runs: cold [360, 275, 94] · idle MB [77, 77, 76] · 10k ms [250, 276, 243] · 10k MB [231, 234, 230] · scroll p95 [1.43, 1.90, 1.47] · typing p95 [1.34, 1.59, 1.39] · key p95 [8.02, 10.95, 8.57]

## What each number covers
- Cold start: spawn a fresh process → first frame rendered on the GPU and read back. Headless, so a real window's window-server handshake is not included.
- Frame time: layout + paint of one frame (`window.draw`) while the page scrolls 40 px per frame (400-line doc) and while the search field changes.
- Key-to-glyph: one Hangul IME keystroke as marked text → frame drawn and rendered on the GPU with readback (an upper bound of on-screen latency).
- RAM: resident set of the cold-start process after its first frame.
