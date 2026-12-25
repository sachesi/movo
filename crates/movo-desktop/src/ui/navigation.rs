use crate::i18n::tr;
use crate::message::{Area, Message};
use crate::ui::{area_icon, area_title};
use meridian_toolkit::prelude::*;

pub const PRIMARY_TABS: [Area; 5] = [
    Area::Home,
    Area::Catalog,
    Area::Collections,
    Area::Favorites,
    Area::History,
];

pub fn apply_root_chrome(
    page: Page<Message>,
    active: Area,
    unread_notifications: usize,
    narrow: bool,
) -> Page<Message> {
    let search_btn = icon_button("system-search-symbolic", tr!("nav-search"))
        .active(active == Area::Search)
        .on_press(Message::SelectArea(Area::Search));

    let notif_btn = notifications_toolbar_item(active == Area::Notifications, unread_notifications);

    let page = page.leading(search_btn).action(notif_btn);

    if narrow {
        page.bottom_bar(narrow_bottom_bar(active))
    } else {
        let names: Vec<String> = PRIMARY_TABS.into_iter().map(area_title).collect();
        let chosen = PRIMARY_TABS
            .iter()
            .position(|tab| *tab == active)
            .unwrap_or(usize::MAX);
        let switcher = view_switcher(names, chosen, |index| {
            Message::SelectArea(PRIMARY_TABS.get(index).copied().unwrap_or(Area::Home))
        });
        page.middle(switcher)
    }
}

fn notifications_toolbar_item(active: bool, unread: usize) -> Button<Message> {
    let badge = if active {
        0
    } else {
        u32::try_from(unread).unwrap_or(u32::MAX)
    };
    icon_button(
        "preferences-system-notifications-symbolic",
        tr!("nav-notifications"),
    )
    .active(active)
    .badge(badge)
    .on_press(Message::SelectArea(Area::Notifications))
}

pub fn narrow_bottom_bar(active: Area) -> View<Message> {
    let tabs = PRIMARY_TABS.into_iter().map(|area| {
        let chosen = area == active;
        let name = area_title(area);
        icon_button(area_icon(area), name.clone())
            .active(chosen)
            .on_press(Message::SelectArea(area))
            .role(Role::Tab)
            .accessible_name(name)
            .selected(chosen)
            .key(area)
    });
    capsule(tabs)
        .role(Role::TabList)
        .slide_fade_transition(Spring::QUICK, 0.0, 16.0)
        .key("narrow-bottom-bar")
}

#[cfg(test)]
mod tests;
