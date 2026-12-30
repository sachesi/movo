use crate::i18n::tr;
use crate::message::Message;
use crate::ui::states::{error_view, loading_view, signed_out_view};
use crate::views::{LoadState, restore_scroll};
use meridian_toolkit::{paint, prelude::*};
use movo_core::client::models::NotificationGroup;
use movo_core::storage::seen_notifications::SeenNotifications;

#[derive(Debug, Default)]
pub struct NotificationsState {
    pub groups: LoadState<Vec<NotificationGroup>>,
    pub seen: SeenNotifications,
    pub listed_urls: Vec<String>,
    pub scroll_offset: f32,
}

impl NotificationsState {
    pub fn clear(&mut self) {
        self.groups = LoadState::Idle;
        self.seen = SeenNotifications::default();
        self.listed_urls.clear();
        self.scroll_offset = 0.0;
    }

    pub fn is_unloaded(&self) -> bool {
        matches!(self.groups, LoadState::Idle)
    }

    pub fn unread_count(&self) -> usize {
        self.listed_urls
            .iter()
            .filter(|url| !self.seen.contains(url))
            .count()
    }

    pub fn set_groups(&mut self, groups: Vec<NotificationGroup>) {
        self.listed_urls = groups
            .iter()
            .flat_map(|group| group.items.iter().map(|item| item.url.clone()))
            .collect();
        self.groups = LoadState::Ready(groups);
    }
}

pub fn page(
    state: &NotificationsState,
    signed_in: bool,
    toolbar_h: f32,
    bottom_clearance: f32,
    scroll_restore_gen: u64,
) -> Page<Message> {
    let title = tr!("nav-notifications");
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);

    if !signed_in {
        return Page::new(signed_out_view(
            tr!("notifications-sign-in"),
            Message::OpenSignIn,
        ))
        .title(title);
    }

    match &state.groups {
        LoadState::Idle | LoadState::Loading => {
            Page::new(loading_view(tr!("notifications-loading")))
                .title(title)
                .action(refresh)
        }
        LoadState::Error(message) => Page::new(error_view(
            tr!("notifications-failed"),
            message,
            Message::RefreshActive,
        ))
        .title(title)
        .action(refresh),
        LoadState::Ready(groups) => {
            let group_sections = notification_sections(state, groups);
            if group_sections.is_empty() {
                Page::new(empty_state(
                    "preferences-system-notifications-symbolic",
                    tr!("notifications-empty"),
                ))
                .title(title)
                .action(refresh)
            } else {
                let scrolled = restore_scroll(
                    scroll(Axis::Down, sections(group_sections))
                        .scroll_insets(toolbar_h, bottom_clearance)
                        .on_scrolled(Message::NotificationsScroll),
                    state.scroll_offset,
                    scroll_restore_gen,
                )
                .expand()
                .key("notifications-scroll");
                Page::new(scrolled)
                    .under_toolbar()
                    .title(title)
                    .action(refresh)
            }
        }
    }
}

fn notification_sections(
    state: &NotificationsState,
    groups: &[NotificationGroup],
) -> Vec<Section<Message>> {
    groups
        .iter()
        .filter(|group| !group.items.is_empty())
        .map(|group| {
            let rows = group.items.iter().map(|item| {
                let unread = !state.seen.contains(&item.url);
                let dot = unread.then(|| {
                    empty()
                        .min_size(8.0, 8.0)
                        .exact_radius(4.0)
                        .background(paint::ACCENT)
                        .tooltip(tr!("notifications-unread"))
                        .accessible_name(tr!("notifications-unread"))
                        .align(Align::Center, Align::Center)
                });
                list_row(&item.title)
                    .subtitle(&item.info)
                    .prefix(icon("preferences-system-notifications-symbolic", 16.0))
                    .when_some(dot, ListRow::suffix)
                    .suffix(icon("go-next-symbolic", 16.0))
                    .on_press(Message::NotificationOpen {
                        title: item.title.clone(),
                        url: item.url.clone(),
                    })
                    .key(item.url.clone())
            });
            section(&group.date).rows(rows).key(group.date.clone())
        })
        .collect()
}
