use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{
    Button, Scrollable, Space, Svg, button, column, container, image, mouse_area, row, scrollable,
    svg, text, text_input,
};
use iced::{Center, Color, Element, Fill, Gradient, Length, gradient};

use crate::anim::Anim;
use crate::app::Tessera;
use crate::backend::files;

use crate::message::Message;
use crate::model::{Build, Loader};
use crate::theme::*;
use crate::ui::{icons, style};

pub fn icon<'a>(data: &'static [u8], size: f32, color: Color) -> Svg<'a> {
    svg(svg::Handle::from_memory(data))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
}

pub fn picture<'a>(data: &'static [u8], size: f32) -> Svg<'a> {
    svg(svg::Handle::from_memory(data)).width(size).height(size)
}

pub fn head<'a>(handle: &image::Handle, size: f32) -> Element<'a, Message> {
    image(handle.clone())
        .width(size)
        .height(size)
        .filter_method(image::FilterMethod::Nearest)
        .border_radius(size / 4.0)
        .into()
}

pub fn scroll<'a>(content: impl Into<Element<'a, Message>>) -> Scrollable<'a, Message> {
    scrollable(content)
        .direction(Direction::Vertical(
            Scrollbar::new().width(5).scroller_width(5).margin(2),
        ))
        .style(style::scroll)
}

pub fn line<'a>() -> Element<'a, Message> {
    container(Space::new())
        .width(Fill)
        .height(1.0)
        .style(style::solid(LINE))
        .into()
}

pub fn vline<'a>(height: impl Into<Length>) -> Element<'a, Message> {
    container(Space::new())
        .width(1.0)
        .height(height)
        .style(style::solid(LINE))
        .into()
}

pub fn icon_button<'a>(data: &'static [u8], size: f32, on_press: Message) -> Button<'a, Message> {
    button(
        container(icon(data, size * 0.5, TEXT_SECONDARY))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(size)
    .height(size)
    .padding(0)
    .style(style::ghost(TEXT_SECONDARY))
    .on_press(on_press)
}

pub fn labelled<'a>(data: &'static [u8], label: &'a str, color: Color) -> Element<'a, Message> {
    row![
        icon(data, 12.0, color),
        text(label).size(11.5).font(SEMIBOLD).color(color),
    ]
    .spacing(6.0)
    .align_y(Center)
    .into()
}

pub fn badge<'a>(label: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    container(text(label).size(9.5).font(MONO).color(TEXT_SECONDARY))
        .padding([2.0, 6.0])
        .style(style::boxed(BADGE, Color::TRANSPARENT, 4.0))
        .into()
}

fn shaded<'a>(
    content: Element<'a, Message>,
    size: f32,
    (top, bottom): (u32, u32),
    radius: f32,
) -> Element<'a, Message> {
    let color = |hex: u32| Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
    container(content)
        .center_x(size)
        .center_y(size)
        .style(move |_| container::Style {
            background: Some(
                Gradient::from(
                    gradient::Linear::new(iced::Degrees(135.0))
                        .add_stop(0.0, color(top))
                        .add_stop(1.0, color(bottom)),
                )
                .into(),
            ),
            border: iced::border::rounded(radius),
            ..Default::default()
        })
        .into()
}

fn emblem(loader: Loader) -> &'static [u8] {
    match loader {
        Loader::Fabric => icons::FABRIC,
        Loader::NeoForge => icons::NEOFORGE,
        Loader::Vanilla => icons::VANILLA,
    }
}

pub fn cube<'a>(size: f32) -> Element<'a, Message> {
    shaded(
        picture(icons::FABRIC, size * 0.55).into(),
        size,
        (0x2f2f2f, 0x1c1e1d),
        6.0,
    )
}

pub fn avatar_handle(build: u64, name: &str) -> image::Handle {
    image::Handle::from_path(files::instance_dir(build).join(name))
}

pub fn picture_tile<'a>(handle: image::Handle, size: f32) -> Element<'a, Message> {
    image(handle)
        .width(size)
        .height(size)
        .content_fit(iced::ContentFit::Cover)
        .border_radius(size / 4.0)
        .into()
}

pub fn emblem_tile<'a>(loader: Loader, size: f32) -> Element<'a, Message> {
    shaded(
        picture(emblem(loader), size / 2.0).into(),
        size,
        (0x2f2f2f, 0x1c1e1d),
        size / 4.0,
    )
}

pub fn pack_tile<'a>(build: &Build, size: f32) -> Element<'a, Message> {
    match &build.avatar {
        Some(name) => picture_tile(avatar_handle(build.id, name), size),
        None => emblem_tile(build.loader, size),
    }
}

pub fn server_tile<'a>(
    app: &'a Tessera,
    address: &str,
    size: f32,
    opacity: f32,
) -> Element<'a, Message> {
    if let Some(handle) = app.server_icons.get(address) {
        return image(handle.clone())
            .width(size)
            .height(size)
            .border_radius(size / 5.0)
            .opacity(opacity)
            .into();
    }
    let letter = address.chars().next().unwrap_or('?').to_ascii_uppercase();
    container(
        text(letter.to_string())
            .size(size * 0.46)
            .font(BOLD)
            .color(TEXT_SECONDARY),
    )
    .center_x(size)
    .center_y(size)
    .style(style::boxed(BADGE, Color::TRANSPARENT, size / 5.0))
    .into()
}

pub fn build_tile<'a>(build: &Build) -> Element<'a, Message> {
    if let Some(name) = &build.avatar {
        return picture_tile(avatar_handle(build.id, name), 40.0);
    }
    const SHADES: [(u32, u32); 5] = [
        (0x3a3d3f, 0x222425),
        (0x35393b, 0x202324),
        (0x434343, 0x262626),
        (0x363636, 0x212121),
        (0x3c3c3c, 0x232524),
    ];
    let shade = SHADES[(build.id.saturating_sub(1) % 5) as usize];
    shaded(
        picture(emblem(build.loader), 18.0).into(),
        40.0,
        shade,
        10.0,
    )
}

pub fn logo<'a>(
    app: &'a Tessera,
    url: Option<&str>,
    name: &str,
    size: f32,
    opacity: f32,
) -> Element<'a, Message> {
    match url.and_then(|url| app.icons.get(url)?.as_ref()) {
        Some(handle) => image(handle.clone())
            .width(size)
            .height(size)
            .content_fit(iced::ContentFit::Cover)
            .border_radius(if size > 60.0 { 16.0 } else { 7.0 })
            .opacity(opacity)
            .into(),
        None => letters(name, size),
    }
}

pub fn letters<'a>(name: &str, size: f32) -> Element<'a, Message> {
    let mut words = name.split_whitespace();
    let initials: String = match (words.next(), words.next()) {
        (Some(a), Some(b)) => a.chars().take(1).chain(b.chars().take(1)).collect(),
        _ => name.chars().take(2).collect(),
    };
    shaded(
        text(initials)
            .size(size * 0.29)
            .font(BOLD)
            .color(Color::from_rgb8(0xc8, 0xc8, 0xc8))
            .into(),
        size,
        (0x2b2c2c, 0x1f2020),
        if size > 60.0 { 16.0 } else { 7.0 },
    )
}

pub fn empty<'a>(
    title: &'a str,
    description: impl text::IntoFragment<'a>,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut content = column![
        text(title).size(14.0).font(SEMIBOLD),
        text(description).size(12.0).color(TEXT_MUTED),
    ]
    .spacing(8.0)
    .align_x(Center);
    if let Some(action) = action {
        content = content.push(action);
    }
    container(content).center_x(Fill).padding(48.0).into()
}

pub fn downloads(n: u64) -> String {
    let short = |value: f64, unit: &str| {
        let text = format!("{value:.1}");
        format!("{}{unit}", text.trim_end_matches(".0"))
    };
    match n {
        1_000_000.. => short(n as f64 / 1e6, "M"),
        1_000.. => short(n as f64 / 1e3, "K"),
        _ => n.to_string(),
    }
}

pub fn size(bytes: u64) -> String {
    if bytes >= 1 << 20 {
        format!("{:.1} MB", bytes as f64 / f64::from(1 << 20))
    } else {
        format!("{} KB", bytes.div_ceil(1024))
    }
}

pub fn search<'a>(
    placeholder: &str,
    value: &str,
    width: f32,
    on_input: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    container(
        row![
            icon(icons::SEARCH, 12.0, TEXT_MUTED),
            text_input(placeholder, value)
                .on_input(on_input)
                .size(11.5)
                .padding(0)
                .style(style::bare_input),
        ]
        .spacing(7.0)
        .align_y(Center),
    )
    .width(width)
    .height(28.0)
    .center_y(28.0)
    .padding([0.0, 9.0])
    .style(style::boxed(INSET, Color::TRANSPARENT, 6.0))
    .into()
}

pub fn mix(from: Color, to: Color, t: f32) -> Color {
    let from = if from.a == 0.0 {
        Color { a: 0.0, ..to }
    } else {
        from
    };
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    Color {
        r: lerp(from.r, to.r),
        g: lerp(from.g, to.g),
        b: lerp(from.b, to.b),
        a: lerp(from.a, to.a),
    }
}

pub fn hover<'a>(key: Anim, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    mouse_area(content)
        .on_enter(Message::Hover(key.clone(), true))
        .on_exit(Message::Hover(key, false))
        .into()
}

pub fn switch<'a>(t: f32, width: f32, height: f32, on_press: Message) -> Element<'a, Message> {
    let knob = height - if height > 17.0 { 6.0 } else { 5.0 };
    let gap = (height - knob) / 2.0;
    let gray = |a: f32| Color::from_rgba8(0x96, 0x96, 0x96, a);
    let track = mix(gray(0.14), gray(0.28), t);
    let color = mix(TEXT_MUTED, PRIMARY, t);
    let circle = container(Space::new())
        .width(knob)
        .height(knob)
        .style(style::boxed(color, Color::TRANSPARENT, knob / 2.0));
    mouse_area(
        container(circle)
            .width(width)
            .height(height)
            .padding(iced::Padding {
                top: gap,
                left: gap + (width - knob - 2.0 * gap) * t,
                right: 0.0,
                bottom: 0.0,
            })
            .style(style::boxed(track, Color::TRANSPARENT, height / 2.0)),
    )
    .on_press(on_press)
    .interaction(iced::mouse::Interaction::Pointer)
    .into()
}
