//! Off-screen rendering: a gpui `HeadlessAppContext` with the Metal headless
//! renderer. No window is shown, nothing is activated, no display is needed.

use std::path::Path;

use gpui_kit::{
    AnyWindowHandle, App, Bounds, Entity, HeadlessAppContext, Render, Window, WindowBounds,
    WindowOptions, assets::Assets, px, size,
};
use native_ds::{AppTheme, Mode};

/// A headless app with real text shaping and GPU rendering to images.
pub fn context() -> HeadlessAppContext {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        std::sync::Arc::new(Assets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(gpui_kit::init);
    cx
}

/// Open a hidden window of `w × h` with `theme` in `mode`; returns the
/// window and the view.
///
/// # Errors
/// When the window does not open or the theme does not install.
pub fn open<V: Render + 'static>(
    cx: &mut HeadlessAppContext,
    theme: &'static AppTheme,
    mode: Mode,
    (w, h): (f32, f32),
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> anyhow_like::Result<(AnyWindowHandle, Entity<V>)> {
    cx.update(|cx| native_ds::install(theme, mode, cx))
        .map_err(|e| e.to_string())?;
    let opening = cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Default::default(),
                    size: size(px(w), px(h)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            build,
        )
    });
    cx.run_until_parked();
    ready(opening)
        .ok_or("window still opening")?
        .map_err(|e| e.to_string())
}

/// Lay out and paint one frame (CPU).
///
/// # Errors
/// When the window is gone.
pub fn draw(cx: &mut HeadlessAppContext, handle: AnyWindowHandle) -> anyhow_like::Result<()> {
    cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .map_err(|e| e.to_string())
}

/// Draw, then render the frame on the GPU and read it back.
///
/// # Errors
/// When the window is gone or the renderer fails.
pub fn render(
    cx: &mut HeadlessAppContext,
    handle: AnyWindowHandle,
) -> anyhow_like::Result<image::RgbaImage> {
    draw(cx, handle)?;
    cx.capture_screenshot(handle).map_err(|e| e.to_string())
}

/// Render and save as PNG.
///
/// # Errors
/// When rendering or writing fails.
pub fn capture_png(
    cx: &mut HeadlessAppContext,
    handle: AnyWindowHandle,
    path: &Path,
) -> anyhow_like::Result<(u32, u32)> {
    let image = render(cx, handle)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    image.save(path).map_err(|e| e.to_string())?;
    Ok(image.dimensions())
}

fn ready<T: 'static>(task: gpui_kit::Task<T>) -> Option<T> {
    use std::future::Future as _;
    let mut task = std::pin::pin!(task);
    match task
        .as_mut()
        .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
    {
        std::task::Poll::Ready(v) => Some(v),
        std::task::Poll::Pending => None,
    }
}

/// String errors keep this module free of an error crate.
pub mod anyhow_like {
    pub type Result<T> = std::result::Result<T, String>;
}
