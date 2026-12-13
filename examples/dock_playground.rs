//! A rearrangeable icon workbench. Settings belong to this example, not the library.
mod support;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use yummy_gpui::kit::{
    base::dock::{DockAreaState, DockLayout},
    component::{
        ActiveTheme, Icon, IconName, Selectable, Sizable,
        button::{Button, ButtonVariants},
        menu::{DropdownMenu, PopupMenuItem},
        theme::Theme,
    },
};
use yummy_gpui::{
    DockStyle, DockTab, IconButton, Pane, Segments, TabbedWorkspace, chrome, kit::*, theme,
};

const STYLES: [DockStyle; 4] = [
    DockStyle::Inset,
    DockStyle::Underline,
    DockStyle::Folder,
    DockStyle::Classic,
];

// Only the example changes the app palette. DockStyle itself is local to a workspace.
fn apply_style(
    workspace: &Entity<TabbedWorkspace>,
    style: DockStyle,
    window: &mut Window,
    cx: &mut App,
) {
    workspace.update(cx, |ws, _| ws.set_style(style, window));
    let [base, panel, strip, stroke, muted, active, primary] = match style {
        DockStyle::Inset => [
            0x19191b, 0x28282b, 0x323235, 0x3c3c40, 0xb6b6bd, 0x424247, 0x87ceff,
        ],
        DockStyle::Underline => [
            0x141920, 0x20262f, 0x1d232c, 0x333d49, 0xabb9cb, 0x32465b, 0x70c2ff,
        ],
        DockStyle::Folder => [
            0x1e1c1b, 0x302d2b, 0x23211f, 0x49443e, 0xc2b9ae, 0x494139, 0xf3bd79,
        ],
        DockStyle::Classic => return theme::install(cx),
    };
    Theme::update(cx, |t| {
        t.background = rgb(base).into();
        t.sidebar = rgb(panel).into();
        t.tab_bar = rgb(strip).into();
        t.tab_bar_segmented = t.background;
        t.tab_active = t.sidebar;
        t.border = rgb(stroke).into();
        t.sidebar_border = t.border;
        t.tab_foreground = rgb(muted).into();
        t.muted_foreground = t.tab_foreground;
        t.primary = rgb(primary).into();
        t.ring = t.primary;
        t.drag_border = t.primary;
        t.accent = rgb(active).into();
        t.secondary = t.sidebar;
        t.secondary_hover = t.border;
        t.secondary_active = t.accent;
        t.popover = t.sidebar;
        t.list_hover = t.border;
        t.list_active = t.accent;
    });
}

const ICONS: [(&str, &str, IconName); 6] = [
    ("star", "星标", IconName::Star),
    ("heart", "喜欢", IconName::Heart),
    ("bell", "通知", IconName::Bell),
    ("search", "搜索", IconName::Search),
    ("folder", "文件夹", IconName::FolderOpen),
    ("palette", "调色板", IconName::Palette),
];
const SIZES: [f32; 3] = [64., 96., 128.];

struct Playground {
    workspace: Entity<TabbedWorkspace>,
    selected: usize,
    size: usize,
    color: usize,
    history: Vec<usize>,
    pending: Option<Task<()>>,
}

fn settings() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .unwrap_or_else(std::env::temp_dir)
        .join("yummy-gpui")
        .join("dock-playground.json")
}

fn save(path: &Path, state: DockAreaState) {
    let write = || -> std::io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(&state)?)?;
        fs::rename(temp, path)
    };
    if let Err(error) = write() {
        eprintln!("{}: {error}", path.display());
    }
}

impl Playground {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tab = |key,
                   title,
                   render: fn(&Self, &Context<Self>) -> AnyElement,
                   cx: &mut Context<Self>| {
            DockTab::new(
                Pane::observe(key, cx, move |view, _, cx| render(view, cx)),
                title,
            )
        };
        let library = DockTab::group(
            [
                tab("library", "图标库", |s, cx| s.list(0..ICONS.len(), cx), cx),
                tab(
                    "recent",
                    "最近",
                    |s, cx| s.list(s.history.iter().rev().copied(), cx),
                    cx,
                ),
            ],
            cx,
        );
        let preview = DockTab::group(
            [
                tab("canvas", "画布", Self::preview, cx)
                    .movable(false)
                    .closable(false)
                    .splittable(false),
                tab("sizes", "尺寸对比", Self::variants, cx),
            ],
            cx,
        );
        let inspector = DockTab::group(
            [
                tab("properties", "属性", Self::properties, cx),
                tab("colors", "颜色", Self::palette, cx),
                tab(
                    "history",
                    "历史记录",
                    |s, cx| s.list(s.history.iter().copied(), cx),
                    cx,
                ),
            ],
            cx,
        );
        let layout = DockLayout::h_split()
            .child(library, Some(px(214.)))
            .child(preview, Some(window.viewport_size().width - px(490.)))
            .child(inspector, Some(px(276.)));
        let workspace = cx.new(|cx| TabbedWorkspace::new("playground", layout, window, cx));
        let style = match std::env::args().nth(1).as_deref() {
            Some("a") => DockStyle::Inset,
            Some("b") => DockStyle::Underline,
            Some("classic") => DockStyle::Classic,
            _ => DockStyle::default(),
        };
        apply_style(&workspace, style, window, cx);
        let path = settings();
        if let Ok(bytes) = fs::read(&path)
            && let Ok(state) = serde_json::from_slice(&bytes)
        {
            workspace.update(cx, |ws, cx| ws.restore(&state, window, cx));
        }
        let on_close = workspace.downgrade();
        window.on_window_should_close(cx, move |_, cx| {
            if let Some(ws) = on_close.upgrade() {
                save(&path, ws.read(cx).snapshot(cx));
            }
            true
        });
        cx.subscribe(&workspace, |view, _, _, cx| {
            let timer = cx.background_executor().timer(Duration::from_millis(300));
            view.pending = Some(cx.spawn(async move |view, cx| {
                timer.await;
                if let Ok(state) = view.read_with(cx, |s, cx| s.workspace.read(cx).snapshot(cx)) {
                    cx.background_executor()
                        .spawn(async move { save(&settings(), state) })
                        .await;
                }
            }));
        })
        .detach();
        Self {
            workspace,
            selected: 0,
            size: 1,
            color: 0,
            history: vec![0],
            pending: None,
        }
    }

    fn list(&self, indices: impl IntoIterator<Item = usize>, cx: &Context<Self>) -> AnyElement {
        let mut list = chrome::inspector_body("icons").gap_1();
        for (row, ix) in indices.into_iter().enumerate() {
            let (_, label, icon) = ICONS[ix].clone();
            list = list.child(
                IconButton::new(("icon", row), icon, label)
                    .map_button(|b| b.ghost().w_full().justify_start())
                    .selected(self.selected == ix)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.selected = ix;
                        s.history.push(ix);
                        cx.notify();
                    })),
            );
        }
        list.into_any_element()
    }

    fn colors(cx: &App) -> [Hsla; 4] {
        [
            cx.theme().primary,
            cx.theme().foreground,
            cx.theme().success,
            cx.theme().warning,
        ]
    }

    fn glyph(&self, size: f32, cx: &App) -> Icon {
        Icon::new(ICONS[self.selected].2.clone())
            .with_size(px(size))
            .text_color(Self::colors(cx)[self.color])
    }

    fn preview(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_5()
            .bg(cx.theme().background)
            .child(self.glyph(SIZES[self.size], cx))
            .child(chrome::caption(
                format!("{}   ·   {} px", ICONS[self.selected].1, SIZES[self.size]),
                cx,
            ))
            .into_any_element()
    }

    fn variants(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .size_full()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap_5()
            .children(SIZES.map(|size| self.glyph(size, cx)))
            .into_any_element()
    }

    fn properties(&self, cx: &Context<Self>) -> AnyElement {
        chrome::inspector_body("details")
            .child(chrome::metric("名称", ICONS[self.selected].0, cx))
            .child(chrome::block("尺寸 · px", cx).child(Segments::new(
                "size",
                ["64", "96", "128"],
                self.size,
                cx.listener(|s, ix: &usize, _, cx| {
                    s.size = *ix;
                    cx.notify();
                }),
            )))
            .child(chrome::block("颜色", cx).child(self.swatches(cx)))
            .into_any_element()
    }

    fn swatches(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .gap_2()
            .children(Self::colors(cx).into_iter().enumerate().map(|(i, color)| {
                Button::new(("color", i))
                    .ghost()
                    .small()
                    .selected(i == self.color)
                    .accessibility_label(["主题色", "白色", "绿色", "黄色"][i])
                    .child(div().size_4().rounded_full().bg(color))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.color = i;
                        cx.notify();
                    }))
            }))
    }

    fn palette(&self, cx: &Context<Self>) -> AnyElement {
        chrome::inspector_body("palette")
            .child(self.swatches(cx))
            .child(chrome::caption("更改画布和尺寸对比中的图标颜色", cx))
            .into_any_element()
    }
}

impl Render for Playground {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let workspace = self.workspace.clone();
        let selected = STYLES
            .iter()
            .position(|style| *style == workspace.read(cx).style())
            .unwrap();
        let switcher = Segments::new(
            "dock-style",
            ["A  柔和内嵌", "B  极简线条", "C  弧形页签", "原版"],
            selected,
            cx.listener(|s, ix: &usize, window, cx| {
                apply_style(&s.workspace, STYLES[*ix], window, cx);
                cx.notify();
            }),
        );
        let menu = Button::new("view")
            .small()
            .ghost()
            .label("视图")
            .dropdown_caret(true)
            .dropdown_menu(move |mut menu, _, cx| {
                for (key, title, open) in workspace.read(cx).tabs(cx) {
                    let ws = workspace.clone();
                    menu = menu.item(PopupMenuItem::new(title).checked(open).on_click(
                        move |_, window, cx| {
                            ws.update(cx, |ws, cx| ws.show(key, window, cx));
                        },
                    ));
                }
                menu
            });
        div()
            .size_full()
            .flex()
            .flex_col()
            .text_color(cx.theme().foreground)
            .text_sm()
            .bg(cx.theme().background)
            .child(
                chrome::toolbar(cx)
                    .h(px(46.))
                    .child(div().flex_1().flex().child(menu))
                    .child(div().flex().flex_shrink_0().child(switcher))
                    .child(
                        div().flex_1().flex().justify_end().child(
                            IconButton::new("reset", IconName::RotateCw, "重置布局")
                                .map_button(|b| b.ghost())
                                .on_click(cx.listener(|s, _, window, cx| {
                                    s.workspace.update(cx, |ws, cx| ws.reset(window, cx))
                                })),
                        ),
                    ),
            )
            .child(div().flex_1().min_h_0().child(self.workspace.clone()))
            .child(
                chrome::status_bar(cx)
                    .child(chrome::caption("画布已锁定", cx))
                    .child(chrome::caption("拖动标签可排序、合并或分栏", cx))
                    .child(chrome::key_hint("Esc", "取消拖动", cx))
                    .child(div().flex_1())
                    .child(chrome::caption("布局自动保存", cx)),
            )
    }
}

fn main() {
    support::run("Yummy GPUI · Dock Playground", 960., 540., Playground::new);
}
