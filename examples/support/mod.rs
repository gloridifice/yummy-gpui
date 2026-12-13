use yummy_gpui::{kit::*, theme};

pub fn run<V: Render>(
    title: &'static str,
    width: f32,
    height: f32,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    application().with_assets(assets::Assets).run(move |cx| {
        yummy_gpui::kit::init(cx);
        component::set_locale("zh-CN");
        theme::install(cx);
        #[cfg(target_os = "windows")]
        yummy_gpui::sync_system_preference(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
        let extent = size(px(width), px(height));
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, extent, cx))),
            window_min_size: Some(extent),
            ..Default::default()
        };
        yummy_gpui::kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| build(window, cx))
        })
        .expect("open example window");
    });
}
