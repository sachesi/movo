use super::super::catalog::{has_class, trimmed_text};
use super::super::models::{LinkedItem, Person, Rating, VoiceRating};
use scraper::{ElementRef, Html};

pub(super) fn find_first_tag<'a>(root: ElementRef<'a>, tag: &str) -> Option<ElementRef<'a>> {
    root.descendants()
        .skip(1)
        .filter_map(ElementRef::wrap)
        .find(|el| el.value().name() == tag)
}

pub(super) fn find_first_class<'a>(root: ElementRef<'a>, class: &str) -> Option<ElementRef<'a>> {
    root.descendants()
        .skip(1)
        .filter_map(ElementRef::wrap)
        .find(|el| has_class(*el, class))
}

pub(super) fn linked_names_and_items(cell: ElementRef<'_>) -> (Vec<String>, Vec<LinkedItem>) {
    let mut names = Vec::new();
    let mut items = Vec::new();
    for node in cell.descendants().skip(1) {
        let Some(link) = ElementRef::wrap(node) else {
            continue;
        };
        if link.value().name() != "a" {
            continue;
        }
        let name = trimmed_text(link);
        if let Some(href) = link.value().attr("href") {
            if !name.is_empty() {
                items.push(LinkedItem {
                    name: name.clone(),
                    url: href.to_string(),
                });
            }
        }
        names.push(name);
    }
    (names, items)
}

pub(super) fn people_with_names(cell: ElementRef<'_>) -> (Vec<String>, Vec<Person>) {
    let items = people(cell);
    let names = items.iter().map(|person| person.name.clone()).collect();
    (names, items)
}

pub(super) fn linked_items(cell: ElementRef<'_>) -> Vec<LinkedItem> {
    let mut items = Vec::new();
    for node in cell.descendants().skip(1) {
        let Some(link) = ElementRef::wrap(node) else {
            continue;
        };
        if link.value().name() == "a" {
            if let Some(href) = link.value().attr("href") {
                let name = trimmed_text(link);
                if !name.is_empty() {
                    items.push(LinkedItem {
                        name,
                        url: href.to_string(),
                    });
                }
            }
        }
    }
    items
}

fn people(cell: ElementRef<'_>) -> Vec<Person> {
    let mut items = Vec::new();
    let mut stack = vec![cell];
    while let Some(parent) = stack.pop() {
        let start = stack.len();
        for child in parent.children() {
            let Some(el) = ElementRef::wrap(child) else {
                continue;
            };
            if has_class(el, "person-name-item") {
                let link = el
                    .descendants()
                    .skip(1)
                    .filter_map(ElementRef::wrap)
                    .find(|sub| sub.value().name() == "a" && sub.value().attr("href").is_some())
                    .unwrap_or(el);
                let name = trimmed_text(el);
                if !name.is_empty() {
                    items.push(Person {
                        name,
                        url: link.value().attr("href").unwrap_or_default().to_string(),
                        photo_url: el.value().attr("data-photo").map(str::to_string),
                        role: el.value().attr("data-job").map(str::to_string),
                    });
                }
            } else {
                stack.push(el);
            }
        }
        stack[start..].reverse();
    }
    if !items.is_empty() {
        return items;
    }
    for node in cell.descendants().skip(1) {
        let Some(el) = ElementRef::wrap(node) else {
            continue;
        };
        if el.value().name() == "a" && el.value().attr("href").is_some() {
            let name = trimmed_text(el);
            if !name.is_empty() {
                items.push(Person {
                    name,
                    url: el.value().attr("href").unwrap_or_default().to_string(),
                    photo_url: el.value().attr("data-photo").map(str::to_string),
                    role: el.value().attr("data-job").map(str::to_string),
                });
            }
        }
    }
    items
}

pub(super) fn parse_first_score(text: &str) -> Option<f32> {
    let bytes = text.as_bytes();
    let start = bytes.iter().position(u8::is_ascii_digit)?;
    let mut end = start;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end + 1 < bytes.len() && matches!(bytes[end], b'.' | b',') && bytes[end + 1].is_ascii_digit()
    {
        end += 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
    }
    let slice = &bytes[start..end];
    if slice.len() > 32 {
        return None;
    }
    let mut buf = [0u8; 32];
    for (dst, &src) in buf.iter_mut().zip(slice) {
        *dst = if src == b',' { b'.' } else { src };
    }
    std::str::from_utf8(&buf[..slice.len()]).ok()?.parse().ok()
}

fn parse_votes(text: &str) -> Option<u64> {
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find(')') {
            let inside = &after_open[..close];
            let mut value = 0u64;
            let mut digits = 0usize;
            let mut valid = !inside.is_empty();
            for ch in inside.chars() {
                if ch.is_ascii_digit() {
                    value = value
                        .checked_mul(10)
                        .and_then(|v| v.checked_add(u64::from(ch as u8 - b'0')))
                        .unwrap_or_else(|| {
                            valid = false;
                            0
                        });
                    digits += 1;
                } else if !matches!(ch, ' ' | '\t' | '\n' | '\r' | '\u{00a0}') {
                    valid = false;
                    break;
                }
            }
            if valid && digits > 0 {
                return Some(value);
            }
        }
        rest = after_open;
    }
    None
}

pub(super) fn parse_rating(text: &str) -> Option<Rating> {
    let value = parse_first_score(text)?;
    let raw_name = text.split(':').next().unwrap_or("Rating");
    let mut name = String::new();
    for word in raw_name.split_whitespace() {
        if !name.is_empty() {
            name.push(' ');
        }
        name.push_str(word);
    }
    Some(Rating {
        name,
        value,
        votes: parse_votes(text),
        url: None,
    })
}

pub(super) fn parse_voice_ratings_fragment(raw: &str) -> Vec<VoiceRating> {
    let fragment = Html::parse_fragment(raw);
    let mut out = Vec::new();
    for node in fragment.root_element().descendants() {
        let Some(item) = ElementRef::wrap(node) else {
            continue;
        };
        if !has_class(item, "b-rgstats__list_item") {
            continue;
        }
        let Some(title_el) = find_first_class(item, "title") else {
            continue;
        };
        let Some(count_el) = find_first_class(item, "count") else {
            continue;
        };
        let count_text = trimmed_text(count_el);
        let Some(rating) = parse_first_score(&count_text) else {
            continue;
        };
        out.push(VoiceRating {
            title: trimmed_text(title_el),
            rating,
        });
    }
    out
}
