//! HTML as mails hold it: read leniently into a tree.

mod names;
mod references;
mod tokens;
mod tree;

use references::decode;
pub(crate) use tree::{parse_with, Document, Element, Node, NodeId};

/// Elements that have no end tag.
fn is_empty_element(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "wbr"
    )
}

#[cfg(test)]
pub(crate) use tree::parse;
