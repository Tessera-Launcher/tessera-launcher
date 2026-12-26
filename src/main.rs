mod app;
mod data;
mod message;
mod theme;
mod ui;

use iced::{Size, application, window};

fn main() -> iced::Result {
    application(app::Tessera::new, app::Tessera::update, app::Tessera::view)
        .title("Tessera")
        .theme(app::Tessera::theme)
        .subscription(app::Tessera::subscription)
        .window(window::Settings {
            size: Size::new(1366.0, 768.0),
            min_size: Some(Size::new(1280.0, 640.0)),
            ..Default::default()
        })
        .font(include_bytes!("../assets/fonts/Inter-Regular.otf").as_slice())
        .font(include_bytes!("../assets/fonts/Inter-Medium.otf").as_slice())
        .font(include_bytes!("../assets/fonts/Inter-SemiBold.otf").as_slice())
        .font(include_bytes!("../assets/fonts/Inter-Bold.otf").as_slice())
        .default_font(theme::typography::REGULAR)
        .run()
}
