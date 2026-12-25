use super::{attach_shortcuts, player_shortcut_section};
use crate::i18n::tr;
use crate::message::Message;
use meridian_toolkit::prelude::*;
use meridian_toolkit::testing::AppDriver;

struct ShortcutHost;

impl App for ShortcutHost {
    type Message = Message;

    fn update(&mut self, _message: Message) {}

    fn body(&self, _cx: &Context) -> Body<Message> {
        attach_shortcuts(Body::page(Page::new(label("Movo")).title("Movo")))
    }
}

#[test]
fn player_shortcuts_are_listed_in_keyboard_shortcuts_dialog() {
    let section = player_shortcut_section();
    assert_eq!(section.title, tr!("shortcuts-player"));
    let keys: Vec<Vec<&str>> = section
        .shortcuts
        .iter()
        .map(|(_, accels)| accels.iter().map(String::as_str).collect())
        .collect();
    assert_eq!(
        keys,
        vec![
            vec!["Space"],
            vec!["f", "F11"],
            vec!["m"],
            vec!["Left"],
            vec!["Right"],
            vec!["Up"],
            vec!["Down"],
            vec!["Escape"],
        ]
    );

    let mut driver = AppDriver::new(|_| ShortcutHost);
    driver.press("Window Menu");
    driver.press("Keyboard Shortcuts");
    assert!(driver.shows(&tr!("shortcuts-player")));
    assert!(driver.shows(&tr!("shortcuts-player-play-pause")));
    assert!(driver.shows(&tr!("shortcuts-player-fullscreen")));
    assert!(driver.shows(&tr!("shortcuts-player-mute")));
    assert!(driver.shows(&tr!("shortcuts-player-seek-back")));
    assert!(driver.shows(&tr!("shortcuts-player-seek-forward")));
    assert!(driver.shows(&tr!("shortcuts-player-volume-up")));
    assert!(driver.shows(&tr!("shortcuts-player-volume-down")));
    assert!(driver.shows(&tr!("shortcuts-player-close")));
}
