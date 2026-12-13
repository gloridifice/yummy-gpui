//! A retained three-pane icon browser. Each pane observes one shared owner.
mod support;
use yummy_gpui::kit::{
    base::dock::DockArea,
    component::{ActiveTheme, Icon, IconName, Selectable, Sizable, button::ButtonVariants},
};
use yummy_gpui::{IconButton, Pane, Segments, Workspace, chrome, kit::*};

const ICONS: [(&str, &str, IconName); 5] = [
    ("star", "星标", IconName::Star),
    ("heart", "收藏", IconName::Heart),
    ("search", "搜索", IconName::Search),
    ("bell", "通知", IconName::Bell),
    ("folder", "文件夹", IconName::FolderOpen),
];

struct Browser {
    workspace: Entity<DockArea>,
    selected: usize,
    size: usize,
    accent: bool,
}

impl Browser {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let library = Pane::observe("library", cx, |view, _, cx| view.library(cx));
        let preview = Pane::observe("preview", cx, |view, _, cx| view.preview(cx));
        let properties = Pane::observe("properties", cx, |view, _, cx| view.properties(cx));
        let workspace = Workspace::new("browser", Pane::layout(preview, cx))
            .left(Pane::layout(library, cx), px(176.))
            .right(Pane::layout(properties, cx), px(232.))
            .build(window, cx);
        Self {
            workspace,
            selected: 0,
            size: 1,
            accent: true,
        }
    }

    fn library(&self, cx: &Context<Self>) -> Div {
        let mut list = chrome::inspector_body("icons").gap_1();
        for (ix, (id, label, icon)) in ICONS.into_iter().enumerate() {
            list = list.child(
                IconButton::new(id, icon, label)
                    .map_button(|b| b.ghost().w_full().justify_start())
                    .selected(self.selected == ix)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.selected = ix;
                        cx.notify();
                    })),
            );
        }
        chrome::inspector("图标库", cx).child(list)
    }

    fn preview(&self, cx: &Context<Self>) -> Div {
        let (id, label, icon) = ICONS[self.selected].clone();
        let ink = if self.accent {
            cx.theme().primary
        } else {
            cx.theme().foreground
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(cx.theme().background)
            .child(
                chrome::toolbar(cx)
                    .child(label)
                    .child(chrome::caption(id, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .child(
                        Icon::new(icon)
                            .with_size(px([48., 96., 144.][self.size]))
                            .text_color(ink),
                    ),
            )
    }

    fn properties(&self, cx: &Context<Self>) -> Div {
        let sizes = Segments::new(
            "size",
            ["48", "96", "144"],
            self.size,
            cx.listener(|view, ix: &usize, _, cx| {
                view.size = *ix;
                cx.notify();
            }),
        );
        chrome::inspector("预览属性", cx).child(
            chrome::inspector_body("properties-body")
                .child(chrome::metric("名称", ICONS[self.selected].0, cx))
                .child(chrome::block("尺寸 · px", cx).child(sizes))
                .child(
                    chrome::block("颜色", cx).child(
                        IconButton::new("accent", IconName::Palette, "使用强调色")
                            .selected(self.accent)
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.accent = !view.accent;
                                cx.notify();
                            })),
                    ),
                ),
        )
    }
}

impl Render for Browser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .text_color(cx.theme().foreground)
            .text_sm()
            .child(div().flex_1().min_h_0().child(self.workspace.clone()))
            .child(chrome::status_bar(cx).child(chrome::caption("拖动分隔线调整面板宽度", cx)))
    }
}

fn main() {
    support::run("Yummy GPUI · 图标工作区", 800., 480., Browser::new);
}
