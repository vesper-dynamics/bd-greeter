//! Explicit development fixture only. The process never connects to GREETD_SOCK.
mod view;
use bd_gui::ui::{App, AppContext};
use std::time::Duration;

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args == ["--help"] || args == ["-h"] {
        println!(
            "bd-greeter --fixture | --headless-check\nNative GPUI greetd development preview. Never talks to host greetd."
        );
        return;
    }
    let headless = args == ["--headless-check"];
    if !headless && args != ["--fixture"] {
        eprintln!("Explicit --fixture required. Real login is not enabled.");
        std::process::exit(2);
    }
    let application = if headless {
        bd_gui::headless_application()
    } else {
        bd_gui::application()
    };
    let passed = std::rc::Rc::new(std::cell::Cell::new(false));
    let done = passed.clone();
    application.run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        bd_gui::set_theme(bd_gui::DesktopTheme::Dark);
        let Ok(spec) = bd_gui::AppWindowSpec::standard("org.babydragon.greeter") else {
            cx.quit();
            return;
        };
        let opening = cx.open_window(spec.options(cx, None), move |w, cx| {
            w.set_window_title("Baby Dragon Greeter · Mock login");
            cx.new(|_| view::Greeter::new())
        });
        cx.spawn(async move |cx| match opening.await {
            Ok(_) => {
                cx.update(|cx| cx.activate(true));
                if headless {
                    cx.background_executor()
                        .timer(Duration::from_millis(200))
                        .await;
                    done.set(true);
                    cx.update(|cx| cx.quit())
                }
            }
            Err(_) => {
                eprintln!("Could not open greeter fixture window");
                cx.update(|cx| cx.quit())
            }
        })
        .detach();
    });
    if headless && !passed.get() {
        std::process::exit(1)
    }
    if headless {
        println!("PASS synthetic headless greeter");
    }
}
