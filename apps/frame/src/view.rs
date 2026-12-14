//! The Frame window: an Explorer-like reader. Left list (search + Library +
//! outline) on the ground, one rounded panel holding the head row (path and
//! the Original / 한국어 toggle) and the document as native Markdown text.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::text::TextView;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, ScrollHandle, SharedString, Subscription, Window, div,
    linear_color_stop, linear_gradient, px,
};
use native_core::api::{Client, LibraryDoc};
use native_core::settings::Lang;
use native_ds::{AppTheme, Mode, Palette, base};

use crate::doc;

/// Height of the cover (the one mesh surface; it holds no text).
const COVER_H: f32 = 96.0;

/// Where the document stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Load {
    Loading,
    Ready(LibraryDoc),
    Failed(String),
}

/// The Korean side of the toggle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Korean {
    None,
    Working,
    Ready(String),
    Failed(String),
}

pub struct FrameView {
    theme: &'static AppTheme,
    mode: Mode,
    client: Option<Client>,
    doc_id: String,
    load: Load,
    lang: Lang,
    korean: Korean,
    search: Entity<InputState>,
    scroll: ScrollHandle,
    _search_changes: Subscription,
}

impl FrameView {
    /// Open `doc_id` from Crewboard through `client`.
    pub fn new(
        theme: &'static AppTheme,
        mode: Mode,
        client: Client,
        doc_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut view = Self::blank(theme, mode, Some(client), doc_id, Load::Loading, window, cx);
        view.reload(cx);
        view
    }

    /// A view with `doc` already in hand (off-screen shots and perf runs).
    pub fn with_doc(
        theme: &'static AppTheme,
        mode: Mode,
        doc: LibraryDoc,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let id = doc.doc.id.clone();
        Self::blank(theme, mode, None, id, Load::Ready(doc), window, cx)
    }

    fn blank(
        theme: &'static AppTheme,
        mode: Mode,
        client: Option<Client>,
        doc_id: String,
        load: Load,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search headings"));
        let sub = cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Self {
            theme,
            mode,
            client,
            doc_id,
            load,
            lang: Lang::Original,
            korean: Korean::None,
            search,
            scroll: ScrollHandle::new(),
            _search_changes: sub,
        }
    }

    /// Fetch the document again.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let Some(client) = self.client.clone() else {
            return;
        };
        let id = self.doc_id.clone();
        self.load = Load::Loading;
        self.korean = Korean::None;
        let fetch = cx.background_spawn(async move { client.library_doc(&id) });
        cx.spawn(async move |this, cx| {
            let result = fetch.await;
            this.update(cx, |this, cx| {
                this.load = match result {
                    Ok(doc) => Load::Ready(doc),
                    Err(e) => Load::Failed(e.to_string()),
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Switch language; the first switch to Korean asks Crewboard to translate.
    pub fn set_lang(&mut self, lang: Lang, cx: &mut Context<Self>) {
        self.lang = lang;
        self.scroll.set_offset(gpui_kit::point(px(0.), px(0.)));
        if lang == Lang::Ko && matches!(self.korean, Korean::None | Korean::Failed(_)) {
            self.translate(cx);
        }
        cx.notify();
    }

    fn translate(&mut self, cx: &mut Context<Self>) {
        let (Some(client), Load::Ready(loaded)) = (self.client.clone(), &self.load) else {
            return;
        };
        let parts = doc::parts(&loaded.body);
        let blocks = doc::blocks(&parts);
        self.korean = Korean::Working;
        let request = cx.background_spawn(async move { client.translate("ko", &blocks) });
        cx.spawn(async move |this, cx| {
            let result = request.await;
            this.update(cx, |this, cx| {
                this.korean = match result {
                    Ok(t) => Korean::Ready(doc::merge(&parts, &t.results)),
                    Err(e) => Korean::Failed(e.to_string()),
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Set the Korean text directly (off-screen shots of the 한국어 side).
    pub fn set_korean(&mut self, body: String, cx: &mut Context<Self>) {
        self.korean = Korean::Ready(body);
        self.lang = Lang::Ko;
        cx.notify();
    }

    pub fn load_state(&self) -> &Load {
        &self.load
    }

    pub fn korean(&self) -> &Korean {
        &self.korean
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn search(&self) -> &Entity<InputState> {
        &self.search
    }

    pub fn scroll_handle(&self) -> &ScrollHandle {
        &self.scroll
    }

    /// The body on screen: Korean when chosen and ready, else the original.
    pub fn shown_body(&self) -> Option<&str> {
        let Load::Ready(loaded) = &self.load else {
            return None;
        };
        match (&self.lang, &self.korean) {
            (Lang::Ko, Korean::Ready(ko)) => Some(ko),
            _ => Some(&loaded.body),
        }
    }

    /// Outline rows matching the search field.
    pub fn visible_outline(&self, cx: &gpui_kit::App) -> Vec<doc::Entry> {
        let outline = self.shown_body().map(doc::outline).unwrap_or_default();
        let query = self.search.read(cx).value();
        doc::filter(&outline, &query).into_iter().cloned().collect()
    }

    fn palette(&self) -> &Palette {
        self.theme.palette(self.mode)
    }

    fn left_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = *self.palette();
        let m = self.theme.metrics;
        let title = match &self.load {
            Load::Ready(d) => SharedString::from(d.doc.title.clone()),
            Load::Loading => "Loading…".into(),
            Load::Failed(_) => self.doc_id.clone().into(),
        };
        let rows = self
            .visible_outline(cx)
            .into_iter()
            .enumerate()
            .map(move |(i, e)| {
                let indent = base::SPACE_1H + base::SPACE_1H * f32::from(e.level.saturating_sub(1));
                div()
                    .id(("outline", i))
                    .h(px(m.row_h))
                    .pl(px(indent))
                    .pr(px(base::SPACE_1))
                    .flex()
                    .items_center()
                    .rounded(px(m.row_radius))
                    .text_size(px(base::ROW.size))
                    .text_color(if e.level == 1 {
                        p.ink2.hsla()
                    } else {
                        p.ink3.hsla()
                    })
                    .hover(move |s| s.bg(p.hair.hsla()))
                    .child(div().truncate().child(e.text))
            });
        div()
            .w(px(m.left_list))
            .h_full()
            .flex()
            .flex_col()
            .gap(px(base::SPACE_0H))
            .px(px(base::SPACE_1))
            .child(
                div()
                    .h(px(m.control_h))
                    .child(Input::new(&self.search).cleanable(true)),
            )
            .child(
                div()
                    .mt(px(base::SPACE_1H))
                    .px(px(base::SPACE_1H))
                    .text_size(px(base::LABEL.size))
                    .text_color(p.ink3.hsla())
                    .child("Library"),
            )
            .child(
                div()
                    .h(px(m.row_h))
                    .px(px(base::SPACE_1H))
                    .flex()
                    .items_center()
                    .gap(px(base::SPACE_1))
                    .rounded(px(m.row_radius))
                    .bg(p.panel.hsla())
                    .text_size(px(base::ROW.size))
                    .text_color(p.ink.hsla())
                    .child(div().size(px(base::DOT)).rounded_full().bg(p.accent.hsla()))
                    .child(div().truncate().child(title)),
            )
            .children(rows)
            .into_any_element()
    }

    fn head(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = *self.palette();
        let m = self.theme.metrics;
        let path = match &self.load {
            Load::Ready(d) => format!(
                "{} › {}",
                d.doc.root_label,
                d.doc.rel_path.replace('/', " › ")
            ),
            _ => self.doc_id.clone(),
        };
        let selected = usize::from(self.lang == Lang::Ko);
        let toggle = TabBar::new("lang")
            .segmented()
            .selected_index(selected)
            .child(Tab::new().label("Original"))
            .child(Tab::new().label("한국어"))
            .on_click(cx.listener(|this, ix: &usize, _, cx| {
                this.set_lang(if *ix == 1 { Lang::Ko } else { Lang::Original }, cx);
            }));
        div()
            .h(px(m.title_row))
            .flex_none()
            .px(px(base::SPACE_3))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .truncate()
                    .text_size(px(base::ROW.size))
                    .text_color(p.ink3.hsla())
                    .child(path),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(base::SPACE_1))
                    .when(self.korean == Korean::Working, |d| {
                        d.child(Spinner::new().color(p.accent.hsla()))
                    })
                    .when(
                        matches!(self.korean, Korean::Failed(_)) && self.lang == Lang::Ko,
                        |d| d.child(div().size(px(base::DOT)).rounded_full().bg(p.danger.hsla())),
                    )
                    .child(toggle),
            )
            .into_any_element()
    }

    fn cover(&self) -> AnyElement {
        let p = self.palette();
        let m = self.theme.metrics;
        let clear = p.panel.alpha(0).hsla();
        div()
            .relative()
            .h(px(COVER_H))
            .w_full()
            .rounded(px(m.card_radius))
            .overflow_hidden()
            .bg(linear_gradient(
                100.,
                linear_color_stop(p.mesh[0].hsla(), 0.),
                linear_color_stop(p.mesh[1].hsla(), 1.),
            ))
            .child(div().absolute().inset_0().bg(linear_gradient(
                200.,
                linear_color_stop(p.mesh[2].hsla(), 0.),
                linear_color_stop(clear, 0.7),
            )))
            .into_any_element()
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = *self.palette();
        let m = self.theme.metrics;
        match &self.load {
            Load::Loading => div()
                .w(px(m.column))
                .flex()
                .flex_col()
                .gap(px(base::SPACE_1H))
                .children(
                    [0.55_f32, 0.95, 0.9, 0.7]
                        .into_iter()
                        .enumerate()
                        .map(|(i, w)| {
                            div()
                                .id(("skeleton", i))
                                .h(px(base::BODY.size))
                                .w(gpui_kit::relative(w))
                                .rounded(px(m.row_radius))
                                .bg(p.card.hsla())
                        }),
                )
                .into_any_element(),
            Load::Failed(message) => div()
                .w(px(m.column))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(base::SPACE_1H))
                .child(
                    div()
                        .text_size(px(base::BODY.size))
                        .text_color(p.danger.hsla())
                        .child(message.clone()),
                )
                .child(
                    Button::new("retry")
                        .primary()
                        .label("Retry")
                        .on_click(cx.listener(|this, _, _, cx| this.reload(cx))),
                )
                .into_any_element(),
            Load::Ready(_) => {
                let body = self.shown_body().unwrap_or_default().to_owned();
                let id = if self.lang == Lang::Ko {
                    "doc-ko"
                } else {
                    "doc-original"
                };
                div()
                    .w(px(m.column))
                    .flex()
                    .flex_col()
                    .gap(px(base::SPACE_3))
                    .child(self.cover())
                    .child(
                        div()
                            .text_size(px(base::BODY.size))
                            .line_height(px(base::BODY.line))
                            .text_color(p.ink.hsla())
                            .child(TextView::markdown(id, body).selectable(true)),
                    )
                    .into_any_element()
            }
        }
    }
}

impl Render for FrameView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *self.palette();
        let m = self.theme.metrics;
        div()
            .size_full()
            .flex()
            .bg(p.ground.hsla())
            .pt(px(m.gap))
            .pr(px(m.gap))
            .pb(px(m.gap))
            .font_family(native_ds::tokens::pending::FONT_UI)
            .child(self.left_list(cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .rounded(px(m.panel_radius))
                    .bg(p.panel.hsla())
                    .overflow_hidden()
                    .child(self.head(cx))
                    .child(
                        div()
                            .id("page")
                            .flex_1()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .justify_center()
                                    .pt(px(base::SPACE_1))
                                    .pb(px(base::SPACE_5))
                                    .child(self.body(cx)),
                            ),
                    ),
            )
    }
}
