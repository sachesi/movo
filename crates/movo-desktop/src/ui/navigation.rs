use crate::i18n::tr;
use crate::message::{Area, Message};
use crate::ui::{area_icon, area_title};
use meridian_toolkit::{paint, prelude::*, style::control_radius};

pub const PRIMARY_TABS: [Area; 5] = [
    Area::Home,
    Area::Catalog,
    Area::Collections,
    Area::Favorites,
    Area::History,
];

pub const NARROW_BAR_CLEARANCE: f32 = 72.0;

/// Window width below which the five-tab switcher moves to the floating bottom
/// bar instead of dropping into a second row below the toolbar title pill.
pub const COMPACT_NAV_WIDTH: f32 = 880.0;

pub fn apply_root_chrome(
    page: Page<Message>,
    active: Area,
    unread_notifications: usize,
    compact_nav: bool,
) -> Page<Message> {
    let search_btn = icon_button("system-search-symbolic", tr!("nav-search"))
        .when(active == Area::Search, Button::suggested)
        .on_press(Message::SelectArea(Area::Search));

    let notif_btn = notifications_toolbar_item(active == Area::Notifications, unread_notifications);

    let page = page.leading(search_btn).action(notif_btn);

    if compact_nav {
        page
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

fn notifications_toolbar_item(active: bool, unread: usize) -> View<Message> {
    let btn = icon_button(
        "preferences-system-notifications-symbolic",
        tr!("nav-notifications"),
    )
    .when(active, Button::suggested)
    .on_press(Message::SelectArea(Area::Notifications));

    let view = ToolbarItem::into_toolbar_item(btn);
    if unread == 0 || active {
        return view;
    }
    let badge_text = if unread > 99 {
        "99+".to_owned()
    } else {
        unread.to_string()
    };
    let dot = overlay![
        label(badge_text)
            .font(Font::SMALL.bold().tabular())
            .color(paint::ON_ACCENT)
            .margin(Insets::xy(4.0, 0.0))
    ]
    .min_size(14.0, 14.0)
    .radius(control_radius(14.0))
    .background(paint::ACCENT)
    .align(Align::End, Align::Start);

    overlay![view, dot].into()
}

pub fn narrow_bottom_bar(active: Area) -> View<Message> {
    let tabs = PRIMARY_TABS.into_iter().map(|area| {
        let chosen = area == active;
        let name = area_title(area);
        icon_button(area_icon(area), name.clone())
            .when(!chosen, Button::flat)
            .when(chosen, Button::suggested)
            .on_press(Message::SelectArea(area))
            .role(Role::Tab)
            .accessible_name(name)
            .selected(chosen)
            .key(area)
    });
    capsule(tabs)
        .role(Role::TabList)
        .align(Align::Center, Align::End)
        .margin(Insets::default().bottom(14.0))
        .slide_fade_transition(Spring::QUICK, 0.0, 16.0)
        .key("narrow-bottom-bar")
}
