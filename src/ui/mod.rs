mod controls;
mod guide;
mod widgets;

use iced::widget::{column, container, row, scrollable, space, svg, text};
use iced::{Alignment, Element, Length};

use crate::app::App;
use crate::message::Message;
use crate::theme::{self, Palette};

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.palette();
    let running = app.running();

    let logo = if app.settings.dark {
        svg::Handle::from_memory(include_bytes!("../../assets/logo-j-header-dark.svg").as_slice())
    } else {
        svg::Handle::from_memory(include_bytes!("../../assets/logo-j-header-light.svg").as_slice())
    };

    let header = container(
        row![
            svg(logo)
                .width(Length::Fixed(38.0))
                .height(Length::Fixed(38.0)),
            text("Joukaa")
                .size(24)
                .font(widgets::BRAND)
                .color(p.inverse_text),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([14, 24])
    .width(Length::Fill)
    .style(theme::header(p));

    let status_word = if running { "ACTIVE" } else { "OFF" };
    let status_block = container(
        text(status_word)
            .size(38)
            .font(widgets::HEAVY)
            .color(if running { p.inverse_text } else { p.text }),
    )
    .padding([2, 12])
    .style(theme::status(p, running));

    let action = if running {
        widgets::outline("Stop", Message::ToggleProxy, p)
    } else {
        widgets::primary("Start", Message::ToggleProxy, p)
    };

    let card = container(
        column![
            row![
                widgets::label_help(
                    "Connection",
                    "Joukaa runs on this computer. While active, browser connections can use it.",
                    p,
                ),
                space::horizontal(),
                widgets::small_outline("Copy", Message::CopyAddress, p),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fill),
            row![
                status_block,
                text(app.address())
                    .size(13)
                    .font(widgets::MONO)
                    .color(p.text),
            ]
            .spacing(14)
            .align_y(Alignment::Center),
            action,
        ]
        .spacing(16)
        .width(Length::Fill),
    )
    .padding(20)
    .width(Length::Fill)
    .style(theme::card(p));

    let browser = column![
        widgets::label_help(
            "Use in browser",
            "Turn this on once so browsers use Joukaa. Previous settings are restored when turned off.",
            p,
        ),
        auto_setup(app, p),
        guide::view(app),
    ]
    .spacing(10)
    .width(Length::Fill);

    let settings = column![
        widgets::label_help(
            "Settings",
            "Change the port only if it conflicts. Appearance switches the interface theme. Settings are saved automatically.",
            p,
        ),
        controls::view(app),
    ]
    .spacing(12)
    .width(Length::Fill);

    let mut footer = column![].spacing(8).width(Length::Fill);

    let tray_note = if app.tray_ok {
        "Closing the window hides Joukaa. The connection keeps running."
    } else {
        "Closing the window stops Joukaa and its connection."
    };

    footer = footer.push(
        row![
            text(tray_note).size(11).color(p.muted),
            space::horizontal(),
            widgets::small_outline("Quit", Message::Quit, p),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    );
    footer = footer.push(
        text("Joukaa does not keep history.")
            .size(10)
            .color(p.muted),
    );

    let mut content = column![card].spacing(20).width(Length::Fill);

    if let Some(status) = &app.status {
        content = content.push(
            container(
                text(status.clone())
                    .size(12)
                    .font(widgets::BOLD)
                    .color(p.text),
            )
            .padding([10, 12])
            .width(Length::Fill)
            .style(theme::notice(p)),
        );
    }

    content = content
        .push(browser)
        .push(widgets::divider(p))
        .push(settings)
        .push(widgets::divider(p))
        .push(footer);

    let content = content.max_width(540.0);

    let centered = container(content)
        .width(Length::Fill)
        .center_x(Length::Fill);

    let page = container(scrollable(centered).height(Length::Fill).direction(
        scrollable::Direction::Vertical(scrollable::Scrollbar::hidden()),
    ))
    .padding([20, 26])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(theme::page(p));

    column![header, page].into()
}

fn auto_setup<'a>(app: &'a App, p: Palette) -> Element<'a, Message> {
    if !app.system_supported {
        return widgets::body("Automatic setup is not available on this desktop.", p);
    }

    if app.system_active() {
        return column![
            widgets::body("Active.", p),
            widgets::outline("Disable automatically", Message::SetSystemProxy(false), p),
        ]
        .spacing(8)
        .into();
    }

    if app.running() {
        column![
            widgets::body("Not active.", p),
            widgets::primary("Enable automatically", Message::SetSystemProxy(true), p),
        ]
        .spacing(8)
        .into()
    } else {
        column![
            widgets::body("Start the connection first.", p),
            widgets::disabled("Enable automatically", p),
        ]
        .spacing(8)
        .into()
    }
}
