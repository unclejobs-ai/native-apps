//! Off-screen shots of the Frame window (Metal headless renderer; no window
//! is shown or activated). Writes `shots/frame-{light,dark,ko-dark}.png` at the
//! workspace root. Run: `cargo test -p frame --test shots`.

use std::path::PathBuf;

use frame::view::FrameView;
use gpui_kit::AppContext as _;
use native_core::{headless, mock::sample_doc};
use native_ds::{FRAME, Mode};

const KO: &str = "# Frame이 읽는 법\n\nFrame은 크루보드 라이브러리 항목 하나를 열어 680 너비 단에 네이티브 글로 놓습니다. 웹 보기로 그리는 것은 없습니다.\n\n## 원문과 한국어\n\n머리줄의 전환은 문단마다 제자리에서 바꿉니다. 한국어 문단은 같은 자리에서 바뀝니다.\n\n- 제목은 세 크기를 지킵니다.\n- 목록과 코드는 네이티브 그대로입니다.\n\n```rust\nlet doc = client.library_doc(\"doc-1\")?;\n```\n\n## 클립\n\n구절을 골라 노트에 클립하세요.";

fn main() -> Result<(), String> {
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../shots");
    let mut cx = headless::context();
    for (name, mode, korean) in [
        ("frame-light", Mode::Light, false),
        ("frame-dark", Mode::Dark, false),
        ("frame-ko-dark", Mode::Dark, true),
    ] {
        let (window, view) =
            headless::open(&mut cx, &FRAME, mode, (1280., 800.), move |window, cx| {
                cx.new(|cx| FrameView::with_doc(&FRAME, mode, sample_doc(), window, cx))
            })?;
        if korean {
            cx.update(|cx| view.update(cx, |v, cx| v.set_korean(KO.to_owned(), cx)));
        }
        // Let the segmented toggle's thumb finish its move.
        cx.advance_clock(std::time::Duration::from_millis(600));
        cx.run_until_parked();
        let path = out.join(format!("{name}.png"));
        let (w, h) = headless::capture_png(&mut cx, window, &path)?;
        println!("shot {} {w}x{h}", path.display());
        cx.update_window(window, |_, window, _| window.remove_window())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
