/// the entry point launches the application
mod app;
mod ui;
mod message;
mod theme;

use iced::application;

fn main() -> iced::Result {
    application(
        app::Tessera::new,
        app::Tessera::update,
        app::Tessera::view,
    )
    .title("Tessera").run()
}