//! Главное окно: верхняя панель, серверы, открытая сборка и всплывающие окна.

use iced::alignment::{Horizontal, Vertical};
use iced::overlay::menu;
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, pick_list, row, scrollable, stack, text,
    text_input,
};
use iced::{Border, Center, Color, Element, Fill, Padding, Shadow, Theme};

use crate::app::Tessera;
use crate::data::{Profile, SubTab};
use crate::message::Message;
use crate::theme::colors::{self, alpha};
use crate::theme::{spacing, typography};
use crate::ui::components::common::{boxed, divider, fill, primary, separator, underline_tab};
use crate::ui::components::{header, settings, sidebar, status_bar, topbar};
use crate::ui::icons;
use crate::ui::pages::{logs, mods, runtime};

pub fn view(app: &Tessera) -> Element<'_, Message> {
    let workspace: Element<'_, Message> = match app.profile() {
        Some(profile) => workspace(app, profile),
        None => empty(),
    };

    let base = container(column![
        topbar::view(app),
        divider(),
        row![
            sidebar::view(app),
            separator(0.0).height(Fill),
            container(workspace)
                .width(Fill)
                .height(Fill)
                .style(fill(colors::SURFACE)),
        ]
        .height(Fill),
        divider(),
        status_bar::view(app),
    ])
    .width(Fill)
    .height(Fill)
    .style(fill(colors::BACKGROUND));

    // stack всегда один и тот же, чтобы не сбрасывались прокрутка и фокус.
    let mut layers = stack![base];

    if app.all_profiles_open {
        let menu = container(opaque(topbar::all_profiles_menu(app)))
            .width(Fill)
            .height(Fill)
            .align_x(Horizontal::Right)
            .padding(Padding {
                top: spacing::TOPBAR_HEIGHT,
                right: 150.0,
                bottom: 0.0,
                left: 0.0,
            });
        layers = layers.push(opaque(mouse_area(menu).on_press(Message::CloseMenus)));
    }

    if let (Some(draft), Some(profile)) = (&app.settings, app.profile()) {
        let dialog = container(opaque(settings::view(app, profile, draft)))
            .center_x(Fill)
            .center_y(Fill)
            .style(fill(alpha(Color::BLACK, 0.65)));
        layers = layers.push(opaque(mouse_area(dialog).on_press(Message::CloseSettings)));
    }

    if let Some((message, _)) = &app.notice {
        let toast = container(text(message).size(12.0))
            .padding([10.0, 14.0])
            .style(boxed(colors::ELEVATED, colors::BORDER_HOVER, 10.0));
        layers = layers.push(
            container(toast)
                .width(Fill)
                .height(Fill)
                .align_x(Horizontal::Right)
                .align_y(Vertical::Bottom)
                .padding(Padding {
                    top: 0.0,
                    right: 16.0,
                    bottom: spacing::STATUS_HEIGHT + 14.0,
                    left: 0.0,
                }),
        );
    }

    layers.into()
}

fn workspace<'a>(app: &'a Tessera, profile: &'a Profile) -> Element<'a, Message> {
    let tabs = row![
        underline_tab(
            Some(icons::PACKAGE),
            "Моды",
            (!profile.installed.is_empty()).then_some(profile.installed.len()),
            app.sub_tab == SubTab::Mods,
            Message::SubTab(SubTab::Mods),
        ),
        underline_tab(
            Some(icons::SLIDERS_HORIZONTAL),
            "Среда и JVM",
            None,
            app.sub_tab == SubTab::Runtime,
            Message::SubTab(SubTab::Runtime),
        ),
        underline_tab(
            Some(icons::SCROLL_TEXT),
            "Логи",
            None,
            app.sub_tab == SubTab::Logs,
            Message::SubTab(SubTab::Logs),
        ),
    ]
    .spacing(6.0)
    .padding([0.0, 12.0]);

    let page = match app.sub_tab {
        SubTab::Mods => mods::view(app, profile),
        SubTab::Runtime => runtime::view(profile),
        SubTab::Logs => logs::view(app, profile),
    };

    column![
        header::view(app, profile),
        divider(),
        tabs,
        divider(),
        scrollable(container(page).width(Fill).padding(spacing::PAGE)).height(Fill),
    ]
    .into()
}

fn empty<'a>() -> Element<'a, Message> {
    container(
        column![
            text("Нет открытых вкладок")
                .size(17.0)
                .font(typography::SEMIBOLD),
            text("Откройте сборку через «Все сборки» или создайте новую.")
                .size(12.0)
                .color(colors::TEXT_MUTED),
            Space::new().height(6.0),
            button(text("Новый профиль").size(12.0).font(typography::SEMIBOLD))
                .padding([9.0, 16.0])
                .style(primary)
                .on_press(Message::NewProfile),
        ]
        .spacing(8.0)
        .align_x(Center),
    )
    .center_x(Fill)
    .center_y(Fill)
    .into()
}

// Стили полей ввода и выпадающих списков.

pub fn input_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut style = text_input::default(theme, status);
    let focused = matches!(status, text_input::Status::Focused { .. });
    style.background = colors::ELEVATED.into();
    style.border = Border {
        color: if focused {
            alpha(colors::ACCENT, 0.6)
        } else {
            colors::BORDER
        },
        width: 1.0,
        radius: spacing::RADIUS.into(),
    };
    style.icon = colors::TEXT_FAINT;
    style.placeholder = colors::TEXT_FAINT;
    style.value = colors::TEXT_PRIMARY;
    style.selection = alpha(colors::ACCENT, 0.3);
    style
}

pub fn pick_style(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let mut style = pick_list::default(theme, status);
    style.background = colors::ELEVATED.into();
    style.text_color = colors::TEXT_SECONDARY;
    style.handle_color = colors::TEXT_MUTED;
    style.border = Border {
        color: colors::BORDER,
        width: 1.0,
        radius: spacing::RADIUS.into(),
    };
    style
}

pub fn menu_style(theme: &Theme) -> menu::Style {
    let mut style = menu::default(theme);
    style.background = colors::ELEVATED.into();
    style.text_color = colors::TEXT_SECONDARY;
    style.selected_text_color = colors::TEXT_PRIMARY;
    style.selected_background = alpha(Color::WHITE, 0.08).into();
    style.border = Border {
        color: colors::BORDER_HOVER,
        width: 1.0,
        radius: spacing::RADIUS.into(),
    };
    style.shadow = Shadow::default();
    style
}
