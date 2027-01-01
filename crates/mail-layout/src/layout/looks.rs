//! The look of every element, from the outer ones to the inner ones.

use crate::css::{apply_all, declarations, defaults, presentation, Display, Look, Sheet};
use crate::html::{Document, Node, NodeId};
use alloc::rc::Rc;
use alloc::vec::Vec;

/// One look for each node; texts have that of the element around them.
pub(super) fn all(html: &Document) -> Vec<Rc<Look>> {
    let sheet = Sheet::read(&html.styles);
    let page = Rc::new(Look::page());
    let mut looks = alloc::vec![Rc::clone(&page); html.nodes.len()];
    let mut path = Vec::new();
    visit(html, &sheet, Document::ROOT, &page, &mut path, &mut looks);
    looks
}

fn visit(
    html: &Document,
    sheet: &Sheet,
    at: NodeId,
    around: &Rc<Look>,
    path: &mut Vec<NodeId>,
    looks: &mut [Rc<Look>],
) {
    let Node::Element(element) = &html.nodes[at] else {
        looks[at] = Rc::clone(around);
        return;
    };
    let mut look = around.inherit();
    defaults(&mut look, around, &element.name);
    if element.name == "a" && element.attribute("href").is_some() {
        (look.color, look.underline) = ([0, 0, 238], true);
    }
    presentation(&mut look, around, element);
    let own: Vec<_> =
        element.attribute("style").map(|style| declarations(style).collect()).unwrap_or_default();
    let rules = sheet.matching(html, path, element);
    let own = own.iter().map(|(name, value, important)| (name.as_str(), *value, *important));
    apply_all(&mut look, around, rules.into_iter().chain(own));
    // Underlining goes on below an element that has none itself.
    look.underline |= around.underline;
    look.strike |= around.strike;
    if at == Document::ROOT {
        // The margins of the paper take the place of those of the window.
        look.display = Display::Block;
        look.margin = Look::page().margin;
    }
    let look = Rc::new(look);
    looks[at] = Rc::clone(&look);
    if look.display == Display::None {
        return;
    }
    path.push(at);
    for &child in &element.children {
        visit(html, sheet, child, &look, path, looks);
    }
    path.pop();
}
