//! Formatted text between the app's blocks (`wameedh_supa::text`) and the nodes the editor
//! holds. Nothing here reads or writes HTML as words: nodes are made one by one, and only
//! what a block can say is read back, so nothing typed or pasted becomes markup.

use leptos::prelude::*;
use wameedh_supa::text::{Block, Piece, Site};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, Node};

/// The address a typed text stands for: a link as it is, an email, or a site without its https.
pub fn link_for(typed: &str) -> Option<String> {
    let s = typed.trim();
    if s.is_empty() || s.contains(char::is_whitespace) {
        return None;
    }
    if s.starts_with("https://") || s.starts_with("http://") || s.starts_with("mailto:") {
        return Some(s.to_string());
    }
    if s.contains('@') && !s.contains('/') {
        return Some(format!("mailto:{s}"));
    }
    let host = s.split('/').next().unwrap_or_default();
    (host.contains('.') && !host.starts_with('.') && !host.ends_with('.') && !s.contains(':'))
        .then(|| format!("https://{s}"))
}

pub fn tag(node: &Node) -> String {
    node.node_name().to_ascii_lowercase()
}

fn children(node: &Node) -> Vec<Node> {
    let all = node.child_nodes();
    (0..all.length()).filter_map(|k| all.item(k)).collect()
}

fn is_block(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "div" | "ul" | "ol" | "pre" | "table" | "figure" | "blockquote" | "h1" | "h2" | "h3"
    )
}

/// What stands in this node, as pieces.
pub fn read_inline(node: &Node, mark: &Piece, out: &mut Vec<Piece>) {
    for c in children(node) {
        read_node(&c, mark, out);
    }
}

fn read_node(c: &Node, mark: &Piece, out: &mut Vec<Piece>) {
    match c.node_type() {
        Node::TEXT_NODE => out.push(Piece {
            t: c.text_content()
                .unwrap_or_default()
                .replace('\u{a0}', " ")
                .replace('\u{200b}', ""),
            ..mark.clone()
        }),
        Node::ELEMENT_NODE => {
            let line = || Piece {
                t: "\n".into(),
                ..Piece::default()
            };
            let tag = tag(c);
            let mut m = mark.clone();
            match tag.as_str() {
                "br" => return out.push(line()),
                "b" | "strong" => m.b = true,
                "i" | "em" => m.i = true,
                "u" => m.u = true,
                "a" => {
                    m.href = c
                        .dyn_ref::<Element>()
                        .and_then(|e| e.get_attribute("href"))
                        .and_then(|h| link_for(&h))
                }
                _ => {}
            }
            // A block inside a line (Enter in some browsers): a line break before it.
            if is_block(&tag) && !out.is_empty() {
                out.push(line());
            }
            read_inline(c, &m, out);
        }
        _ => {}
    }
}

/// A list's items; a list inside one comes after it.
fn read_items(list: &Node) -> Vec<Vec<Piece>> {
    let mut items = Vec::new();
    for li in children(list) {
        let name = tag(&li);
        if name == "ul" || name == "ol" {
            items.extend(read_items(&li));
            continue;
        }
        let mut own = Vec::new();
        let mut inner = Vec::new();
        if li.node_type() == Node::TEXT_NODE {
            read_node(&li, &Piece::default(), &mut own);
        }
        for c in children(&li) {
            if matches!(tag(&c).as_str(), "ul" | "ol") {
                inner.extend(read_items(&c));
            } else {
                read_node(&c, &Piece::default(), &mut own);
            }
        }
        if li.node_type() == Node::ELEMENT_NODE || !own.iter().all(|p| p.t.trim().is_empty()) {
            items.push(own);
        }
        items.extend(inner);
    }
    items
}

/// A piece of code's words, its lines kept. The break `code` ends with isn't one of them.
pub fn read_code(pre: &Node) -> String {
    let mut out = Vec::new();
    read_inline(pre, &Piece::default(), &mut out);
    let mut t: String = out.into_iter().map(|p| p.t).collect();
    if pre.last_child().is_some_and(|c| tag(&c) == "br") {
        t.pop();
    }
    t
}

fn read_figure(el: &Element) -> Option<Block> {
    if let Some(at) = el.get_attribute("data-at") {
        return Some(Block::Clip {
            at: Site::of(&at)?,
            id: el.get_attribute("data-id")?,
            name: el.get_attribute("data-name").filter(|n| !n.is_empty()),
        });
    }
    let file = el.get_attribute("data-file")?;
    let name = el.get_attribute("data-name").filter(|n| !n.is_empty());
    Some(if el.get_attribute("data-k").as_deref() == Some("video") {
        Block::Video { file, name }
    } else {
        Block::Picture {
            file,
            name,
            gif: el.has_attribute("data-gif"),
        }
    })
}

/// The editor's nodes as blocks.
pub fn read(root: &Node) -> Vec<Block> {
    let mut out = Vec::new();
    read_into(root, &mut out);
    out
}

fn read_into(node: &Node, out: &mut Vec<Block>) {
    let mut loose: Vec<Piece> = Vec::new();
    for c in children(node) {
        let name = tag(&c);
        if !is_block(&name) {
            if name == "br" {
                out.push(Block::P {
                    c: std::mem::take(&mut loose),
                });
            } else {
                read_node(&c, &Piece::default(), &mut loose);
            }
            continue;
        }
        if !loose.is_empty() {
            out.push(Block::P {
                c: std::mem::take(&mut loose),
            });
        }
        match name.as_str() {
            "ul" => out.push(Block::Ul {
                items: read_items(&c),
            }),
            "ol" => out.push(Block::Ol {
                items: read_items(&c),
            }),
            "pre" => out.push(Block::Code { t: read_code(&c) }),
            "table" => {
                let rows = c
                    .dyn_ref::<Element>()
                    .and_then(|t| t.query_selector_all("tr").ok())
                    .map(|rows| {
                        (0..rows.length())
                            .filter_map(|k| rows.item(k))
                            .map(|r| {
                                children(&r)
                                    .iter()
                                    .map(|cell| {
                                        let mut v = Vec::new();
                                        read_inline(cell, &Piece::default(), &mut v);
                                        v
                                    })
                                    .collect()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                out.push(Block::Table { rows });
            }
            "figure" => out.extend(c.dyn_ref::<Element>().and_then(read_figure)),
            _ if children(&c).iter().any(|x| is_block(&tag(x))) => read_into(&c, out),
            _ => {
                let mut v = Vec::new();
                read_inline(&c, &Piece::default(), &mut v);
                out.push(Block::P { c: v });
            }
        }
    }
    if !loose.is_empty() {
        out.push(Block::P { c: loose });
    }
}

pub fn make(name: &str, class: &str) -> Option<HtmlElement> {
    let el = document().create_element(name).ok()?;
    if !class.is_empty() {
        el.set_class_name(class);
    }
    el.dyn_into().ok()
}

/// Puts pieces in a node, as nodes.
pub fn fill_inline(el: &Node, pieces: &[Piece]) {
    let doc = document();
    for p in pieces {
        for (n, line) in p.t.split('\n').enumerate() {
            if n > 0
                && let Ok(br) = doc.create_element("br")
            {
                let _ = el.append_child(&br);
            }
            if line.is_empty() {
                continue;
            }
            let mut node: Node = doc.create_text_node(line).into();
            for (on, tag) in [(p.u, "u"), (p.i, "i"), (p.b, "b")] {
                if on && let Ok(w) = doc.create_element(tag) {
                    let _ = w.append_child(&node);
                    node = w.into();
                }
            }
            if let Some(href) = &p.href
                && let Ok(a) = doc.create_element("a")
            {
                let _ = a.set_attribute("href", href);
                let _ = a.append_child(&node);
                node = a.into();
            }
            let _ = el.append_child(&node);
        }
    }
}

/// A node the caret can stand in while it says nothing.
fn or_break(el: &HtmlElement) {
    if !el.has_child_nodes()
        && let Some(br) = make("br", "")
    {
        let _ = el.append_child(&br);
    }
}

pub fn paragraph(c: &[Piece]) -> Option<HtmlElement> {
    let el = make("p", "")?;
    fill_inline(&el, c);
    or_break(&el);
    Some(el)
}

pub fn code(t: &str) -> Option<HtmlElement> {
    let el = make("pre", "rt-code t-code")?;
    let _ = el.set_attribute("dir", "ltr");
    let _ = el.set_attribute("spellcheck", "false");
    if !t.is_empty() {
        el.set_text_content(Some(t));
    }
    end_code(&el);
    Some(el)
}

/// Code always ends with a break: without one its last empty line isn't drawn.
pub fn end_code(pre: &HtmlElement) {
    if pre.last_child().is_none_or(|c| tag(&c) != "br")
        && let Some(br) = make("br", "")
    {
        let _ = pre.append_child(&br);
    }
}

pub fn cell(c: &[Piece]) -> Option<HtmlElement> {
    let el = make("td", "")?;
    fill_inline(&el, c);
    or_break(&el);
    Some(el)
}

pub fn table(rows: &[Vec<Vec<Piece>>]) -> Option<HtmlElement> {
    let el = make("table", "rt-table t-label-regular")?;
    let body = make("tbody", "")?;
    for r in rows {
        let tr = make("tr", "")?;
        for c in r {
            let _ = tr.append_child(cell(c)?.as_ref());
        }
        let _ = body.append_child(&tr);
    }
    let _ = el.append_child(&body);
    Some(el)
}

/// A picture or a video as one piece the caret goes round. Without `file` it is on its way.
pub fn figure(video: bool, file: Option<&str>, name: &str, gif: bool) -> Option<HtmlElement> {
    let el = make("figure", "rt-figure")?;
    el.set_content_editable("false");
    el.set_tab_index(0);
    let _ = el.set_attribute("data-k", if video { "video" } else { "picture" });
    if let Some(f) = file {
        let _ = el.set_attribute("data-file", f);
    }
    if gif {
        let _ = el.set_attribute("data-gif", "");
    }
    if video {
        let film = make("span", "rt-film")?;
        leptos::mount::mount_to(film.clone(), || {
            view! { <crate::icons::IconView icon=crate::icons::Icon::Video size=20 /> }
        })
        .forget();
        let _ = el.append_child(&film);
    } else {
        let _ = el.append_child(make("img", "")?.as_ref());
    }
    if gif {
        let g = make("span", "rt-gif")?;
        g.set_text_content(Some("GIF"));
        let _ = el.append_child(&g);
    }
    let _ = el.append_child(make("figcaption", "t-caption")?.as_ref());
    set_name(&el, name);
    Some(el)
}

/// A video on YouTube or Drive: its picture, with the mark of a video on it.
pub fn clip(at: Site, id: &str, name: &str) -> Option<HtmlElement> {
    let el = make("figure", "rt-figure rt-clip")?;
    el.set_content_editable("false");
    el.set_tab_index(0);
    let _ = el.set_attribute("data-k", "clip");
    let _ = el.set_attribute("data-at", at.key());
    let _ = el.set_attribute("data-id", id);
    let shown = make("span", "rt-clip-shown")?;
    let img = make("img", "")?;
    let _ = img.set_attribute("src", &at.poster(id));
    let _ = img.set_attribute("referrerpolicy", "no-referrer");
    let _ = shown.append_child(&img);
    let mark = make("span", "rt-clip-mark")?;
    leptos::mount::mount_to(mark.clone(), || {
        view! { <crate::icons::IconView icon=crate::icons::Icon::Video size=24 /> }
    })
    .forget();
    let _ = shown.append_child(&mark);
    let _ = el.append_child(&shown);
    let _ = el.append_child(make("figcaption", "t-caption")?.as_ref());
    set_name(&el, name);
    Some(el)
}

/// Its caption, or a video's name.
pub fn set_name(figure: &Element, name: &str) {
    let _ = figure.set_attribute("data-name", name);
    if let Ok(Some(c)) = figure.query_selector("figcaption") {
        c.set_text_content(Some(name));
    }
    if let Ok(Some(i)) = figure.query_selector("img") {
        let _ = i.set_attribute("alt", name);
    }
}

fn element(b: &Block) -> Option<HtmlElement> {
    let list = |name: &str, items: &[Vec<Piece>]| {
        let el = make(name, "")?;
        for i in items {
            let li = make("li", "")?;
            fill_inline(&li, i);
            or_break(&li);
            let _ = el.append_child(&li);
        }
        Some(el)
    };
    match b {
        Block::P { c } => paragraph(c),
        Block::Ul { items } => list("ul", items),
        Block::Ol { items } => list("ol", items),
        Block::Code { t } => code(t),
        Block::Table { rows } => table(rows),
        Block::Picture { file, name, gif } => {
            figure(false, Some(file), name.as_deref().unwrap_or(""), *gif)
        }
        Block::Video { file, name } => {
            figure(true, Some(file), name.as_deref().unwrap_or(""), false)
        }
        Block::Clip { at, id, name } => clip(*at, id, name.as_deref().unwrap_or("")),
        Block::Unknown => None,
    }
}

pub fn fill(root: &HtmlElement, blocks: &[Block]) {
    root.set_text_content(None);
    for b in blocks {
        if let Some(el) = element(b) {
            let _ = root.append_child(&el);
        }
    }
    end_with_a_line(root);
}

/// After a table, code or a picture there is a line to go on writing on. It is marked, so it
/// isn't drawn while a table above it is being filled, until something is written on it.
pub fn end_with_a_line(root: &HtmlElement) {
    let last = root.last_element_child().map(|e| tag(&e));
    if matches!(last.as_deref(), Some("p" | "ul" | "ol" | "div")) {
        return;
    }
    if let Some(p) = paragraph(&[]) {
        if last.is_some() {
            let _ = p.set_attribute("data-end", "");
        }
        let _ = root.append_child(&p);
    }
}

#[cfg(test)]
mod tests {
    use super::link_for;

    #[test]
    fn what_is_typed_becomes_an_address() {
        assert_eq!(
            link_for("wameedh.tech/a").as_deref(),
            Some("https://wameedh.tech/a")
        );
        assert_eq!(link_for("a@b.dz").as_deref(), Some("mailto:a@b.dz"));
        assert_eq!(link_for(" https://a.dz ").as_deref(), Some("https://a.dz"));
        assert_eq!(link_for("read this"), None);
        assert_eq!(link_for("javascript:alert(1).x"), None);
        assert_eq!(link_for("printer"), None);
    }
}
