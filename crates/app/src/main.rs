mod editor;
mod menu;
mod text_input;
mod theme;
#[cfg(test)]
mod tests;

use gpui::{App, AppContext, Bounds, Focusable, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px, size};

fn main() {
    let file = std::env::args().nth(1).map(std::path::PathBuf::from);
    gpui_platform::application().run(move |cx: &mut App| {
        text_input::bind_keys(cx);
        menu::bind_keys(cx);
        let lang = menu::Lang::from_env();
        menu::set_native(&lang, cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1280.), px(800.)), cx))),
            window_min_size: Some(size(px(900.), px(560.))),
            titlebar: Some(TitlebarOptions { title: Some("Señalero".into()), ..Default::default() }),
            app_id: Some("io.github.tooclassyforthisworld.Senalero".into()),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            let view = cx.new(|cx| editor::Editor::new(lang, file, window, cx));
            window.focus(&view.focus_handle(cx), cx);
            let weak = view.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |editor, cx| editor.request_close(window, cx)).unwrap_or(true)
            });
            view
        })
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
