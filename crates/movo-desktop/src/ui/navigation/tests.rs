use super::apply_root_chrome;
use crate::i18n::tr;
use crate::message::{Area, Message};
use meridian_toolkit::prelude::*;
use meridian_toolkit::testing::AppDriver;

struct ChromeHost {
    area: Area,
    unread: usize,
}

impl App for ChromeHost {
    type Message = Message;

    fn update(&mut self, message: Message) {
        if let Message::SelectArea(area) = message {
            self.area = area;
        }
    }

    fn body(&self, cx: &Context) -> Body<Message> {
        let page = apply_root_chrome(
            Page::new(label("Content")).title("Home"),
            self.area,
            self.unread,
            cx.narrow(),
        );
        Body::page(page)
    }
}

#[test]
fn notifications_button_uses_badge_without_exposing_raw_count_as_label() {
    let mut app = AppDriver::new(|_| ChromeHost {
        area: Area::Home,
        unread: 7,
    });
    assert!(app.shows(&tr!("nav-notifications")));
    assert!(
        !app.shows("7"),
        "toolbar badge should paint via Button::badge rather than replacing the icon button with text"
    );

    app.press(&tr!("nav-notifications"));
    assert_eq!(app.with(|state| state.area), Area::Notifications);
}
