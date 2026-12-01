use iced::font::{Family, Weight};
use iced::widget::{button, container, row, space, text, tooltip};
use iced::{alignment, Alignment, Element, Font, Length};

use crate::message::Message;
use crate::theme::{self, Palette};

#[cfg(target_os = "linux")]
const UI_SANS: Family = Family::Name("DejaVu Sans");
#[cfg(target_os = "windows")]
const UI_SANS: Family = Family::Name("Segoe UI");
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
const UI_SANS: Family = Family::SansSerif;

pub const HEAVY: Font = Font {
    family: UI_SANS,
    weight: Weight::Bold,
    ..Font::DEFAULT
};

pub const BOLD: Font = Font {
    family: UI_SANS,
    weight: Weight::Bold,
    ..Font::DEFAULT
};

pub const MONO: Font = Font {
    family: Family::Monospace,
    weight: Weight::Bold,
    ..Font::MONOSPACE
};

#[cfg(target_os = "linux")]
pub const BRAND: Font = Font {
    family: Family::Name("Nimbus Sans"),
    weight: Weight::Bold,
    ..Font::DEFAULT
};

#[cfg(target_os = "windows")]
pub const BRAND: Font = Font {
    family: Family::Name("Segoe UI"),
    weight: Weight::Bold,
    ..Font::DEFAULT
};

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub const BRAND: Font = Font {
    weight: Weight::Bold,
    ..Font::DEFAULT
};

pub fn label<'a>(value: &'a str, p: Palette) -> Element<'a, Message> {
    text(value.to_uppercase())
        .size(10)
        .font(MONO)
        .color(p.muted)
        .into()
}

pub fn label_help<'a>(
    value: &'a str,
    explanation: impl Into<String>,
    p: Palette,
) -> Element<'a, Message> {
    row![label(value, p), help(explanation.into(), p)]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
}

pub fn help<'a>(explanation: String, p: Palette) -> Element<'a, Message> {
    let mark = container(text("?").size(10).font(MONO).color(p.text))
        .width(16)
        .height(16)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center)
        .style(theme::help(p));

    tooltip::Tooltip::new(
        mark,
        container(text(explanation).size(11).color(p.text).width(Length::Fill))
            .padding(10)
            .width(Length::Fixed(230.0)),
        tooltip::Position::Right,
    )
    .gap(6)
    .padding(0)
    .style(theme::help(p))
    .snap_within_viewport(true)
    .into()
}

pub fn subheading<'a>(value: &'a str, p: Palette) -> Element<'a, Message> {
    text(value).size(15).font(BOLD).color(p.text).into()
}

pub fn subheading_help<'a>(
    value: &'a str,
    explanation: impl Into<String>,
    p: Palette,
) -> Element<'a, Message> {
    row![subheading(value, p), help(explanation.into(), p)]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

pub fn body<'a>(value: impl Into<String>, p: Palette) -> Element<'a, Message> {
    text(value.into())
        .size(12)
        .color(p.muted)
        .width(Length::Fill)
        .into()
}

pub fn error<'a>(value: impl Into<String>, p: Palette) -> Element<'a, Message> {
    text(format!("! {}", value.into()))
        .size(12)
        .font(BOLD)
        .color(p.text)
        .width(Length::Fill)
        .into()
}

pub fn primary<'a>(value: &'a str, message: Message, p: Palette) -> Element<'a, Message> {
    button(
        text(value.to_uppercase())
            .size(12)
            .font(BOLD)
            .color(p.inverse_text),
    )
    .on_press(message)
    .padding([13, 16])
    .width(Length::Fill)
    .style(theme::primary(p))
    .into()
}

pub fn outline<'a>(value: &'a str, message: Message, p: Palette) -> Element<'a, Message> {
    button(text(value.to_uppercase()).size(12).font(BOLD).color(p.text))
        .on_press(message)
        .padding([13, 16])
        .width(Length::Fill)
        .style(theme::outline(p))
        .into()
}

pub fn small_outline<'a>(value: &'a str, message: Message, p: Palette) -> Element<'a, Message> {
    button(text(value.to_uppercase()).size(10).font(MONO).color(p.text))
        .on_press(message)
        .padding([7, 9])
        .style(theme::outline(p))
        .into()
}

pub fn choice<'a>(
    value: &'a str,
    active: bool,
    message: Message,
    p: Palette,
) -> Element<'a, Message> {
    let color = if active { p.inverse_text } else { p.text };
    let button = button(text(value.to_uppercase()).size(10).font(MONO).color(color))
        .on_press(message)
        .padding([7, 10]);

    if active {
        button.style(theme::primary(p)).into()
    } else {
        button.style(theme::outline(p)).into()
    }
}

pub fn divider<'a>(p: Palette) -> Element<'a, Message> {
    container(space::vertical())
        .height(Length::Fixed(2.0))
        .width(Length::Fill)
        .style(theme::rule(p))
        .into()
}

pub fn disabled<'a>(value: &'a str, p: Palette) -> Element<'a, Message> {
    button(
        text(value.to_uppercase())
            .size(12)
            .font(BOLD)
            .color(p.muted),
    )
    .padding([13, 16])
    .width(Length::Fill)
    .style(theme::outline(p))
    .into()
}
