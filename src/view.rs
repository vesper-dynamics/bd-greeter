//! Native GPUI fixture UI; not a lock screen or trusted login surface.
use bd_greeter::{
    fixture,
    session::{Account, Phase, Session, SessionChoice},
    wire::MessageKind,
};
use bd_gui::{
    ButtonVariant, Icon, Role, badge, button, col, color, drag_spacer, icon_button, icon_view,
    keyboard_group, resize_grips, row, section_label, titlebar_shell,
};
use bd_gui::{
    prelude::*,
    ui::{Context, Div, IntoElement, MouseButton, Render, Window, div, px},
};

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
        let client = bd_gui::is_client_decorated(w);
        titlebar_shell()
            .child(
                row()
                    .gap_2()
                    .h_full()
                    .px_3()
                    .child(icon_view(Icon::Settings, 18., Role::Accent))
                    .child("Vesper · Sign-in preview")
                    .when(client, |d| {
                        d.on_mouse_down(MouseButton::Left, |e, w, _| {
                            if e.click_count == 2 {
                                w.zoom_window()
                            } else {
                                w.start_window_move()
                            }
                        })
                        .on_mouse_down(MouseButton::Right, |e, w, _| w.show_window_menu(e.position))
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
                    .child(button("fixture-dragon", "Dragon", choice_variant(self.account == Account::Dragon))
                        .on_click(cx.listener(|v,_,_,cx| { v.account = Account::Dragon; cx.notify() })))
                    .child(button("fixture-visitor", "Visitor", choice_variant(self.account == Account::Visitor))
                        .on_click(cx.listener(|v,_,_,cx| { v.account = Account::Visitor; cx.notify() }))))
                .child(section_label("Session"))
                .child(row().gap_2()
                    .child(button("fixture-desktop", "Baby Dragon Desktop", choice_variant(self.choice == SessionChoice::Desktop))
                        .on_click(cx.listener(|v,_,_,cx| { v.choice = SessionChoice::Desktop; cx.notify() })))
                    .child(button("fixture-console", "Console", choice_variant(self.choice == SessionChoice::Console))
                        .on_click(cx.listener(|v,_,_,cx| { v.choice = SessionChoice::Console; cx.notify() }))))
                .child(button("begin", "Begin mock sign-in", ButtonVariant::Primary)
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
                    .child(col().gap_2().child(prompt.clone())
                        .when(*kind == MessageKind::Secret, |d| d.child(div().text_color(color(Role::Muted)).child("••••••••  (synthetic value; not editable)"))))
                    .child(row().gap_2()
                        .child(button("cancel", "Cancel", ButtonVariant::Secondary)
                            .on_click(cx.listener(|v,_,_,cx| { if let Some(s) = &mut v.session { s.cancel(); } cx.notify(); })))
                        .child(button("answer", action, ButtonVariant::Primary)
                            .on_click(cx.listener(move |v,_,_,cx| { if let Some(s) = &mut v.session { s.answer(answer); } cx.notify(); }))))
            }
            Some(Phase::Ready) => col().gap_4()
                .child(badge("Fixture authenticated", true))
                .child(div().text_size(px(22.)).child(self.choice.label()))
                .child(div().text_color(color(Role::Muted)).child("Session request is ready. The mock records the explicit Start action; it does not run the command."))
                .child(row().gap_2()
                    .child(button("ready-cancel", "Cancel", ButtonVariant::Secondary)
                        .on_click(cx.listener(|v,_,_,cx| { if let Some(s) = &mut v.session { s.cancel(); } cx.notify(); })))
                    .child(button("start", "Start mock session", ButtonVariant::Primary)
                        .on_click(cx.listener(|v,_,_,cx| { if let Some(s) = &mut v.session { s.start(); } cx.notify(); })))),
            Some(Phase::Started) => self.finished("Mock session accepted", "No session or process was started.", cx),
            Some(Phase::Rejected) => self.finished("Fixture authentication rejected", "No session was started. Reset the fixture to try again.", cx),
            Some(Phase::Failed) | None => self.finished("Private fixture unavailable", "The protocol stopped safely. Reset to use a fresh socket pair.", cx),
        };
        col()
            .gap_5()
            .w_full()
            .max_w(px(480.))
            .child(div().text_size(px(27.)).child("Mock sign-in"))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(Role::Accent))
                    .child("Development only. No real credentials or host login."),
            )
            .child(body)
    }
    fn finished(&self, title: &'static str, message: &'static str, cx: &mut Context<Self>) -> Div {
        col()
            .gap_4()
            .child(div().text_size(px(20.)).child(title))
            .child(div().text_color(color(Role::Muted)).child(message))
            .child(
                button("reset", "Reset fixture", ButtonVariant::Secondary).on_click(cx.listener(
                    |v, _, _, cx| {
                        v.session = fixture::connect().ok();
                        cx.notify();
                    },
                )),
            )
    }
}
impl Render for Greeter {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        keyboard_group(div().relative())
            .size_full()
            .flex()
            .flex_col()
            .bg(bd_gui::canvas_bg())
            .text_color(color(Role::Body))
            .child(self.chrome(w))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .id("greeter-body")
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .min_h(
                                (w.viewport_size().height - px(bd_gui::HEADER_HEIGHT))
                                    .max(px(460.)),
                            )
                            .flex()
                            .items_center()
                            .justify_center()
                            .p_6()
                            .child(self.panel(cx)),
                    ),
            )
            .children(resize_grips(w))
    }
}

/// The chosen option in a group is prominent; the others stay quiet.
fn choice_variant(chosen: bool) -> ButtonVariant {
    if chosen {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Ghost
    }
}
