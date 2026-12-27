mod anim;
mod app;
mod backend;
mod message;
mod model;
mod theme;
mod ui;

use iced::{Size, application, window};
use lighty_launcher::prelude::AppState;

fn main() -> anyhow::Result<()> {
    AppState::init("Tessera")?;
    // Смещение часового пояса надёжно читается только до запуска потоков.
    let offset = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    app::set_offset(offset);

    application(app::Tessera::new, app::Tessera::update, app::Tessera::view)
        .title("Tessera")
        .theme(app::Tessera::theme)
        .subscription(app::Tessera::subscription)
        .window(window::Settings {
            size: Size::new(1366.0, 650.0),
            min_size: Some(Size::new(1100.0, 600.0)),
            // Своя шапка окна, как в макете.
            decorations: false,
            ..Default::default()
        })
        .font(include_bytes!("../assets/fonts/Inter-Regular.otf").as_slice())
        .font(include_bytes!("../assets/fonts/Inter-Medium.otf").as_slice())
        .font(include_bytes!("../assets/fonts/Inter-SemiBold.otf").as_slice())
        .font(include_bytes!("../assets/fonts/Inter-Bold.otf").as_slice())
        .font(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice())
        .font(include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf").as_slice())
        .default_font(theme::REGULAR)
        .run()?;
    Ok(())
}
