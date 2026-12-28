// Без этого на Windows при запуске из Проводника/архива открывается пустая консоль,
// закрытие которой завершает лаунчер.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod anim;
mod app;
mod backend;
mod message;
mod model;
mod theme;
mod ui;

use iced::{Color, Size, application, window};
use lighty_launcher::prelude::AppState;

const UI_SCALE: f32 = 1.15;
pub const INITIAL_SIZE: Size = Size::new(1366.0, 650.0);
pub const MIN_SIZE: Size = Size::new(1100.0, 600.0);

fn main() -> anyhow::Result<()> {
    AppState::init("Tessera")?;
    // Смещение часового пояса надёжно читается только до запуска потоков.
    let offset = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    app::set_offset(offset);

    application(app::Tessera::new, app::Tessera::update, app::Tessera::view)
        .title("Tessera")
        .theme(app::Tessera::theme)
        // Немного увеличиваем весь интерфейс поверх системного масштаба.
        .scale_factor(|_| UI_SCALE)
        // Прозрачный фон холста: скруглённые углы окна не закрашиваются.
        .style(|_, _| iced::theme::Style {
            background_color: Color::TRANSPARENT,
            text_color: crate::theme::TEXT,
        })
        .subscription(app::Tessera::subscription)
        .window(window::Settings {
            size: INITIAL_SIZE,
            min_size: Some(MIN_SIZE),
            position: window::Position::Centered,
            // Своя шапка окна, как в макете.
            decorations: false,
            transparent: true,
            resizable: true,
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
