//! Frame over a mock Crewboard: load one Library item, toggle Korean through
//! the translate endpoint, and type Hangul (marked text → commit) into the
//! search field. Runs on gpui's test platform: no window is shown.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test: a failure should stop the test"
)]

use frame::view::{FrameView, Korean, Load};
use gpui_kit::component::input::InputState;
use gpui_kit::{
    AppContext as _, Entity, EntityInputHandler as _, Focusable as _, TestAppContext,
    VisualTestContext, WindowOptions,
};
use native_core::api::{Client, Token};
use native_core::mock::{MockCrewboard, sample_doc};
use native_core::settings::Lang;
use native_ds::{FRAME, Mode};

fn open(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut gpui_kit::Window, &mut gpui_kit::Context<FrameView>) -> FrameView + 'static,
) -> (Entity<FrameView>, VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.update(|cx| native_ds::install(&FRAME, Mode::Light, cx))
        .unwrap();
    let opening = cx.update(|cx| {
        gpui_kit::open_window(WindowOptions::default(), cx, move |window, cx| {
            cx.new(|cx| build(window, cx))
        })
    });
    let (window, view) = cx.foreground_executor().block_test(opening).unwrap();
    let vcx = VisualTestContext::from_window(window, cx);
    (view, vcx)
}

#[gpui_kit::test]
fn loads_a_library_doc_and_toggles_korean(cx: &mut TestAppContext) {
    let server = MockCrewboard::start("secret");
    let client = Client::new(server.base(), Some(Token::new("secret")));
    let (view, mut vcx) = open(cx, move |window, cx| {
        FrameView::new(&FRAME, Mode::Light, client, "doc-1".into(), window, cx)
    });
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        assert_eq!(view.read(cx).load_state(), &Load::Ready(sample_doc()));
        assert_eq!(view.read(cx).visible_outline(cx).len(), 3);
    });

    vcx.update(|_, cx| view.update(cx, |v, cx| v.set_lang(Lang::Ko, cx)));
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        let v = view.read(cx);
        let Korean::Ready(ko) = v.korean() else {
            panic!("korean not ready: {:?}", v.korean())
        };
        assert!(ko.starts_with("# Frame이 읽는 법"), "{ko}");
        assert!(
            ko.contains("let doc = client.library_doc(\"doc-1\")?;"),
            "code stays as is"
        );
        assert_eq!(v.shown_body(), Some(ko.as_str()));
        let outline: Vec<_> = v.visible_outline(cx).into_iter().map(|e| e.text).collect();
        assert_eq!(outline, ["Frame이 읽는 법", "원문과 한국어", "클립"]);
    });

    // Back and forth again: the translation is cached, not fetched twice.
    vcx.update(|_, cx| view.update(cx, |v, cx| v.set_lang(Lang::Original, cx)));
    vcx.update(|_, cx| view.update(cx, |v, cx| v.set_lang(Lang::Ko, cx)));
    vcx.run_until_parked();
    assert_eq!(server.hits("/api/library/doc"), 1);
    assert_eq!(server.hits("/api/media/translate"), 1);
}

#[gpui_kit::test]
fn a_refused_token_is_named_on_screen(cx: &mut TestAppContext) {
    let server = MockCrewboard::start("secret");
    let client = Client::new(server.base(), Some(Token::new("wrong")));
    let (view, mut vcx) = open(cx, move |window, cx| {
        FrameView::new(&FRAME, Mode::Dark, client, "doc-1".into(), window, cx)
    });
    vcx.run_until_parked();
    vcx.update(|_, cx| match view.read(cx).load_state() {
        Load::Failed(message) => assert!(message.contains("401"), "{message}"),
        other => panic!("expected a failure, got {other:?}"),
    });
}

fn compose(input: &Entity<InputState>, text: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        input.update(cx, |s, cx| {
            s.replace_and_mark_text_in_range(None, text, None, window, cx)
        })
    });
}

fn state(
    input: &Entity<InputState>,
    cx: &mut VisualTestContext,
) -> (String, Option<std::ops::Range<usize>>) {
    cx.update(|window, cx| {
        input.update(cx, |s, cx| {
            (s.value().to_string(), s.marked_text_range(window, cx))
        })
    })
}

#[gpui_kit::test]
fn hangul_ime_marked_text_commits_in_the_search_field(cx: &mut TestAppContext) {
    let (view, mut vcx) = open(cx, |window, cx| {
        FrameView::with_doc(&FRAME, Mode::Light, sample_doc(), window, cx)
    });
    let ko = "# Frame이 읽는 법\n\n본문.\n\n## 원문과 한국어\n\n## 클립\n\n끝.".to_owned();
    vcx.update(|_, cx| view.update(cx, |v, cx| v.set_korean(ko, cx)));
    let input = vcx.update(|_, cx| view.read(cx).search().clone());
    vcx.update(|window, cx| window.focus(&input.focus_handle(cx), cx));

    // 2-set: each keystroke replaces the marked syllable.
    for step in ["ㅋ", "크", "클", "클ㄹ", "클리", "클립"] {
        compose(&input, step, &mut vcx);
        let (value, marked) = state(&input, &mut vcx);
        assert_eq!(value, step);
        assert_eq!(
            marked,
            Some(0..step.encode_utf16().count()),
            "{step} stays marked"
        );
    }
    // Commit.
    vcx.update(|window, cx| {
        input.update(cx, |s, cx| {
            s.replace_text_in_range(None, "클립", window, cx)
        })
    });
    assert_eq!(state(&input, &mut vcx), ("클립".to_owned(), None));
    vcx.run_until_parked();
    vcx.update(|_, cx| {
        let rows: Vec<_> = view
            .read(cx)
            .visible_outline(cx)
            .into_iter()
            .map(|e| e.text)
            .collect();
        assert_eq!(rows, ["클립"]);
    });

    // Marking an empty string cancels the composition and keeps the committed text.
    compose(&input, "ㅎ", &mut vcx);
    vcx.update(|window, cx| {
        input.update(cx, |s, cx| {
            s.replace_and_mark_text_in_range(None, "", None, window, cx)
        })
    });
    assert_eq!(state(&input, &mut vcx).1, None);
}
