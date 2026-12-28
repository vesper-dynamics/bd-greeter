//! Native GPUI fixture UI; not a lock screen or trusted login surface.
use bd_greeter::{
    fixture,
    session::{Account, Phase, Session, SessionChoice},
    wire::MessageKind,
};
use bd_gui::{
    ButtonVariant, Icon, Role, badge, button, button_variant, card, col, color, divider_h,
    drag_spacer, icon_button, icon_view, resize_grips, row, section_label, titlebar_shell,
};
use gpui::{Context, Div, IntoElement, Window, div, prelude::*, px};

pub struct Greeter {
    session: Option<Session>,
    account: Account,
    choice: SessionChoice,
}
impl Greeter {
    pub fn new() -> Self {
        Self {
            session: fixture::connect().ok(),
            account: Account::Dragon,
            choice: SessionChoice::Desktop,
        }
    }

    fn chrome(&self, w: &Window) -> Div {
        let client = matches!(w.window_decorations(), gpui::Decorations::Client { .. });
        titlebar_shell()
            .child(
                row()
                    .gap_2()
                    .h_full()
                    .px_3()
                    .child(icon_view(Icon::Settings, 18., Role::Accent))
                    .child("Baby Dragon Greeter")
                    .when(client, |d| {
                        d.on_mouse_down(gpui::MouseButton::Left, |e, w, _| {
                            if e.click_count == 2 {
                                w.zoom_window()
                            } else {
                                w.start_window_move()
                            }
                        })
                        .on_mouse_down(gpui::MouseButton::Right, |e, w, _| {
                            w.show_window_menu(e.position)
                        })
                    }),
            )
            .child(drag_spacer(client))
            .when(client, |d| {
                d.child(
                    icon_button("greeter-close", Icon::Close, "Close preview", false)
                        .on_click(|_, w, _| w.remove_window()),
                )
            })
    }
    fn panel(&self, cx: &mut Context<Self>) -> Div {
        let phase = self.session.as_ref().map(Session::phase);
        let body = match phase {
            Some(Phase::Idle) => col().gap_4()
                .child(section_label("Fixture account"))
                .child(row().gap_2()
                    .child(button("fixture-dragon", "Dragon", self.account == Account::Dragon)
                        .on_click(cx.listener(|v,_,_,cx| { v.account = Account::Dragon; cx.notify() })))
                    .child(button("fixture-visitor", "Visitor", self.account == Account::Visitor)
                        .on_click(cx.listener(|v,_,_,cx| { v.account = Account::Visitor; cx.notify() }))))
                .child(section_label("Session"))
                .child(row().gap_2()
                    .child(button("fixture-desktop", "Baby Dragon Desktop", self.choice == SessionChoice::Desktop)
                        .on_click(cx.listener(|v,_,_,cx| { v.choice = SessionChoice::Desktop; cx.notify() })))
                    .child(button("fixture-console", "Console", self.choice == SessionChoice::Console)
                        .on_click(cx.listener(|v,_,_,cx| { v.choice = SessionChoice::Console; cx.notify() }))))
                .child(divider_h())
                .child(button_variant("begin", "Begin mock sign-in", ButtonVariant::Primary)
                    .on_click(cx.listener(|v,_,_,cx| { if let Some(s) = &mut v.session { s.begin(v.account, v.choice); } cx.notify(); }))),
            Some(Phase::Challenge { kind, prompt }) => {
                let (label, answer, action) = match kind {
                    MessageKind::Visible => ("Visible challenge", Some(fixture::VISIBLE_FIXTURE), "Send fixture code"),
                    MessageKind::Secret => ("Secret challenge", Some(fixture::SECRET_FIXTURE), "Send fixture secret"),
                    MessageKind::Info => ("Information", None, "Continue"),
                    MessageKind::Error => ("Authentication message", None, "Acknowledge"),
                };
                col().gap_4()
                    .child(section_label(label))
                    .child(card().p_4().gap_2().child(prompt.clone())
                        .when(*kind == MessageKind::Secret, |d| d.child(div().text_color(color(Role::Muted)).child("••••••••  (synthetic value; not editable)"))))
                    .child(row().gap_2()
                        .child(button_variant("cancel", "Cancel", ButtonVariant::Secondary)
                            .on_click(cx.listener(|v,_,_,cx| { if let Some(s) = &mut v.session { s.cancel(); } cx.notify(); })))
                        .child(button_variant("answer", action, ButtonVariant::Primary)
                            .on_click(cx.listener(move |v,_,_,cx| { if let Some(s) = &mut v.session { s.answer(answer); } cx.notify(); }))))
            }
            Some(Phase::Ready) => col().gap_4()
                .child(badge("Fixture authenticated", true))
                .child(div().text_size(px(22.)).child(self.choice.label()))
                .child(div().text_color(color(Role::Muted)).child("Session request is ready. The mock records the explicit Start action; it does not run the command."))
                .child(row().gap_2()
                    .child(button_variant("ready-cancel", "Cancel", ButtonVariant::Secondary)
                        .on_click(cx.listener(|v,_,_,cx| { if let Some(s) = &mut v.session { s.cancel(); } cx.notify(); })))
                    .child(button_variant("start", "Start mock session", ButtonVariant::Primary)
                        .on_click(cx.listener(|v,_,_,cx| { if let Some(s) = &mut v.session { s.start(); } cx.notify(); })))),
            Some(Phase::Started) => self.finished("Mock session accepted", "No session or process was started.", cx),
            Some(Phase::Rejected) => self.finished("Fixture authentication rejected", "No session was started. Reset the fixture to try again.", cx),
            Some(Phase::Failed) | None => self.finished("Private fixture unavailable", "The protocol stopped safely. Reset to use a fresh socket pair.", cx),
        };
        card()
            .p_6()
            .gap_5()
            .w_full()
            .max_w(px(480.))
            .child(div().text_size(px(27.)).child("Sign in"))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(Role::Muted))
                    .child("Development preview • no real credentials"),
            )
            .child(body)
    }
    fn finished(&self, title: &'static str, message: &'static str, cx: &mut Context<Self>) -> Div {
        col()
            .gap_4()
            .child(div().text_size(px(20.)).child(title))
            .child(div().text_color(color(Role::Muted)).child(message))
            .child(
                button_variant("reset", "Reset fixture", ButtonVariant::Secondary).on_click(
                    cx.listener(|v, _, _, cx| {
                        v.session = fixture::connect().ok();
                        cx.notify();
                    }),
                ),
            )
    }
}
impl gpui::Render for Greeter {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wide = w.viewport_size().width >= px(940.);
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(bd_gui::canvas_bg())
            .text_color(color(Role::Body))
            .child(self.chrome(w))
            .child(divider_h())
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .id("greeter-body")
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .min_h(px(460.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .p_6()
                            .gap_8()
                            .when(wide, |d| {
                                d.child(
                                    col()
                                        .w(px(320.))
                                        .gap_5()
                                        .child(
                                            div()
                                                .text_color(color(Role::Accent))
                                                .text_size(px(64.))
                                                .child("◆"),
                                        )
                                        .child(div().text_size(px(38.)).child("Baby Dragon"))
                                        .child(
                                            div()
                                                .text_color(color(Role::Muted))
                                                .text_size(px(16.))
                                                .child("A new session starts here."),
                                        )
                                        .child(badge("GREETD PROTOCOL · FIXTURE", true)),
                                )
                            })
                            .child(self.panel(cx)),
                    ),
            )
            .child(divider_h())
            .child(
                row()
                    .px_4()
                    .py_2()
                    .child(
                        div()
                            .flex_1()
                            .text_color(color(Role::Muted))
                            .child("Private socket pair · no PAM · no host login"),
                    )
                    .child(badge("DEVELOPMENT ONLY", false)),
            )
            .children(resize_grips(w))
    }
}
