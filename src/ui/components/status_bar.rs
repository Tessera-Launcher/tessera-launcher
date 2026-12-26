use iced::widget::{Space, container, row, text};
use iced::{Center, Element, Fill, Length};

use crate::app::{Launch, Tessera};
use crate::message::Message;
use crate::theme::colors::{self, alpha};
use crate::theme::{spacing, typography};
use crate::ui::components::common::{fill, fill_rounded};

const TOTAL_GB: f32 = 32.0;
const BUSY_GB: f32 = 16.3;

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let game = match app.launch {
        Launch::Running { profile } => app
            .profiles
            .iter()
            .find(|p| p.id == profile)
            .map_or(0.0, |p| p.memory.min(TOTAL_GB - BUSY_GB)),
        _ => 0.0,
    };
    let used = BUSY_GB + game;
    let portion = ((used / TOTAL_GB * 100.0) as u16).clamp(1, 99);

    let meter = row![
        container(Space::new())
            .width(Length::FillPortion(portion))
            .height(6.0)
            .style(fill_rounded(colors::TEXT_MUTED, 3.0)),
        container(Space::new())
            .width(Length::FillPortion(100 - portion))
            .height(6.0)
            .style(fill_rounded(alpha(iced::Color::WHITE, 0.08), 3.0)),
    ];

    let content = row![
        text("Память компьютера")
            .size(11.0)
            .color(colors::TEXT_MUTED),
        container(meter).width(100.0),
        text(format!("занято {used:.1} из {TOTAL_GB:.0} GB"))
            .size(11.0)
            .font(typography::MEDIUM)
            .color(colors::TEXT_SECONDARY),
        Space::new().width(Fill),
        text("Tessera 0.4.2").size(11.0).color(colors::TEXT_FAINT),
    ]
    .spacing(10.0)
    .align_y(Center);

    container(content)
        .width(Fill)
        .height(spacing::STATUS_HEIGHT)
        .padding([0.0, 14.0])
        .center_y(spacing::STATUS_HEIGHT)
        .style(fill(colors::BACKGROUND))
        .into()
}
