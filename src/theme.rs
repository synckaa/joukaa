use iced::border::Border;
use iced::widget::{button, container, text_input};
use iced::{Color, Theme};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub text: Color,
    pub muted: Color,
    pub line: Color,
    pub inverse_bg: Color,
    pub inverse_text: Color,
    pub hover: Color,
    pub press: Color,
    pub selection: Color,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: color(0x161513),
            surface: color(0x201e1b),
            text: color(0xf0ede5),
            muted: color(0xaaa49b),
            line: color(0xf0ede5),
            inverse_bg: color(0xf0ede5),
            inverse_text: color(0x161513),
            hover: color(0x2c2a27),
            press: color(0xd8d4ca),
            selection: color(0x3c3933),
        }
    } else {
        Palette {
            bg: color(0xf0eee8),
            surface: color(0xfbf9f4),
            text: color(0x191817),
            muted: color(0x5e5b54),
            line: color(0x191817),
            inverse_bg: color(0x191817),
            inverse_text: color(0xf5f2ea),
            hover: color(0xe2dfd7),
            press: color(0x2d2a26),
            selection: color(0xcbc7bd),
        }
    }
}

pub fn iced_theme(dark: bool) -> Theme {
    let p = palette(dark);
    Theme::custom(
        if dark {
            "Joukaa Brutal Dark"
        } else {
            "Joukaa Brutal"
        },
        iced::theme::Palette {
            background: p.bg,
            text: p.text,
            primary: p.text,
            success: p.text,
            warning: p.text,
            danger: p.text,
        },
    )
}

pub fn page(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.bg.into()),
        text_color: Some(p.text),
        ..container::Style::default()
    }
}

pub fn header(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.inverse_bg.into()),
        text_color: Some(p.inverse_text),
        ..container::Style::default()
    }
}

pub fn card(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.surface.into()),
        text_color: Some(p.text),
        border: border(p),
        ..container::Style::default()
    }
}

pub fn status(p: Palette, active: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(if active { p.inverse_bg } else { p.surface }.into()),
        text_color: Some(if active { p.inverse_text } else { p.text }),
        border: if active { Border::default() } else { border(p) },
        ..container::Style::default()
    }
}

pub fn rule(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.line.into()),
        ..container::Style::default()
    }
}

pub fn notice(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.surface.into()),
        text_color: Some(p.text),
        border: border(p),
        ..container::Style::default()
    }
}

pub fn primary(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let disabled = matches!(status, button::Status::Disabled);

        button::Style {
            background: Some(
                if disabled {
                    p.hover
                } else if hovered {
                    p.press
                } else {
                    p.inverse_bg
                }
                .into(),
            ),
            text_color: if disabled { p.muted } else { p.inverse_text },
            border: Border {
                color: if disabled || hovered {
                    if hovered {
                        p.press
                    } else {
                        p.line
                    }
                } else {
                    p.inverse_bg
                },
                width: 2.0,
                radius: 0.0.into(),
            },
            ..button::Style::default()
        }
    }
}

pub fn outline(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let disabled = matches!(status, button::Status::Disabled);

        button::Style {
            background: Some(if hovered { p.hover } else { p.surface }.into()),
            text_color: if disabled { p.muted } else { p.text },
            border: border(p),
            ..button::Style::default()
        }
    }
}

pub fn input(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, _| text_input::Style {
        background: p.surface.into(),
        border: border(p),
        icon: p.muted,
        placeholder: p.muted,
        value: p.text,
        selection: p.selection,
    }
}

pub fn help(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.surface.into()),
        text_color: Some(p.text),
        border: border(p),
        ..container::Style::default()
    }
}

fn border(p: Palette) -> Border {
    Border {
        color: p.line,
        width: 2.0,
        radius: 0.0.into(),
    }
}

fn color(hex: u32) -> Color {
    Color::from_rgb8(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
    )
}
