use crate::i18n::tr;
use crate::message::{Area, Message};
use crate::ui::{area_icon, area_title};
use meridian_toolkit::{paint, prelude::*};

const BROWSE: [Area; 4] = [Area::Home, Area::Catalog, Area::Collections, Area::Search];
const LIBRARY: [Area; 3] = [Area::Favorites, Area::History, Area::Notifications];

pub fn build_sidebar(active: Area, unread_notifications: usize) -> Scroll<Message> {
    let browse_items = BROWSE
        .into_iter()
        .map(|area| nav_item(area, active == area, 0))
        .collect();
    let library_items = LIBRARY
        .into_iter()
        .map(|area| {
            let unread = if area == Area::Notifications {
                unread_notifications
            } else {
                0
            };
            nav_item(area, active == area, unread)
        })
        .collect();

    sidebar([
        (
            sidebar_title(tr!("section-browse")).key("browse"),
            browse_items,
        ),
        (
            sidebar_title(tr!("section-library")).key("library"),
            library_items,
        ),
    ])
}

fn nav_item(area: Area, chosen: bool, unread: usize) -> View<Message> {
    if unread == 0 {
        return sidebar_item(
            area_icon(area),
            area_title(area),
            chosen,
            Message::SelectArea(area),
        )
        .key(area);
    }
    let title = area_title(area);
    let badge = count_badge(u32::try_from(unread).unwrap_or(u32::MAX));
    let shown = row![
        icon(area_icon(area), 16.0).align(Align::Center, Align::Center),
        label(title.clone())
            .ellipsize()
            .align(Align::Start, Align::Center)
            .expand_width(),
        ..badge,
    ]
    .spacing(12.0)
    .margin(Insets::x(14.0))
    .when(chosen, |row| row.foreground(paint::ACCENT_TEXT));

    overlay![shown]
        .min_size(0.0, 40.0)
        .radius(8.0)
        .hover_background(paint::LIST_ROW_HOVER)
        .pressed_background(paint::LIST_ROW_PRESSED)
        .color_transition(Spring::QUICK)
        .when(chosen, |item| item.background(Paint::Foreground(0.1)))
        .on_press(Message::SelectArea(area))
        .role(Role::Tab)
        .accessible_name(title)
        .selected(chosen)
        .key(area)
        .into()
}
