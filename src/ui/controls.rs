use iced::widget::{column, row, text, text_input};
use iced::{Element, Length};

use crate::app::App;
use crate::message::Message;
use crate::theme;
use crate::ui::widgets;

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.palette();

    let port = if app.running() {
        column![
            widgets::subheading("Port", p),
            row![
                text(app.port().to_string())
                    .size(14)
                    .font(widgets::MONO)
                    .color(p.text),
                text("Stop the connection to change.")
                    .size(12)
                    .color(p.muted),
            ]
            .spacing(10)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(8)
    } else {
        let mut port = column![
            widgets::subheading("Port", p),
            row![
                text_input("10808", &app.port_input)
                    .on_input(Message::PortChanged)
                    .on_submit(Message::ApplyPort)
                    .padding([9, 11])
                    .size(12)
                    .width(Length::Fixed(110.0))
                    .style(theme::input(p)),
                iced::widget::button(text("APPLY").size(10).font(widgets::MONO).color(p.text),)
                    .on_press(Message::ApplyPort)
                    .padding([9, 11])
                    .style(theme::outline(p)),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(8);

        if let Some(error) = &app.port_error {
            port = port.push(widgets::error(error, p));
        }

        port
    };

    column![
        port,
        row![
            widgets::label("Appearance", p),
            widgets::choice("Light", !app.settings.dark, Message::SetDark(false), p),
            widgets::choice("Dark", app.settings.dark, Message::SetDark(true), p),
        ]
        .spacing(10)
        .align_y(iced::Alignment::Center),
    ]
    .spacing(16)
    .into()
}
