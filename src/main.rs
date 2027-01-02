//! Explicit development fixture only. The process never connects to GREETD_SOCK.
mod view;
use bd_gui::ui::App;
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
    let passed = std::rc::Rc::new(std::cell::Cell::new(false));
    let done = passed.clone();
    bd_gui::runtime::RuntimeApp::new()
        .with_headless(headless)
        .with_theme_sync(false)
        .run(move |cx: &mut App| {
            bd_gui::set_theme(bd_gui::DesktopTheme::Dark);
            let Ok(spec) = bd_gui::AppWindowSpec::standard("org.babydragon.greeter") else {
                cx.quit();
                return;
            };
            let spec = spec.with_title("Baby Dragon Greeter · Mock login");
            let opening = bd_gui::runtime::open_window(cx, &spec, |_, _| view::Greeter::new());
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
