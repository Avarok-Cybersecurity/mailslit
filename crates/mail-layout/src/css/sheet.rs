//! Style sheets: rules, and which of them fit an element.

use super::declarations;
use super::selector::{read, Simple};
use crate::html::{Document, Element, NodeId};
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// What a mail is as wide as, in pixels, for rules that ask for it.
const SCREEN: f32 = 717.0;
/// So many comparisons are enough for any mail that a person wrote.
const MOST_STEPS: u32 = 5_000_000;

#[derive(Debug)]
struct Rule {
    /// From the right to the left; `true`: the next one has to be the parent.
    parts: Vec<(Simple, bool)>,
    weight: (u32, u32, u32),
    order: usize,
    declarations: usize,
}

/// The rules of a mail.
#[derive(Default)]
pub(crate) struct Sheet {
    rules: Vec<Rule>,
    /// Under the class, the id or the tag of the element that a rule is for.
    places: BTreeMap<String, Vec<usize>>,
    declarations: Vec<Vec<(String, String, bool)>>,
    steps: core::cell::Cell<u32>,
}

impl Sheet {
    pub fn read(text: &str) -> Self {
        let mut sheet = Sheet::default();
        let text = without_comments(text);
        sheet.rules(&text, 0);
        sheet
    }

    fn rules(&mut self, mut text: &str, depth: u8) {
        while let Some(open) = text.find(['{', ';']) {
            let head = text[..open].trim();
            if text.as_bytes()[open] == b';' {
                text = &text[open + 1..];
                continue;
            }
            let end = closing(&text[open..]).map_or(text.len(), |at| at + open);
            let inner = text.get(open + 1..end).unwrap_or_default();
            if let Some(condition) = head.strip_prefix("@media") {
                if depth < 4 && applies(condition) {
                    self.rules(inner, depth + 1);
                }
            } else if !head.starts_with('@') {
                self.add(head, inner);
            }
            text = text.get(end + 1..).unwrap_or_default();
        }
    }

    fn add(&mut self, selectors: &str, inner: &str) {
        let number = self.declarations.len();
        self.declarations.push(
            declarations(inner)
                .map(|(name, value, important)| (name, value.to_string(), important))
                .collect(),
        );
        for selector in selectors.split(',') {
            let Some(parts) = read(selector) else { continue };
            let count =
                |f: &dyn Fn(&Simple) -> usize| parts.iter().map(|(part, _)| f(part) as u32).sum();
            let weight = (
                count(&|part| usize::from(part.id.is_some())),
                count(&|part| part.classes.len() + part.attributes.len()),
                count(&|part| usize::from(part.tag.is_some())),
            );
            let Some((target, _)) = parts.first() else { continue };
            let key = match target {
                Simple { id: Some(id), .. } => alloc::format!("#{id}"),
                Simple { classes, .. } if !classes.is_empty() => alloc::format!(".{}", classes[0]),
                Simple { tag: Some(tag), .. } => tag.clone(),
                _ => "*".into(),
            };
            self.places.entry(key).or_default().push(self.rules.len());
            self.rules.push(Rule { parts, weight, order: self.rules.len(), declarations: number });
        }
    }

    /// The declarations for an element, the weakest first. `path` leads from the root to its parent.
    pub fn matching(
        &self,
        document: &Document,
        path: &[NodeId],
        element: &Element,
    ) -> Vec<(&str, &str, bool)> {
        let mut keys: Vec<String> = alloc::vec!["*".into(), element.name.clone()];
        keys.extend(element.attribute("id").map(|id| alloc::format!("#{id}")));
        let classes = element.attribute("class").unwrap_or_default();
        keys.extend(
            classes
                .split_ascii_whitespace()
                .map(|class| alloc::format!(".{}", class.to_ascii_lowercase())),
        );
        let mut found: Vec<&Rule> = keys
            .iter()
            .filter_map(|key| self.places.get(key))
            .flatten()
            .map(|&at| &self.rules[at])
            .filter(|rule| self.fits(document, path, element, &rule.parts))
            .collect();
        found.sort_by_key(|rule| (rule.weight, rule.order));
        found
            .into_iter()
            .flat_map(|rule| &self.declarations[rule.declarations])
            .map(|(name, value, important)| (name.as_str(), value.as_str(), *important))
            .collect()
    }

    fn fits(
        &self,
        document: &Document,
        path: &[NodeId],
        element: &Element,
        parts: &[(Simple, bool)],
    ) -> bool {
        self.steps.set(self.steps.get() + 1);
        if self.steps.get() > MOST_STEPS {
            return false;
        }
        let Some(((target, _), mut rest)) = parts.split_first() else { return false };
        if !target.fits(element) {
            return false;
        }
        let mut direct = parts[0].1;
        let mut above = path.iter().rev();
        while let Some(((part, next), others)) = rest.split_first() {
            loop {
                let Some(element) = above.next().and_then(|&at| document.element(at)) else {
                    return false;
                };
                self.steps.set(self.steps.get() + 1);
                if part.fits(element) {
                    break;
                }
                if direct {
                    return false;
                }
            }
            (direct, rest) = (*next, others);
        }
        true
    }
}

fn without_comments(text: &str) -> String {
    let text = text.replace("<!--", "").replace("-->", "");
    let (mut out, mut rest) = (String::with_capacity(text.len()), text.as_str());
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        rest = rest[at + 2..].split_once("*/").map_or("", |(_, rest)| rest);
    }
    out.push_str(rest);
    out
}

/// The place of the bracket that closes the first one.
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether rules for some screens are for this page too.
fn applies(condition: &str) -> bool {
    condition.to_ascii_lowercase().split(',').any(|one| {
        let asked = |name: &str| {
            let value = one.split_once(name)?.1.trim_start().strip_prefix(':')?;
            super::values::points(value.split(')').next()?, 12.0).map(|points| points / 0.75)
        };
        !one.contains("print")
            && !one.contains("not ")
            && !one.contains("prefers-")
            && !one.contains("device-pixel-ratio")
            && asked("max-width").is_none_or(|width| width >= SCREEN)
            && asked("min-width").is_none_or(|width| width <= SCREEN)
            && asked("max-device-width").is_none_or(|width| width >= SCREEN)
    })
}
