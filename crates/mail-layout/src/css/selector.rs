//! Selectors: to which elements a rule belongs.

use crate::html::Element;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Default, Debug)]
pub(super) struct Simple {
    pub tag: Option<String>,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attributes: Vec<(String, Option<String>)>,
}

impl Simple {
    pub fn fits(&self, element: &Element) -> bool {
        let classes = || element.attribute("class").unwrap_or_default().split_ascii_whitespace();
        self.tag.as_ref().is_none_or(|tag| *tag == element.name)
            && self.id.as_ref().is_none_or(|id| element.attribute("id") == Some(id))
            && self
                .classes
                .iter()
                .all(|class| classes().any(|other| other.eq_ignore_ascii_case(class)))
            && self.attributes.iter().all(|(name, value)| {
                element
                    .attribute(name)
                    .is_some_and(|found| value.as_ref().is_none_or(|value| found == value))
            })
    }
}

/// `None` for selectors that depend on what a person does, or that this crate does not know.
pub(super) fn read(text: &str) -> Option<Vec<(Simple, bool)>> {
    let mut parts: Vec<(Simple, bool)> = Vec::new();
    let text = text.trim().replace('>', " > ");
    for word in text.split_ascii_whitespace() {
        if word == ">" {
            parts.last_mut()?.1 = true;
            continue;
        }
        parts.push((read_simple(word)?, false));
    }
    parts.reverse();
    // The mark belongs to the part that looks for its parent.
    for at in 0..parts.len() {
        parts[at].1 = parts.get(at + 1).is_some_and(|part| part.1);
    }
    (!parts.is_empty()).then_some(parts)
}

fn read_simple(word: &str) -> Option<Simple> {
    let mut simple = Simple::default();
    let mut rest = word;
    if let Some(link) = word.strip_suffix(":link") {
        simple.attributes.push(("href".into(), None));
        rest = link;
    }
    while let Some(first) = rest.chars().next() {
        let start = usize::from(matches!(first, '.' | '#' | '['));
        if first == '[' {
            let end = rest.find(']')?;
            let (name, value) = match rest[1..end].split_once('=') {
                Some((name, value)) => (name, Some(value.trim_matches(['"', '\'']).to_string())),
                None => (&rest[1..end], None),
            };
            if name.ends_with(['~', '|', '^', '$', '*']) {
                return None;
            }
            simple.attributes.push((name.to_ascii_lowercase(), value));
            rest = &rest[end + 1..];
            continue;
        }
        let end = rest[start..].find(['.', '#', '[', ':']).map_or(rest.len(), |at| at + start);
        let name = rest[start..end].replace('\\', "");
        if name.is_empty() {
            return None;
        }
        match first {
            '.' => simple.classes.push(name.to_ascii_lowercase()),
            '#' => simple.id = Some(name),
            '*' => {}
            _ => simple.tag = Some(name.to_ascii_lowercase()),
        }
        rest = &rest[end..];
    }
    Some(simple)
}
