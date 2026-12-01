use iced::widget::column;
use iced::{Element, Length};

use crate::app::App;
use crate::message::Message;
use crate::ui::widgets;

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.palette();
    let address = app.address();

    column![
        widgets::subheading_help(
            "Brave, Chrome, Edge",
            format!(
                "Follow the automatic setup above. If that does not work, set {address} in the browser network settings."
            ),
            p,
        ),
        widgets::subheading_help(
            "Firefox",
            format!(
                "Open Settings, Network, then choose Use system proxy settings. If unavailable, set HTTP and HTTPS to {address}."
            ),
            p,
        ),
    ]
    .spacing(8)
    .width(Length::Fill)
    .into()
}
