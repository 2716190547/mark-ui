use gpui::{prelude::*, *};
use mark_ui::{controls::*, tokens as tk, ui_rem, Theme};

#[derive(Default)]
struct Gallery {
    dark: bool,
    reduced: bool,
    sync: bool,
    saved: bool,
}
impl Gallery {
    fn color(&self, day: u32, night: u32) -> Hsla {
        rgb(if self.dark { night } else { day }).into()
    }
}
impl Theme for Gallery {
    fn accent(&self) -> Hsla {
        self.color(0x1663ae, 0x86c1ff)
    }
    fn on_accent_text(&self) -> Hsla {
        self.color(0xffffff, 0x101922)
    }
    fn text_primary(&self) -> Hsla {
        self.color(0x292824, 0xf4f2ee)
    }
    fn text_muted(&self) -> Hsla {
        self.color(0x66635d, 0xbdbab4)
    }
    fn card_bg(&self) -> Hsla {
        self.color(0xfffefa, 0x272725)
    }
    fn card_border(&self) -> Hsla {
        self.color(0xe3dfd6, 0x474542)
    }
    fn hairline(&self) -> Hsla {
        self.card_border().opacity(0.75)
    }
    fn danger(&self) -> Hsla {
        self.color(0xaf3433, 0xff9d91)
    }
    fn destructive_text(&self) -> Hsla {
        self.danger()
    }
    fn control_bg(&self) -> Hsla {
        self.text_primary().opacity(0.07)
    }
    fn control_hover_bg(&self) -> Hsla {
        self.text_primary().opacity(0.14)
    }
    fn segmented_inactive_text(&self) -> Hsla {
        self.text_muted()
    }
    fn segmented_thumb_bg(&self) -> Hsla {
        self.color(0xffffff, 0x41413d)
    }
    fn segmented_thumb_text(&self) -> Hsla {
        self.text_primary()
    }
    fn thumb_border(&self) -> Hsla {
        self.hairline()
    }
    fn thumb_shadow(&self) -> Vec<BoxShadow> {
        self.card_shadow()
    }
    fn card_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            inset: false,
            color: rgba(0x211c160d).into(),
            offset: point(px(0.), px(1.)),
            blur_radius: px(3.),
            spread_radius: px(0.),
        }]
    }
}
impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = render_segmented(
            "appearance",
            Some(self.dark as usize),
            2,
            self.reduced,
            self,
        )
        .w(ui_rem(168.))
        .children(["浅色", "深色"].into_iter().enumerate().map(|(i, label)| {
            render_segment(
                label,
                label,
                self.dark as usize == i,
                self,
                cx.listener(move |s, _, _, cx| {
                    s.dark = i == 1;
                    s.saved = false;
                    cx.notify()
                }),
            )
        }));
        let toggle = render_ios_toggle(
            "motion",
            self.reduced,
            false,
            self.reduced,
            self,
            cx.listener(|s, _, _, cx| {
                s.reduced = !s.reduced;
                s.saved = false;
                cx.notify()
            }),
        );
        let check = checkbox("sync", "同步偏好", self.sync, false, self, {
            let entity = cx.weak_entity();
            move |value, _, cx| {
                let _ = entity.update(cx, |s, cx| {
                    s.sync = value;
                    s.saved = false;
                    cx.notify()
                });
            }
        });
        div()
            .id("gallery")
            .size_full()
            .overflow_y_scroll()
            .bg(self.color(0xf6f4ef, 0x1b1b1a))
            .text_color(self.text_primary())
            .child(
                div()
                    .mx_auto()
                    .max_w(ui_rem(620.))
                    .p(ui_rem(tk::CONTENT_PAD))
                    .flex()
                    .flex_col()
                    .gap(ui_rem(tk::SECTION_GAP))
                    .child(
                        div()
                            .text_size(ui_rem(tk::TEXT_TITLE))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Mark UI"),
                    )
                    .child(render_setting_group(
                        Some("外观与交互".into()),
                        vec![
                            render_setting_row("主题", None, mode, self).into_any_element(),
                            render_setting_row(
                                "减少动态效果",
                                Some("立即切换开关和分段控件".into()),
                                toggle,
                                self,
                            )
                            .into_any_element(),
                            render_setting_row("打开偏好设置", None, shortcut("⌘ ,", self), self)
                                .into_any_element(),
                        ],
                        self,
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(ui_rem(tk::GAP_COMPACT))
                            .child(check)
                            .child(div().flex_1())
                            .child(render_secondary_button(
                                "reset",
                                "重置",
                                self,
                                cx.listener(|s, _, _, cx| {
                                    *s = Self::default();
                                    cx.notify()
                                }),
                            ))
                            .child(render_primary_button(
                                "save",
                                if self.saved { "已应用" } else { "应用" },
                                self,
                                cx.listener(|s, _, _, cx| {
                                    s.saved = true;
                                    cx.notify()
                                }),
                            )),
                    )
                    .child(render_help_text("示例仅在当前窗口生效。", self)),
            )
    }
}
fn main() {
    gpui_platform::application().run(|cx| {
        let opening = cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Mark UI".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(680.), px(450.)),
                    cx,
                ))),
                ..Default::default()
            },
            |window, cx| {
                window.set_rem_size(px(tk::BASE_REM_SIZE));
                cx.new(|_| Gallery::default())
            },
        );
        cx.spawn(async move |cx| {
            let handle = opening.await.expect("open gallery");
            let _ = handle.update(cx, |_, window, cx| {
                window.activate_window();
                cx.activate(true);
            });
        })
        .detach();
        cx.activate(true);
    });
}
