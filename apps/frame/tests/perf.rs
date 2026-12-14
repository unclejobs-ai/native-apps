//! Frame perf, off-screen (Metal headless renderer, no window shown).
//! Run in release: `cargo test --release -p frame --test perf`.
//! Writes `PERF.md` at the workspace root; every measure is the median of 3 runs.
//!
//! What each number covers:
//! - cold start: spawn a fresh process → first frame rendered on the GPU and
//!   read back (headless; the window-server handshake of a real window is not in it).
//! - frame time: layout + paint of one frame (`window.draw`) while the page
//!   scrolls 40 px per frame, and while keys go into the search field.
//! - key-to-glyph: one Hangul IME keystroke (marked text) → frame drawn and
//!   rendered on the GPU with the glyph in it (readback included, so an upper bound).
//! - idle RAM: resident memory of the cold-start process after its first frame.
//! - 10k-line doc: fresh process → first frame of a 10 000-line document, and its RAM.

use std::time::Instant;

use frame::view::FrameView;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Entity, EntityInputHandler as _, Focusable as _,
    HeadlessAppContext, point, px,
};
use native_core::perf::{self, Row};
use native_core::{headless, mock};
use native_ds::{FRAME, Mode};

const SIZE: (f32, f32) = (1280., 800.);
const RUNS: usize = 3;

fn long_body(lines: usize) -> String {
    let mut out = String::with_capacity(lines * 64);
    let mut n = 0;
    while n < lines {
        let section = n / 10;
        out.push_str(&format!("## Section {section}\n\n"));
        out.push_str("Frame keeps every paragraph native: shaped once, laid out in a 680 column, painted on the GPU.\n\n");
        out.push_str("- one list item\n- 두 번째 항목은 한국어입니다\n\n");
        out.push_str("```rust\nlet x = 1;\n```\n\n");
        n += 10;
    }
    out
}

fn open(
    cx: &mut HeadlessAppContext,
    body: Option<String>,
) -> Result<(AnyWindowHandle, Entity<FrameView>), String> {
    let doc = body.map_or_else(mock::sample_doc, |b| mock::sample_doc_with_body(&b));
    let opened = headless::open(cx, &FRAME, Mode::Light, SIZE, move |window, cx| {
        cx.new(|cx| FrameView::with_doc(&FRAME, Mode::Light, doc, window, cx))
    })?;
    cx.run_until_parked();
    Ok(opened)
}

/// Child process: open, render the first frame, report RSS, exit.
fn child(role: &str) -> Result<(), String> {
    let body = (role == "cold-10k").then(|| long_body(10_000));
    let mut cx = headless::context();
    let (window, _) = open(&mut cx, body)?;
    headless::render(&mut cx, window)?;
    let rss = perf::own_rss_kib().unwrap_or(0);
    println!("READY {rss}");
    Ok(())
}

fn frame_times(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    view: &Entity<FrameView>,
) -> Result<(Vec<f64>, Vec<f64>), String> {
    let mut scroll = Vec::new();
    for i in 0..240 {
        let y = 40.0 * f32::from(u8::try_from(i % 200).unwrap_or(0));
        cx.update(|cx| {
            view.read(cx)
                .scroll_handle()
                .set_offset(point(px(0.), px(-y)))
        });
        let t = Instant::now();
        headless::draw(cx, window)?;
        scroll.push(perf::ms_since(t));
    }
    let input = cx.update(|cx| view.read(cx).search().clone());
    cx.update_window(window, |_, window, cx| {
        window.focus(&input.focus_handle(cx), cx)
    })
    .map_err(|e| e.to_string())?;
    let mut typing = Vec::new();
    for i in 0..120 {
        let text = if i % 20 == 0 {
            String::new()
        } else {
            "frame".chars().cycle().take(i % 20).collect()
        };
        cx.update_window(window, |_, window, cx| {
            input.update(cx, |s, cx| s.set_value(text, window, cx))
        })
        .map_err(|e| e.to_string())?;
        let t = Instant::now();
        headless::draw(cx, window)?;
        typing.push(perf::ms_since(t));
    }
    Ok((scroll, typing))
}

fn key_to_glyph(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    view: &Entity<FrameView>,
) -> Result<Vec<f64>, String> {
    let input = cx.update(|cx| view.read(cx).search().clone());
    cx.update_window(window, |_, window, cx| {
        window.focus(&input.focus_handle(cx), cx)
    })
    .map_err(|e| e.to_string())?;
    let steps = ["ㅋ", "크", "클", "클ㄹ", "클리", "클립"];
    let mut out = Vec::new();
    for round in 0..10 {
        cx.update_window(window, |_, window, cx| {
            input.update(cx, |s, cx| s.set_value("", window, cx))
        })
        .map_err(|e| e.to_string())?;
        headless::draw(cx, window)?;
        for step in steps {
            let t = Instant::now();
            cx.update_window(window, |_, window, cx| {
                input.update(cx, |s, cx| {
                    s.replace_and_mark_text_in_range(None, step, None, window, cx)
                });
            })
            .map_err(|e| e.to_string())?;
            headless::render(cx, window)?;
            if round > 0 {
                out.push(perf::ms_since(t));
            }
        }
    }
    Ok(out)
}

fn main() -> Result<(), String> {
    if let Ok(role) = std::env::var("NATIVE_PERF_CHILD") {
        return child(&role);
    }
    let (mut cold, mut idle, mut big_ms, mut big_rss) = (vec![], vec![], vec![], vec![]);
    let (mut scroll_p95, mut typing_p95, mut key_p95, mut key_p50) =
        (vec![], vec![], vec![], vec![]);
    for _ in 0..RUNS {
        let (ms, rss) = perf::cold_start("cold")?;
        cold.push(ms);
        idle.push(rss.trim().parse::<f64>().unwrap_or(0.0) / 1024.0);
        let (ms, rss) = perf::cold_start("cold-10k")?;
        big_ms.push(ms);
        big_rss.push(rss.trim().parse::<f64>().unwrap_or(0.0) / 1024.0);

        let mut cx = headless::context();
        let (window, view) = open(&mut cx, Some(long_body(400)))?;
        headless::draw(&mut cx, window)?;
        let (scroll, typing) = frame_times(&mut cx, window, &view)?;
        scroll_p95.push(perf::stats(&scroll).p95);
        typing_p95.push(perf::stats(&typing).p95);
        let keys = key_to_glyph(&mut cx, window, &view)?;
        let s = perf::stats(&keys);
        key_p95.push(s.p95);
        key_p50.push(s.p50);
    }
    let m = perf::median;
    let row = |measure: &str, budget: &str, result: String, pass: Option<bool>| Row {
        measure: measure.into(),
        budget: budget.into(),
        result,
        pass,
    };
    let rows = [
        row(
            "Cold start → first frame",
            "≤ 500 ms",
            format!("{:.0} ms", m(&cold)),
            Some(m(&cold) <= 500.0),
        ),
        row(
            "Frame time p95, scrolling",
            "≤ 8.3 ms",
            format!("{:.2} ms", m(&scroll_p95)),
            Some(m(&scroll_p95) <= 8.3),
        ),
        row(
            "Frame time p95, typing",
            "≤ 8.3 ms",
            format!("{:.2} ms", m(&typing_p95)),
            Some(m(&typing_p95) <= 8.3),
        ),
        row(
            "Key-to-glyph p95, Hangul IME",
            "≤ 16 ms",
            format!("{:.2} ms (p50 {:.2})", m(&key_p95), m(&key_p50)),
            Some(m(&key_p95) <= 16.0),
        ),
        row(
            "Idle RAM after first frame",
            "record",
            format!("{:.0} MB", m(&idle)),
            None,
        ),
        row(
            "10k-line doc: fresh process → first frame",
            "≤ 500 ms",
            format!("{:.0} ms", m(&big_ms)),
            Some(m(&big_ms) <= 500.0),
        ),
        row(
            "10k-line doc: RAM",
            "record",
            format!("{:.0} MB", m(&big_rss)),
            None,
        ),
    ];
    let table = perf::table(&rows);
    let raw = format!(
        "cold {cold:.0?} · idle MB {idle:.0?} · 10k ms {big_ms:.0?} · 10k MB {big_rss:.0?} · scroll p95 {scroll_p95:.2?} · typing p95 {typing_p95:.2?} · key p95 {key_p95:.2?}"
    );
    print!("{table}\nraw: {raw}\n");
    let doc = format!(
        "# PERF — Frame tracer\n\nRelease build, off-screen (Metal headless renderer, 1280×800 @2x), Apple Silicon. Each result is the median of {RUNS} runs. \
Produced by `cargo test --release -p frame --test perf` (apps/frame/tests/perf.rs); later app PRs reuse `native_core::perf`.\n\n{table}\n\
Raw runs: {raw}\n\n## What each number covers\n\
- Cold start: spawn a fresh process → first frame rendered on the GPU and read back. Headless, so a real window's window-server handshake is not included.\n\
- Frame time: layout + paint of one frame (`window.draw`) while the page scrolls 40 px per frame (400-line doc) and while the search field changes.\n\
- Key-to-glyph: one Hangul IME keystroke as marked text → frame drawn and rendered on the GPU with readback (an upper bound of on-screen latency).\n\
- RAM: resident set of the cold-start process after its first frame.\n"
    );
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../PERF.md");
    std::fs::write(&path, doc).map_err(|e| e.to_string())?;
    let failed = rows.iter().filter(|r| r.pass == Some(false)).count();
    if failed > 0 {
        return Err(format!("{failed} perf budget(s) missed; see PERF.md"));
    }
    Ok(())
}
