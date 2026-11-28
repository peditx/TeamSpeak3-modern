//! TeamSpeak 3 Modern Client - Main Entry Point
//! Native Windows desktop app built with Rust + GPUI

use gpui::{App, AppContext, Application, WindowBounds, WindowOptions, px};
use ts3_ui::Ts3App;

fn main() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("ts3_app=debug".parse().unwrap())
                .add_directive("ts3_ui=debug".parse().unwrap())
                .add_directive("ts3_core=debug".parse().unwrap())
                .add_directive("ts3_audio=debug".parse().unwrap())
        )
        .init();

    Application::new().run(|cx: &mut AppContext| {
        let bounds = WindowBounds::Windowed(
            gpui::Rectangle::new(
                gpui::point(px(100.0), px(100.0)),
                gpui::size(px(1280.0), px(720.0)),
            )
        );

        cx.open_window(
            WindowOptions {
                window_bounds: Some(bounds),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("TeamSpeak 3 Modern".to_string()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_cx| {}
        ).unwrap();
    });
}