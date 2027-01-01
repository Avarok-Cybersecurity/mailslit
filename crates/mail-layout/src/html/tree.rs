//! The tree of elements. Missing and misplaced end tags are mended as browsers do in the cases that mails have.

use super::tokens::{Token, Tokens};
use super::{decode, is_empty_element};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The place of a node in the document.
pub(crate) type NodeId = usize;

/// Elements deeper than this are put beside each other.
const DEEPEST: usize = 200;

pub(crate) struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<NodeId>,
}

impl Element {
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(other, _)| other == name).map(|(_, value)| value.as_str())
    }
}

pub(crate) enum Node {
    Element(Element),
    Text(String),
}

pub(crate) struct Document {
    pub nodes: Vec<Node>,
    /// The text of all `style` elements.
    pub styles: String,
}

impl Document {
    /// The element that holds everything. It has the number 0.
    pub const ROOT: NodeId = 0;

    pub fn element(&self, at: NodeId) -> Option<&Element> {
        match self.nodes.get(at)? {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        }
    }

    fn add(&mut self, parent: NodeId, node: Node) -> NodeId {
        let at = self.nodes.len();
        self.nodes.push(node);
        if let Some(Node::Element(element)) = self.nodes.get_mut(parent) {
            element.children.push(at);
        }
        at
    }
}

/// The same, with other HTML as the first content of the body.
pub(crate) fn parse_with(html: &str, first: &str) -> Document {
    let mut document = parse(html);
    let header = parse(first);
    let count = document.nodes.len();
    let mut added: Vec<NodeId> = Vec::new();
    for (at, node) in header.nodes.into_iter().enumerate() {
        // The numbers of the added nodes go on behind the others. The root of the header is left out.
        let moved = |ids: Vec<NodeId>| ids.into_iter().map(|id| id + count - 1).collect();
        match node {
            Node::Element(element) if at == 0 => added = moved(element.children),
            Node::Element(element) => {
                let children = moved(element.children);
                document.nodes.push(Node::Element(Element { children, ..element }));
            }
            text => document.nodes.push(text),
        }
    }
    if let Node::Element(root) = &mut document.nodes[Document::ROOT] {
        root.children.splice(0..0, added);
    }
    document
}

/// Reads HTML. What is not shown in any case is left out: scripts, the head, and the styles, which are kept aside.
pub(crate) fn parse(html: &str) -> Document {
    let root = Element { name: "body".into(), attributes: Vec::new(), children: Vec::new() };
    let mut document = Document { nodes: alloc::vec![Node::Element(root)], styles: String::new() };
    let mut open: Vec<(NodeId, String)> = alloc::vec![(Document::ROOT, "body".into())];
    let mut tokens = Tokens::new(html);
    while let Some(token) = tokens.next() {
        match token {
            Token::Text(text) => {
                // Texts directly in a table are only the spaces between its tags, or stand before it in browsers.
                let parent = open.last().map_or(0, |(at, _)| *at);
                document.add(parent, Node::Text(decode(text).into_owned()));
            }
            Token::End(name) => close(&mut open, &name),
            Token::Start { name, attributes, closed } => match name.as_str() {
                "html" | "body" => {
                    if let Node::Element(root) = &mut document.nodes[0] {
                        root.attributes.extend(attributes);
                    }
                }
                "head" => {}
                "style" => {
                    document.styles.push_str(tokens.raw("style"));
                    document.styles.push('\n');
                }
                "script" | "title" | "noscript" | "template" | "iframe" | "object" | "svg"
                | "xml" | "math" | "textarea" | "select" => {
                    if !closed {
                        tokens.raw(&name);
                    }
                }
                _ => {
                    mend(&mut open, &name);
                    let parent = open.last().map_or(0, |(at, _)| *at);
                    let element = Element { name: name.clone(), attributes, children: Vec::new() };
                    let at = document.add(parent, Node::Element(element));
                    // `<o:p/>` of Word is closed, `<div/>` is not.
                    if !is_empty_element(&name)
                        && !(closed && name.contains(':'))
                        && open.len() < DEEPEST
                    {
                        open.push((at, name));
                    }
                }
            },
        }
    }
    document
}

fn close(open: &mut Vec<(NodeId, String)>, name: &str) {
    for at in (1..open.len()).rev() {
        if open[at].1 == name {
            open.truncate(at);
            return;
        }
        // An end tag inside a cell cannot close what is around the table.
        if matches!(open[at].1.as_str(), "td" | "th")
            && !matches!(name, "tr" | "tbody" | "thead" | "tfoot" | "table")
        {
            return;
        }
    }
}

/// Closes what has to end before this element begins.
fn mend(open: &mut Vec<(NodeId, String)>, name: &str) {
    let (closes, stops): (&[&str], &[&str]) = match name {
        "li" => (&["li"], &["ul", "ol", "table", "td", "th"]),
        "dd" | "dt" => (&["dd", "dt"], &["dl", "table", "td", "th"]),
        "option" => (&["option"], &[]),
        "td" | "th" => (&["td", "th"], &["tr", "table"]),
        "tr" => (&["tr"], &["table"]),
        "tbody" | "thead" | "tfoot" => (&["tbody", "thead", "tfoot"], &["table"]),
        "address" | "blockquote" | "center" | "div" | "dl" | "fieldset" | "form" | "h1" | "h2"
        | "h3" | "h4" | "h5" | "h6" | "hr" | "ol" | "p" | "pre" | "table" | "ul" => {
            (&["p"], &["table", "td", "th", "div", "li", "blockquote", "center"])
        }
        _ => return,
    };
    for at in (1..open.len()).rev() {
        let other = open[at].1.as_str();
        if closes.contains(&other) {
            open.truncate(at);
            return;
        }
        if stops.contains(&other) {
            return;
        }
    }
}

/// For tests: the tree in brackets.
impl core::fmt::Debug for Document {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        fn show(document: &Document, at: NodeId) -> String {
            match &document.nodes[at] {
                Node::Text(text) => text.trim().to_string(),
                Node::Element(element) => {
                    let parts: Vec<String> =
                        element.children.iter().map(|&child| show(document, child)).collect();
                    alloc::format!("{}({})", element.name, parts.join(" "))
                }
            }
        }
        out.write_str(&show(self, Document::ROOT))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trees_are_mended() {
        for (html, expected) in [
            ("<p>a<p>b", "body(p(a) p(b))"),
            ("<ul><li>a<li>b<ul><li>c</ul></ul>d", "body(ul(li(a) li(b ul(li(c)))) d)"),
            ("<table><tr><td>a<td>b<tr><td>c</table>d", "body(table(tr(td(a) td(b)) tr(td(c))) d)"),
            (
                "<html><head><title>x</title><style>p{}</style></head><BODY>a<br>b</body></html>",
                "body(a br() b)",
            ),
            ("<div>a</span>b</div>c", "body(div(a b) c)"),
            ("<p>x<o:p/>y</p><!-- z --><![if !x]>v<![endif]>", "body(p(x o:p() y) v)"),
            ("a < b <i>c", "body(a < b i(c))"),
            ("<script>if (a</b) '<p>'</script>x", "body(x)"),
            ("<td><div>a</td></div>b", "body(td(div(a)) b)"),
        ] {
            assert_eq!(alloc::format!("{:?}", parse(html)).replace("  ", " "), expected, "{html}");
        }
    }

    #[test]
    fn attributes_are_read() {
        let document = parse("<A HREF=\"x?a=1&amp;b=2\" title='a\"b' name=c disabled>t</a>");
        let link = document.element(1).unwrap();
        let read = ["href", "title", "name", "disabled", "x"].map(|name| link.attribute(name));
        assert_eq!(read, [Some("x?a=1&b=2"), Some("a\"b"), Some("c"), Some(""), None]);
    }

    #[test]
    fn nesting_without_end_stays_flat() {
        let document = parse(&"<div>".repeat(100_000));
        assert_eq!(document.nodes.len(), 100_001);
    }
}
