#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[macro_use]
mod i18n;
mod anim;
mod app;
mod backend;
mod message;
mod model;
mod shape;
mod tabs;
mod theme;
mod ui;

use iced::{Color, Size, application, window};
use lighty_launcher::prelude::AppState;

const UI_SCALE: f32 = 1.15;
pub const INITIAL_SIZE: Size = Size::new(1366.0, 650.0);
pub const MIN_SIZE: Size = Size::new(1000.0, 580.0);

fn main() -> anyhow::Result<()> {
    AppState::init("Tessera")?;
    let offset = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    app::set_offset(offset);

    application(app::Tessera::new, app::Tessera::update, app::Tessera::view)
        .title("Tessera")
        .theme(app::Tessera::theme)
        .scale_factor(|_| UI_SCALE)
        .style(|_, _| iced::theme::Style {
            background_color: if cfg!(windows) {
                crate::theme::BACKGROUND
            } else {
                Color::TRANSPARENT
            },
            text_color: crate::theme::TEXT,
        })
        .subscription(app::Tessera::subscription)
        .window(window::Settings {
            size: INITIAL_SIZE,
            min_size: Some(MIN_SIZE),
            position: window::Position::Centered,
            decorations: false,
            transparent: !cfg!(windows),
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
