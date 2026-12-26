/// the entry point launches the application

mod app;
mod message;
mod theme;
mod styles;

use iced::{
    Alignment,
    Background,
    Border,
    Color,
    Element,
    Length,
    Theme,
    widget::{
        button,
        column,
        container,
        row,
        text,
        Space,
    },
};

pub fn main() -> iced::Result {
    iced::application(
        Tessera::new,
        Tessera::update,
        Tessera::view,
    )
        .title("Tessera")
        .theme(|_: &Tessera| Theme::Dark)
        .window_size((1100.0, 700.0))
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    Play,
    Navigate(Page),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Home,
    Versions,
    Settings,
}

struct Tessera {
    page: Page,
    status: String,
}

impl Tessera {
    fn new() -> Self {
        Self {
            page: Page::Home,
            status: "Ready to play".into(),
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Play => {
                self.status = "Preparing Minecraft...".into();
            }

            Message::Navigate(page) => {
                self.page = page;
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let sidebar = self.sidebar();

        let content = match self.page {
            Page::Home => self.home(),
            Page::Versions => self.versions(),
            Page::Settings => self.settings(),
        };

        row![
            sidebar,
            content,
        ]
            .spacing(0)
            .into()
    }

    fn sidebar(&self) -> Element<'_, Message> {
        let logo = text("TESSERA")
            .size(26)
            .color(Color::from_rgb(0.35, 0.75, 1.0));

        let home = nav_button(
            "Home",
            self.page == Page::Home,
            Message::Navigate(Page::Home),
        );

        let versions = nav_button(
            "Versions",
            self.page == Page::Versions,
            Message::Navigate(Page::Versions),
        );

        let settings = nav_button(
            "Settings",
            self.page == Page::Settings,
            Message::Navigate(Page::Settings),
        );

        container(
            column![
                logo,
                Space::new().height(45),
                home,
                versions,
                settings,
                Space::new().height(Length::Fill),
                text("Tessera v0.1.0").size(12),
            ]
                .spacing(18)
                .padding(24)
        )
            .width(220)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(
                    Background::Color(
                        Color::from_rgb(0.055, 0.065, 0.09)
                    )
                ),
                ..Default::default()
            })
            .into()
    }

    fn home(&self) -> Element<'_, Message> {
        let heading = text("Welcome back")
            .size(36)
            .color(Color::WHITE);

        let subtitle = text("Your Minecraft experience starts here.")
            .size(15)
            .color(Color::from_rgb(0.6, 0.63, 0.7));

        let game_version = text("MINECRAFT JAVA EDITION")
            .size(13)
            .color(Color::from_rgb(0.35, 0.75, 1.0));

        let version = text("1.21.1")
            .size(22);

        let play = button(
            text("PLAY")
                .size(20)
                .color(Color::WHITE)
        )
            .width(220)
            .padding(18)
            .style(|_, status| {
                let color = match status {
                    button::Status::Hovered => {
                        Color::from_rgb(0.2, 0.65, 0.95)
                    }
                    _ => Color::from_rgb(0.12, 0.48, 0.78),
                };

                button::Style {
                    background: Some(Background::Color(color)),
                    text_color: Color::WHITE,
                    border: Border {
                        radius: 10.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            })
            .on_press(Message::Play);

        let status = text(&self.status)
            .size(13)
            .color(Color::from_rgb(0.55, 0.8, 0.65));

        container(
            column![
                heading,
                subtitle,
                Space::new().height(80),
                game_version,
                version,
                Space::new().height(35),
                play,
                Space::new().height(20),
                status,
            ]
                .spacing(14)
                .align_x(Alignment::Start)
        )
            .padding(55)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(
                    Background::Color(
                        Color::from_rgb(0.075, 0.085, 0.12)
                    )
                ),
                ..Default::default()
            })
            .into()
    }

    fn versions(&self) -> Element<'_, Message> {
        container(
            column![
                text("Minecraft Versions").size(32),
                text("Version management will be here.")
                    .size(15),
            ]
                .spacing(20)
        )
            .padding(50)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn settings(&self) -> Element<'_, Message> {
        container(
            column![
                text("Settings").size(32),
                text("Launcher configuration will be here.")
                    .size(15),
            ]
                .spacing(20)
        )
            .padding(50)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn nav_button(
    label: &'static str,
    active: bool,
    message: Message,
) -> Element<'static, Message> {
    button(text(label).size(16))
        .width(Length::Fill)
        .padding(12)
        .style(move |_, _| button::Style {
            background: Some(Background::Color(
                if active {
                    Color::from_rgb(0.12, 0.25, 0.38)
                } else {
                    Color::TRANSPARENT
                }
            )),
            text_color: Color::WHITE,
            border: Border {
                radius: 7.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .on_press(message)
        .into()
}