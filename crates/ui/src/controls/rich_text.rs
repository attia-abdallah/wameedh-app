//! Formatted text (Figma Patterns 406:34859, R69, R136, R34): the one editor of every long
//! text. A box with its tools (bold, italic, underline, bulleted and numbered lists, link,
//! picture, video, table, code) over the text; what belongs to where the caret is comes
//! under it: a table's Add a row, Add a column and Remove the table, a link's address, a
//! picture's caption. `rich_read` shows the same text to its readers.
//!
//! The text is a list of blocks (`wameedh_supa::text`), read back from the page's nodes
//! (`rich_dom`), never HTML. Pasting keeps the words only. Ctrl+B, Ctrl+I, Ctrl+U and
//! Ctrl+K work; Ctrl+Z goes back over everything, tables and pictures too, which is why the
//! editor keeps its own steps. Code reads left to right in every language.

use fluent_bundle::FluentArgs;
use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::session_content::Limits;
use wameedh_supa::text::{Block, COLUMNS, ROWS, clip_of, is_safe_link, ready};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, Node, Range};

use super::rich_dom::{self as dom, link_for, tag};
use super::{
    Button, ButtonKind, ListCard, ListRow, RowEnd, Select, SelectOption, Sheet, TextArea, TextField,
};
use crate::app::Ui;
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::from_media::{FromMedia, MediaPicker};
use crate::screens::media::Thumbs;
use crate::screens::shell::use_pc;
use crate::screens::video::Originals;

/// The pictures a text shows.
pub const PICTURES: [&str; 4] = ["image/jpeg", "image/png", "image/webp", "image/gif"];

/// A file sent: its id and whether it is a GIF, or why it wasn't.
pub type Got = Callback<Result<(String, bool), String>>;

/// A picture or a video on its way to the club's Drive.
pub struct Sent {
    pub file: web_sys::File,
    /// How much of it is there, 0 to 100.
    pub progress: Callback<u8>,
    pub done: Got,
}

/// What the page does for the pictures and videos in its texts.
#[derive(Clone, Copy)]
pub struct TextFiles {
    pub shown: Thumbs,
    pub originals: Originals,
    pub send: Callback<Sent>,
    /// A picture at a web address.
    pub from_link: Callback<(String, Got)>,
    pub limits: Signal<Limits>,
    /// How many are on their way: the page waits for them before it saves.
    pub going: RwSignal<u32>,
    /// Why the last one isn't in the text.
    pub failed: RwSignal<Option<String>>,
}

/// "recording.mov is 640 MB. The limit is 100 MB. Share a Drive link instead. Error F-413".
pub fn too_big(lang: Lang, name: &str, size: u64, limit: u64) -> String {
    let mb = |n: u64| crate::screens::upload_media::size_text(lang, n, n >= 10_000_000);
    let mut a = FluentArgs::new();
    a.set("name", name.to_string());
    a.set("size", mb(size));
    a.set("limit", mb(limit));
    t(lang, "rt-too-big", Some(&a))
}

/// Why a picture or a video isn't in the text.
fn refused(lang: Lang, name: &str, code: &str) -> String {
    let mut a = FluentArgs::new();
    a.set("name", name.to_string());
    a.set("code", code.to_string());
    let key = match code {
        "F-415" => "rt-not-read",
        "F-404" => "rt-no-picture",
        "F-413" => "rt-picture-big",
        _ => "rt-not-sent",
    };
    t(lang, key, Some(&a))
}

/// Where the caret is, which is what the tools show as pressed.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Place {
    b: bool,
    i: bool,
    u: bool,
    ul: bool,
    ol: bool,
    link: bool,
    table: bool,
    code: bool,
    /// A picture or a video is chosen.
    figure: bool,
    video: bool,
    /// It has a caption to write: everything but a video's file, which has its name.
    named: bool,
}

/// The steps Ctrl+Z goes back over: the text, and how far into it the caret was.
#[derive(Default)]
struct Steps {
    all: Vec<(Vec<Block>, usize)>,
    at: usize,
    when: f64,
}

type Local<T> = StoredValue<T, LocalStorage>;

#[derive(Clone, Copy)]
struct Pad {
    root: NodeRef<html::Div>,
    value: RwSignal<Vec<Block>>,
    /// What the editor last wrote in `value`: anything else there is another text.
    wrote: StoredValue<Option<Vec<Block>>>,
    place: RwSignal<Place>,
    /// Kept while the caret is elsewhere (a sheet, the link's box).
    range: Local<Option<Range>>,
    links: Local<Vec<Element>>,
    figure: Local<Option<Element>>,
    address: RwSignal<String>,
    address_wrong: RwSignal<bool>,
    caption: RwSignal<String>,
    steps: StoredValue<Steps>,
    failed: RwSignal<Option<String>>,
    /// How many of `files.going` are this text's: gone with it, nobody waits for them.
    going: StoredValue<i32>,
    files: Option<TextFiles>,
    lang: RwSignal<Lang>,
}

/// How much a node counts for in the caret's place: letters, breaks, and one for each box.
fn weight(n: &Node) -> usize {
    match n.node_type() {
        Node::TEXT_NODE => n.text_content().map_or(0, |t| t.encode_utf16().count()),
        _ if matches!(
            tag(n).as_str(),
            "p" | "div" | "li" | "td" | "pre" | "figure" | "br"
        ) =>
        {
            1
        }
        _ => 0,
    }
}

fn walk(n: &Node, visit: &mut impl FnMut(&Node) -> bool) -> bool {
    let mut at = n.first_child();
    while let Some(c) = at {
        if !visit(&c) || (tag(&c) != "figure" && !walk(&c, visit)) {
            return false;
        }
        at = c.next_sibling();
    }
    true
}

/// How far into the text a place is.
fn far(root: &Node, node: &Node, offset: u32) -> usize {
    let inside = node.node_type() != Node::TEXT_NODE;
    let stop = if inside {
        node.child_nodes().item(offset)
    } else {
        Some(node.clone())
    };
    let mut n = 0;
    let mut entered = !inside;
    walk(root, &mut |c| {
        if stop.as_ref().is_some_and(|s| s.is_same_node(Some(c))) {
            return false;
        }
        // Past the end of the node: everything in it is counted.
        if entered && inside && stop.is_none() && !node.contains(Some(c)) {
            return false;
        }
        entered |= node.is_same_node(Some(c));
        n += weight(c);
        true
    });
    if inside { n } else { n + offset as usize }
}

/// The place that far into the text.
fn spot(root: &Node, far: usize) -> Option<(Node, u32)> {
    let mut n = 0;
    let mut found = None;
    walk(root, &mut |c| {
        let w = weight(c);
        if c.node_type() == Node::TEXT_NODE && n + w >= far {
            found = Some((c.clone(), far.saturating_sub(n) as u32));
            return false;
        }
        n += w;
        if n == far && w == 1 && !matches!(tag(c).as_str(), "br" | "figure") {
            // Its words come next, if it has some.
            found = Some((c.clone(), 0));
        }
        n < far || c.first_child().is_some()
    });
    found
}

impl Pad {
    fn el(&self) -> Option<HtmlElement> {
        self.root
            .try_get_untracked()
            .flatten()
            .map(|d| (*d).clone())
    }

    /// The nearest of these around a node, inside the text.
    fn around(&self, node: &Node, tags: &[&str]) -> Option<Element> {
        let root = self.el()?;
        let mut at = Some(node.clone());
        while let Some(n) = at {
            if n.is_same_node(Some(&root)) {
                return None;
            }
            if tags.contains(&tag(&n).as_str()) {
                return n.dyn_into().ok();
            }
            at = n.parent_node();
        }
        None
    }

    /// The block of the text a node is in.
    fn block(&self, node: &Node) -> Option<Node> {
        let root = self.el()?;
        let mut at = node.clone();
        loop {
            let up = at.parent_node()?;
            if up.is_same_node(Some(&root)) {
                return Some(at);
            }
            at = up;
        }
    }

    /// The caret now, when it is in the text.
    fn here(&self) -> Option<Range> {
        let root = self.el()?;
        let s = window().get_selection().ok().flatten()?;
        let r = (s.range_count() > 0)
            .then(|| s.get_range_at(0).ok())
            .flatten()?;
        let node = r.common_ancestor_container().ok()?;
        root.contains(Some(&node)).then_some(r)
    }

    fn select(&self, r: &Range) {
        if let Ok(Some(s)) = window().get_selection() {
            let _ = s.remove_all_ranges();
            let _ = s.add_range(r);
        }
        self.range.set_value(Some(r.clone_range()));
    }

    fn put(&self, node: &Node, offset: u32) {
        if let Ok(r) = document().create_range() {
            let _ = r.set_start(node, offset);
            r.collapse_with_to_start(true);
            self.select(&r);
        }
    }

    /// Back in the text, where the caret was; at its end when it was nowhere.
    fn back(&self) -> Option<Range> {
        let root = self.el()?;
        let r = self.here().or_else(|| {
            self.range
                .get_value()
                .filter(|r| r.start_container().is_ok_and(|n| root.contains(Some(&n))))
        });
        let _ = root.focus();
        if let Some(r) = r {
            self.select(&r);
            return Some(r);
        }
        dom::end_with_a_line(&root);
        let last: Node = root.last_element_child()?.into();
        self.put(&last, last.child_nodes().length());
        self.range.get_value()
    }

    fn ask(&self, command: &str, value: Option<&str>) {
        if let Ok(d) = document().dyn_into::<web_sys::HtmlDocument>() {
            let _ = match value {
                Some(v) => d.exec_command_with_show_ui_and_value(command, false, v),
                None => d.exec_command(command),
            };
        }
    }

    /// Bold, italic, underline.
    fn mark(&self, command: &str) {
        self.back();
        self.ask(command, None);
        self.look();
    }

    fn list(&self, name: &'static str) {
        let Some(r) = self.back() else { return };
        let Ok(node) = r.start_container() else {
            return;
        };
        // A cell holds words: the list comes after its table.
        if self.around(&node, &["table"]).is_some() {
            if let (Some(l), Some(li)) = (dom::make(name, ""), dom::paragraph(&[])) {
                let item = dom::make("li", "");
                if let Some(item) = item {
                    if let Some(br) = li.first_child() {
                        let _ = item.append_child(&br);
                    }
                    let _ = l.append_child(&item);
                    self.add(&l, Some(&item));
                }
            }
            return;
        }
        self.ask(
            if name == "ul" {
                "insertUnorderedList"
            } else {
                "insertOrderedList"
            },
            None,
        );
        self.changed(true);
    }

    /// Puts a block after the one the caret is in, or in place of an empty line; the caret
    /// goes to `inside`, or on the line after.
    fn add(&self, block: &HtmlElement, inside: Option<&Node>) {
        let Some(root) = self.el() else { return };
        let at = self
            .back()
            .and_then(|r| r.start_container().ok())
            .and_then(|n| self.block(&n));
        match at {
            Some(b) if tag(&b) == "p" && b.text_content().unwrap_or_default().is_empty() => {
                let _ = root.replace_child(block, &b);
            }
            Some(b) => {
                let _ = root.insert_before(block, b.next_sibling().as_ref());
            }
            None => {
                let _ = root.append_child(block);
            }
        }
        dom::end_with_a_line(&root);
        match inside {
            Some(n) => self.put(n, 0),
            None => {
                let next = match block.next_element_sibling() {
                    Some(n) if matches!(tag(&n).as_str(), "p" | "ul" | "ol") => Some(n),
                    _ => dom::paragraph(&[]).map(|p| {
                        let _ = root.insert_before(&p, block.next_sibling().as_ref());
                        p.into()
                    }),
                };
                if let Some(n) = next {
                    self.put(&n, 0);
                }
            }
        }
        self.changed(true);
    }

    /// The lines the caret or the selection is in become code; code becomes lines again.
    fn code(&self) {
        let (Some(root), Some(r)) = (self.el(), self.back()) else {
            return;
        };
        let (Ok(from), Ok(to)) = (r.start_container(), r.end_container()) else {
            return;
        };
        if let Some(pre) = self.around(&from, &["pre"]) {
            let mut first = None;
            for l in dom::read_code(&pre).split('\n') {
                let piece = wameedh_supa::text::Piece {
                    t: l.into(),
                    ..Default::default()
                };
                if let Some(p) = dom::paragraph(&[piece]) {
                    let _ = root.insert_before(&p, Some(&pre));
                    first.get_or_insert(p);
                }
            }
            pre.remove();
            if let Some(p) = first {
                self.put(&p, 0);
            }
            return self.changed(true);
        }
        let (Some(a), Some(b)) = (self.block(&from), self.block(&to)) else {
            return;
        };
        let plain = |n: &Node| matches!(tag(n).as_str(), "p" | "div" | "ul" | "ol");
        if !plain(&a) {
            if let Some(pre) = dom::code("") {
                self.add(&pre, Some(&pre));
            }
            return;
        }
        let mut taken = vec![a.clone()];
        while let Some(last) = taken.last().cloned() {
            if last.is_same_node(Some(&b)) {
                break;
            }
            match last.next_sibling() {
                Some(n) if plain(&n) => taken.push(n),
                _ => break,
            }
        }
        let holder = document().create_element("div");
        let Ok(holder) = holder else { return };
        let _ = root.insert_before(&holder, Some(&a));
        for n in &taken {
            let _ = holder.append_child(n);
        }
        let mut lines = Vec::new();
        for b in dom::read(&holder) {
            let words = |c: &[wameedh_supa::text::Piece]| -> String {
                let s: String = c.iter().map(|p| p.t.as_str()).collect();
                s.strip_suffix('\n').map(str::to_string).unwrap_or(s)
            };
            match b {
                Block::P { c } => lines.push(words(&c)),
                Block::Ul { items } | Block::Ol { items } => {
                    lines.extend(items.iter().map(|i| words(i)))
                }
                _ => {}
            }
        }
        if let Some(pre) = dom::code(&lines.join("\n")) {
            let _ = root.replace_child(&pre, &holder);
            let end = pre.child_nodes().length().saturating_sub(1);
            dom::end_with_a_line(&root);
            self.put(&pre, end);
        }
        self.changed(true);
    }

    /// Words put in code as they are, their lines too.
    fn type_in_code(&self, words: &str) {
        let Some(r) = self.here() else { return };
        let _ = r.delete_contents();
        let node = document().create_text_node(&words.replace("\r\n", "\n"));
        let _ = r.insert_node(&node);
        r.collapse_with_to_start(false);
        self.select(&r);
        if let Some(pre) = self.around(&node, &["pre"]) {
            pre.normalize();
        }
        self.changed(false);
    }

    /// Enter in code: another line; on an empty last line, out of the code.
    fn code_line(&self, pre: &Element) {
        let Some(root) = self.el() else { return };
        let t = dom::read_code(pre);
        let end = self.here().is_some_and(|r| {
            let (Ok(n), Ok(o)) = (r.start_container(), r.start_offset()) else {
                return false;
            };
            far(pre, &n, o) >= t.encode_utf16().count()
        });
        if !(end && (t.ends_with('\n') || t.is_empty())) {
            return self.type_in_code("\n");
        }
        let kept = t.strip_suffix('\n').unwrap_or(&t).to_string();
        if let Some(line) = dom::paragraph(&[]) {
            let _ = root.insert_before(&line, pre.next_sibling().as_ref());
            if kept.is_empty() {
                pre.remove();
            } else if let Some(shorter) = dom::code(&kept) {
                let _ = root.replace_child(&shorter, pre);
            }
            self.put(&line, 0);
        }
        self.changed(true);
    }

    fn cell(&self) -> Option<Element> {
        let r = self.here().or_else(|| self.range.get_value())?;
        self.around(&r.start_container().ok()?, &["td", "th"])
    }

    /// The next cell, or the one before. Whether there was one.
    fn go(&self, on: bool) -> bool {
        let Some(cell) = self.cell() else {
            return false;
        };
        let Some(table) = self.around(&cell, &["table"]) else {
            return false;
        };
        let Ok(all) = table.query_selector_all("td") else {
            return false;
        };
        let at =
            (0..all.length()).find(|k| all.item(*k).is_some_and(|c| c.is_same_node(Some(&cell))));
        let next = at.and_then(|k| {
            if on {
                all.item(k + 1)
            } else {
                k.checked_sub(1).and_then(|k| all.item(k))
            }
        });
        let Some(next) = next else { return false };
        if let Ok(r) = document().create_range() {
            let _ = r.select_node_contents(&next);
            r.collapse_with_to_start(false);
            self.select(&r);
        }
        self.look();
        true
    }

    fn add_row(&self) {
        let Some(cell) = self.cell() else { return };
        let Some(row) = self.around(&cell, &["tr"]) else {
            return;
        };
        let Some(tr) = dom::make("tr", "") else {
            return;
        };
        for _ in 0..row.child_nodes().length() {
            if let Some(c) = dom::cell(&[]) {
                let _ = tr.append_child(&c);
            }
        }
        if let Some(up) = row.parent_node() {
            let _ = up.insert_before(&tr, row.next_sibling().as_ref());
        }
        if let Some(c) = tr.first_child() {
            let _ = self.back();
            self.put(&c, 0);
        }
        self.changed(true);
    }

    fn add_column(&self) {
        let Some(cell) = self.cell() else { return };
        let (Some(row), Some(table)) =
            (self.around(&cell, &["tr"]), self.around(&cell, &["table"]))
        else {
            return;
        };
        let cells = row.child_nodes();
        let at = (0..cells.length())
            .find(|k| cells.item(*k).is_some_and(|c| c.is_same_node(Some(&cell))))
            .unwrap_or(0);
        let mut mine = None;
        if let Ok(rows) = table.query_selector_all("tr") {
            for k in 0..rows.length() {
                let (Some(r), Some(c)) = (rows.item(k), dom::cell(&[])) else {
                    continue;
                };
                let after = r.child_nodes().item(at).and_then(|c| c.next_sibling());
                let _ = r.insert_before(&c, after.as_ref());
                if r.is_same_node(Some(&row)) {
                    mine = Some(c);
                }
            }
        }
        if let Some(c) = mine {
            let _ = self.back();
            self.put(&c, 0);
        }
        self.changed(true);
    }

    /// Takes a table, a picture or a video out, the caret on the line after it.
    fn remove(&self, el: &Element) {
        let Some(root) = self.el() else { return };
        let after = el.next_element_sibling();
        el.remove();
        dom::end_with_a_line(&root);
        let _ = root.focus();
        if let Some(n) = after.or_else(|| root.last_element_child()) {
            let _ = n.remove_attribute("data-end");
            self.put(&n, 0);
        }
        self.changed(true);
    }

    fn start_link(&self) {
        let Some(r) = self.back() else { return };
        let inside = r.start_container().ok();
        if inside.is_some_and(|n| self.around(&n, &["a"]).is_some()) {
            return self.look();
        }
        self.address_wrong.set(false);
        if r.collapsed() {
            self.links.set_value(Vec::new());
            self.address.set(String::new());
        } else {
            let words: String = r.to_string().into();
            let known = link_for(&words);
            self.ask("createLink", Some("#"));
            let new = self.unfinished();
            for a in &new {
                let _ = a.set_attribute("href", known.as_deref().unwrap_or("#"));
            }
            self.links.set_value(new);
            self.address.set(known.unwrap_or_default());
            self.changed(true);
        }
        self.place.update(|p| p.link = true);
    }

    /// Links that don't go anywhere yet.
    fn unfinished(&self) -> Vec<Element> {
        let all = self
            .el()
            .and_then(|r| r.query_selector_all("a[href=\"#\"]").ok());
        all.map(|l| {
            (0..l.length())
                .filter_map(|k| l.item(k)?.dyn_into().ok())
                .collect()
        })
        .unwrap_or_default()
    }

    fn typed_address(&self, typed: &str) {
        self.address_wrong.set(false);
        let to = link_for(typed).filter(|l| is_safe_link(l));
        let links = self.links.get_value();
        for a in &links {
            let _ = a.set_attribute("href", to.as_deref().unwrap_or("#"));
        }
        if !links.is_empty() {
            self.changed(false);
        }
    }

    /// The address is written: the link is made, or taken off when there is none. Whether it
    /// can be left.
    fn end_link(&self, go_back: bool) -> bool {
        // Its box losing the focus as it closes isn't a second end.
        if !self.place.get_untracked().link {
            return true;
        }
        let typed = self.address.get_untracked();
        let to = link_for(&typed).filter(|l| is_safe_link(l));
        if to.is_none() && !typed.trim().is_empty() {
            self.address_wrong.set(true);
            return false;
        }
        let links = self.links.get_value();
        match (&to, links.is_empty()) {
            // Nothing was chosen in the text: the address itself is the words.
            (Some(to), true) => {
                if let (Some(r), Ok(a)) = (self.range.get_value(), document().create_element("a")) {
                    let _ = a.set_attribute("href", to);
                    a.set_text_content(Some(typed.trim()));
                    let _ = r.insert_node(&a);
                    r.collapse_with_to_start(false);
                    self.range.set_value(Some(r));
                    self.changed(true);
                }
            }
            (None, false) => self.unlink(&links),
            _ => {}
        }
        self.links.set_value(Vec::new());
        self.place.update(|p| p.link = false);
        if go_back && let Some(r) = self.back() {
            r.collapse_with_to_start(false);
            self.select(&r);
        }
        true
    }

    fn unlink(&self, links: &[Element]) {
        for a in links {
            if let Some(up) = a.parent_node() {
                while let Some(c) = a.first_child() {
                    let _ = up.insert_before(&c, Some(a));
                }
                a.remove();
            }
        }
        if !links.is_empty() {
            self.changed(true);
        }
    }

    /// The caret moved: what the tools say, and what comes under the text.
    fn look(&self) {
        let Some(r) = self.here() else { return };
        let Ok(node) = r.start_container() else {
            return;
        };
        let old = self.range.get_value();
        self.range.set_value(Some(r.clone_range()));
        let doc = document().dyn_into::<web_sys::HtmlDocument>().ok();
        let on = |c: &str| {
            doc.as_ref()
                .is_some_and(|d| d.query_command_state(c).unwrap_or(false))
        };
        let code = self.around(&node, &["pre"]).is_some();
        let list = self.around(&node, &["ul", "ol"]).map(|l| tag(&l));
        let link = self.around(&node, &["a"]);
        let was = self.place.get_untracked();
        // An address half written stays under the text until the caret moves.
        let stays = was.link
            && link.is_none()
            && old.is_some_and(|o| {
                o.start_container().ok() == r.start_container().ok()
                    && o.start_offset().ok() == r.start_offset().ok()
            });
        if let Some(a) = &link {
            let known = self
                .links
                .with_value(|l| l.iter().any(|x| x.is_same_node(Some(a))));
            if !known {
                let to = a.get_attribute("href").unwrap_or_default();
                self.address.set(if to == "#" { String::new() } else { to });
                self.address_wrong.set(false);
                self.links.set_value(vec![a.clone()]);
            }
        } else if !stays {
            self.links.set_value(Vec::new());
            let left = self.unfinished();
            self.unlink(&left);
        }
        self.figure.set_value(None);
        self.show_figure(None);
        let now = Place {
            b: !code && on("bold"),
            i: !code && on("italic"),
            u: !code && link.is_none() && on("underline"),
            ul: list.as_deref() == Some("ul"),
            ol: list.as_deref() == Some("ol"),
            link: link.is_some() || stays,
            table: self.around(&node, &["table"]).is_some(),
            code,
            figure: false,
            video: false,
            named: false,
        };
        if now != was {
            self.place.set(now);
        }
        self.show_cell(self.around(&node, &["td"]).as_ref());
    }

    /// One cell is framed: the one written in.
    fn show_cell(&self, cell: Option<&Element>) {
        let Some(root) = self.el() else { return };
        if let Ok(Some(old)) = root.query_selector("td[data-here]")
            && !cell.is_some_and(|c| c.is_same_node(Some(&old)))
        {
            let _ = old.remove_attribute("data-here");
        }
        if let Some(c) = cell {
            let _ = c.set_attribute("data-here", "");
        }
    }

    fn show_figure(&self, figure: Option<&Element>) {
        let Some(root) = self.el() else { return };
        if let Ok(Some(old)) = root.query_selector("figure[data-here]") {
            let _ = old.remove_attribute("data-here");
        }
        if let Some(f) = figure {
            let _ = f.set_attribute("data-here", "");
        }
    }

    fn choose(&self, figure: &Element) {
        self.figure.set_value(Some(figure.clone()));
        self.show_figure(Some(figure));
        self.show_cell(None);
        self.links.set_value(Vec::new());
        self.caption
            .set(figure.get_attribute("data-name").unwrap_or_default());
        self.place.set(Place {
            figure: true,
            video: figure.get_attribute("data-k").as_deref() != Some("picture"),
            named: figure.get_attribute("data-k").as_deref() != Some("video"),
            ..Place::default()
        });
    }

    fn typed_caption(&self, typed: &str) {
        if let Some(f) = self.figure.get_value() {
            dom::set_name(&f, typed);
            self.changed(false);
        }
    }

    /// What the browser left loose or unmarked is put right, without moving the caret.
    fn settle(&self) {
        let Some(root) = self.el() else { return };
        let mut loose: Vec<Node> = Vec::new();
        let mut at = root.first_child();
        let caret = self
            .here()
            .and_then(|r| Some((r.start_container().ok()?, r.start_offset().ok()?)));
        let mut moved = false;
        let mut wrap = |loose: &mut Vec<Node>, before: Option<&Node>| {
            if loose.is_empty() {
                return;
            }
            if let Some(p) = dom::make("p", "") {
                let _ = root.insert_before(&p, before);
                for n in loose.drain(..) {
                    let _ = p.append_child(&n);
                }
                moved = true;
            }
        };
        while let Some(n) = at {
            at = n.next_sibling();
            let name = tag(&n);
            if matches!(
                name.as_str(),
                "p" | "div" | "ul" | "ol" | "pre" | "table" | "figure" | "blockquote"
            ) || name.starts_with('h')
            {
                wrap(&mut loose, Some(&n));
            } else {
                loose.push(n);
            }
        }
        wrap(&mut loose, None);
        if let Ok(all) = root.query_selector_all("pre") {
            for k in 0..all.length() {
                if let Some(p) = all.item(k).and_then(|p| p.dyn_into::<HtmlElement>().ok()) {
                    dom::end_code(&p);
                }
            }
        }
        if let Ok(Some(end)) = root.query_selector("p[data-end]")
            && (end.next_element_sibling().is_some()
                || !end.text_content().unwrap_or_default().is_empty())
        {
            let _ = end.remove_attribute("data-end");
        }
        dom::end_with_a_line(&root);
        if moved && let Some((n, o)) = caret {
            if n.is_same_node(Some(&root)) {
                if let Some(p) = root.first_element_child() {
                    self.put(&p, 0);
                }
            } else {
                self.put(&n, o);
            }
        }
    }

    /// The text changed: it is read back. `step`: a change Ctrl+Z takes back on its own,
    /// where letters typed in a row go together.
    fn changed(&self, step: bool) {
        self.settle();
        let Some(root) = self.el() else { return };
        let blocks = dom::read(&root);
        let caret = self
            .here()
            .and_then(|r| {
                Some(far(
                    &root,
                    &r.start_container().ok()?,
                    r.start_offset().ok()?,
                ))
            })
            .unwrap_or(0);
        self.steps.update_value(|s| {
            let now = js_sys::Date::now();
            match s.all.get_mut(s.at) {
                Some(here) if here.0 == blocks => here.1 = caret,
                Some(here) if !step && s.at > 0 && now - s.when < 700.0 => {
                    *here = (blocks.clone(), caret);
                    s.all.truncate(s.at + 1);
                    s.when = now;
                }
                _ => {
                    s.all.truncate(s.at + 1);
                    s.all.push((blocks.clone(), caret));
                    if s.all.len() > 100 {
                        s.all.remove(0);
                    }
                    s.at = s.all.len() - 1;
                    s.when = if step { 0.0 } else { now };
                }
            }
        });
        self.say(blocks);
        self.look();
    }

    fn say(&self, blocks: Vec<Block>) {
        let blocks = ready(blocks);
        if self.value.with_untracked(|v| *v != blocks) {
            self.wrote.set_value(Some(blocks.clone()));
            self.value.set(blocks);
        }
    }

    /// Ctrl+Z, or forward again.
    fn step(&self, back: bool) {
        let to = self.steps.try_update_value(|s| {
            let at = if back {
                s.at.checked_sub(1)?
            } else {
                Some(s.at + 1).filter(|n| *n < s.all.len())?
            };
            s.at = at;
            s.when = 0.0;
            s.all.get(at).cloned()
        });
        let (Some(root), Some((blocks, caret))) = (self.el(), to.flatten()) else {
            return;
        };
        // What is still being sent isn't in the steps: it stays about where it was.
        let mut going: Vec<(u32, Node)> = Vec::new();
        let now = root.child_nodes();
        for k in 0..now.length() {
            if let Some(n) = now.item(k)
                && n.dyn_ref::<Element>()
                    .is_some_and(|e| tag(e) == "figure" && !e.has_attribute("data-file"))
            {
                going.push((k, n));
            }
        }
        dom::fill(&root, &blocks);
        for (k, n) in going {
            let _ = root.insert_before(&n, root.child_nodes().item(k).as_ref());
        }
        self.dress();
        if let Some((n, o)) = spot(&root, caret) {
            self.put(&n, o);
        }
        self.say(blocks);
        self.look();
    }

    /// Another text is in the box.
    fn open(&self, blocks: &[Block]) {
        let Some(root) = self.el() else { return };
        dom::fill(&root, blocks);
        self.steps.set_value(Steps {
            all: vec![(dom::read(&root), 0)],
            ..Steps::default()
        });
        self.range.set_value(None);
        self.place.set(Place::default());
        self.dress();
    }

    /// Pictures get their addresses as they come.
    fn dress(&self) {
        let (Some(root), Some(files)) = (self.el(), self.files) else {
            return;
        };
        let Ok(all) = root.query_selector_all("figure[data-k=\"picture\"][data-file]") else {
            return;
        };
        for k in 0..all.length() {
            let Some(f) = all.item(k).and_then(|f| f.dyn_into::<Element>().ok()) else {
                continue;
            };
            let id = f.get_attribute("data-file").unwrap_or_default();
            match files.shown.urls.with_untracked(|u| u.get(&id).cloned()) {
                Some(u) if u.is_empty() => {
                    if f.query_selector(".rt-lost").is_ok_and(|l| l.is_none())
                        && let Some(l) = dom::make("span", "rt-lost t-label-regular")
                    {
                        let words = t(self.lang.get_untracked(), "rt-picture-lost", None);
                        l.set_text_content(Some(&words));
                        let _ = f.insert_before(&l, f.first_child().as_ref());
                    }
                }
                Some(u) => {
                    if let Ok(Some(l)) = f.query_selector(".rt-lost") {
                        l.remove();
                    }
                    if let Ok(Some(i)) = f.query_selector("img")
                        && i.get_attribute("src").as_deref() != Some(&u)
                    {
                        let _ = i.set_attribute("src", &u);
                    }
                }
                None => files.shown.want.run(id),
            }
        }
    }

    fn on_the_way(&self, more: i32) {
        self.going.try_update_value(|n| *n += more);
        if let Some(f) = self.files {
            let _ = f.going.try_update(|n| *n = n.saturating_add_signed(more));
        }
    }

    /// A picture or a video goes in the text at once, and to the club's Drive meanwhile.
    fn send(&self, file: web_sys::File, lang: Lang) {
        let Some(files) = self.files else { return };
        let (name, kind, size) = (file.name(), file.type_(), file.size() as u64);
        let video = kind.starts_with("video/");
        self.failed.set(None);
        if !video && !PICTURES.contains(&kind.as_str()) {
            return self.failed.set(Some(refused(lang, &name, "F-415")));
        }
        if let Some(limit) = files.limits.get_untracked().of(&kind, true)
            && size > limit
        {
            return self.failed.set(Some(too_big(lang, &name, size, limit)));
        }
        let Some(f) = dom::figure(video, None, "", kind == "image/gif") else {
            return;
        };
        if !video
            && let (Ok(u), Ok(Some(i))) = (
                web_sys::Url::create_object_url_with_blob(&file),
                f.query_selector("img"),
            )
        {
            let _ = i.set_attribute("src", &u);
        }
        say_how_far(&f, lang, 0);
        self.add(&f, None);
        let me = *self;
        let there = StoredValue::new_local(f);
        self.on_the_way(1);
        files.send.run(Sent {
            file,
            progress: Callback::new(move |p| {
                let _ = there.try_with_value(|f| say_how_far(f, lang, p));
            }),
            done: Callback::new(move |got: Result<(String, bool), String>| {
                me.on_the_way(-1);
                if let Some(f) = there.try_get_value() {
                    me.arrived(&f, got, video.then(|| name.clone()), lang, &name);
                }
            }),
        });
    }

    fn arrived(
        &self,
        f: &HtmlElement,
        got: Result<(String, bool), String>,
        called: Option<String>,
        lang: Lang,
        name: &str,
    ) {
        // The page was left, or it was taken out meanwhile.
        if self.root.try_get_untracked().flatten().is_none() || !f.is_connected() {
            return;
        }
        match got {
            Ok((id, _)) => {
                let _ = f.set_attribute("data-file", &id);
                dom::set_name(f, called.as_deref().unwrap_or(""));
            }
            Err(code) => {
                f.remove();
                self.failed.set(Some(refused(lang, name, &code)));
            }
        }
        self.changed(true);
    }
}

fn say_how_far(figure: &Element, lang: Lang, percent: u8) {
    if let Ok(Some(c)) = figure.query_selector("figcaption") {
        c.set_text_content(Some(&sending(lang, percent)));
    }
}

/// "Sending, 40%".
pub fn sending(lang: Lang, percent: u8) -> String {
    let mut a = FluentArgs::new();
    a.set("n", percent);
    t(lang, "rt-sending", Some(&a))
}

#[component]
pub fn RichText(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<Vec<Block>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// What sends and shows pictures and videos; without it, their tools aren't there.
    #[prop(optional_no_strip)]
    files: Option<TextFiles>,
    /// A video from YouTube or Drive can go in it, by its link.
    #[prop(optional)]
    clips: bool,
    /// A drawn state, on the debug pages: "bold", "link", "table", "add-picture",
    /// "from-media", "add-table", "not-read".
    #[prop(optional_no_strip)]
    start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    // One a newer app wrote: read here, not written over.
    let newer = Memo::new(move |_| value.with(|v| v.contains(&Block::Unknown)));
    let off = Memo::new(move |_| disabled.get() || newer.get());
    let pad = Pad {
        root: NodeRef::new(),
        value,
        wrote: StoredValue::new(None),
        place: RwSignal::new(Place::default()),
        range: StoredValue::new_local(None),
        links: StoredValue::new_local(Vec::new()),
        figure: StoredValue::new_local(None),
        address: RwSignal::new(String::new()),
        address_wrong: RwSignal::new(false),
        caption: RwSignal::new(String::new()),
        steps: StoredValue::new(Steps::default()),
        going: StoredValue::new(0),
        failed: files.map_or_else(|| RwSignal::new(None), |f| f.failed),
        files,
        lang: ui.lang,
    };
    on_cleanup(move || {
        if let Some(n) = pad.going.try_get_value().filter(|n| *n > 0) {
            pad.on_the_way(-n);
        }
    });
    let place = pad.place;
    let label_id = super::text_field::next_id("rich");

    // The text put in the box: at first, and when the page gives another.
    Effect::new(move |_| {
        if pad.root.get().is_none() {
            return;
        }
        value.with(|v| {
            if pad.wrote.with_value(|w| w.as_ref() != Some(v)) {
                pad.wrote.set_value(Some(v.clone()));
                pad.open(v);
            }
        });
    });
    if let Some(f) = files {
        Effect::new(move |_| {
            f.shown.urls.track();
            pad.dress();
        });
    }
    let watch = Closure::<dyn FnMut()>::new(move || pad.look());
    let _ = document()
        .add_event_listener_with_callback("selectionchange", watch.as_ref().unchecked_ref());
    let watch = StoredValue::new_local(watch);
    on_cleanup(move || {
        let _ = watch.try_with_value(|w| {
            document()
                .remove_event_listener_with_callback("selectionchange", w.as_ref().unchecked_ref())
        });
    });

    let picture_open = RwSignal::new(false);
    let link_step = RwSignal::new(false);
    // A picture out of Media, and the one on its way from there.
    let media = files.and_then(|_| use_context::<FromMedia>());
    let media_step = RwSignal::new(false);
    let taking = RwSignal::new(None::<String>);
    let picture_address = RwSignal::new(String::new());
    let picture_wrong = RwSignal::new(None::<String>);
    let bringing = RwSignal::new(false);
    let clip_open = RwSignal::new(false);
    let clip_link = RwSignal::new(String::new());
    let clip_name = RwSignal::new(String::new());
    let clip_wrong = RwSignal::new(false);
    Effect::new(move |_| {
        clip_link.track();
        clip_wrong.set(false);
    });
    let add_clip = Callback::new(move |()| {
        let Some((at, id)) = clip_of(&clip_link.get_untracked()) else {
            return clip_wrong.set(true);
        };
        clip_open.set(false);
        if let Some(el) = dom::clip(at, &id, clip_name.get_untracked().trim()) {
            let el = StoredValue::new_local(el);
            // Once the sheet has given the page back.
            set_timeout(
                move || {
                    if pad.root.try_get_untracked().flatten().is_some() {
                        let _ = el.try_with_value(|el| pad.add(el, None));
                    }
                },
                std::time::Duration::from_millis(150),
            );
        }
    });
    let table_open = RwSignal::new(false);
    let (rows, columns) = (
        RwSignal::new("3".to_string()),
        RwSignal::new("2".to_string()),
    );
    let picture_input = NodeRef::<html::Input>::new();
    let video_input = NodeRef::<html::Input>::new();

    let on_file = move |input: NodeRef<html::Input>| {
        move |_| {
            let Some(i) = input.get_untracked() else {
                return;
            };
            let file = i.files().and_then(|f| f.get(0));
            // The same file can be chosen again.
            i.set_value("");
            if let Some(f) = file {
                picture_open.set(false);
                pad.send(f, ui.lang.get_untracked());
            }
        }
    };
    let bring = Callback::new(move |_| {
        let Some(f) = files else { return };
        let lang = ui.lang.get_untracked();
        let to = link_for(&picture_address.get_untracked()).filter(|l| l.starts_with("http"));
        let Some(to) = to else {
            return picture_wrong.set(Some(t(lang, "rt-link-wrong", None)));
        };
        if bringing.get_untracked() {
            return;
        }
        bringing.set(true);
        picture_wrong.set(None);
        pad.on_the_way(1);
        f.from_link.run((
            to,
            Callback::new(move |got: Result<(String, bool), String>| {
                pad.on_the_way(-1);
                if bringing.try_set(false).is_some() {
                    return;
                }
                match got {
                    Ok((id, gif)) => {
                        // Closed meanwhile: it isn't wanted.
                        if picture_open.get_untracked()
                            && let Some(el) = dom::figure(false, Some(&id), "", gif)
                        {
                            picture_open.set(false);
                            pad.add(&el, None);
                            pad.dress();
                        }
                    }
                    Err(code) => picture_wrong.set(Some(refused(
                        lang,
                        &t(lang, "rt-this-picture", None),
                        &code,
                    ))),
                }
            }),
        ));
    });
    let take = Callback::new(move |id: String| {
        let Some(m) = media else { return };
        let lang = ui.lang.get_untracked();
        taking.set(Some(id.clone()));
        picture_wrong.set(None);
        m.take.run((
            id.clone(),
            Callback::new(move |got: Result<web_sys::File, String>| {
                // Closed, or another one asked for, meanwhile.
                if taking.try_get_untracked().flatten().as_ref() != Some(&id) {
                    return;
                }
                taking.set(None);
                match got {
                    Ok(file) => {
                        picture_open.set(false);
                        pad.send(file, lang);
                    }
                    Err(code) => picture_wrong.set(Some(refused(
                        lang,
                        &t(lang, "rt-this-picture", None),
                        &code,
                    ))),
                }
            }),
        ));
    });
    let make_table = Callback::new(move |_| {
        let n = |s: RwSignal<String>| s.get_untracked().parse::<usize>().unwrap_or(2);
        table_open.set(false);
        let empty = vec![vec![Vec::new(); n(columns)]; n(rows)];
        if let Some(el) = dom::table(&empty) {
            let first = el.query_selector("td").ok().flatten();
            // Once the sheet has given the page back.
            set_timeout(
                move || {
                    if pad.root.try_get_untracked().flatten().is_some() {
                        pad.add(&el, first.as_ref().map(|c| c.as_ref()));
                    }
                },
                std::time::Duration::from_millis(150),
            );
        }
    });

    // What the text hears.
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        if off.get_untracked() {
            return;
        }
        let key = ev.key().to_lowercase();
        if ev.ctrl_key() || ev.meta_key() {
            match key.as_str() {
                "k" if !place.get_untracked().code => pad.start_link(),
                "z" => pad.step(!ev.shift_key()),
                "y" => pad.step(false),
                _ => return,
            }
            ev.prevent_default();
            // The page's own Ctrl+K is the search.
            ev.stop_propagation();
            return;
        }
        if place.get_untracked().figure && matches!(key.as_str(), "delete" | "backspace") {
            ev.prevent_default();
            if let Some(f) = pad.figure.get_value() {
                pad.remove(&f);
            }
            return;
        }
        if key == "tab" && place.get_untracked().table && pad.go(!ev.shift_key()) {
            ev.prevent_default();
        }
    };
    let before = move |ev: web_sys::InputEvent| {
        let kind = ev.input_type();
        let here = pad.here().and_then(|r| r.start_container().ok());
        let pre = here.as_ref().and_then(|n| pad.around(n, &["pre"]));
        match kind.as_str() {
            "historyUndo" | "historyRedo" => {
                ev.prevent_default();
                pad.step(kind == "historyUndo");
            }
            "insertFromDrop" => ev.prevent_default(),
            "insertParagraph" | "insertLineBreak" => {
                if let Some(p) = pre {
                    ev.prevent_default();
                    pad.code_line(&p);
                } else if kind == "insertParagraph" && place.get_untracked().table {
                    ev.prevent_default();
                    pad.ask("insertLineBreak", None);
                }
            }
            "deleteContentBackward" => {
                // Behind a table there is nothing to join: the caret goes in its last cell.
                let at = here.as_ref().and_then(|n| pad.block(n));
                let first = pad.here().is_some_and(|r| {
                    r.collapsed()
                        && at.as_ref().is_some_and(|b| {
                            let (Ok(n), Ok(o)) = (r.start_container(), r.start_offset()) else {
                                return false;
                            };
                            far(b, &n, o) == 0
                        })
                });
                let table = at
                    .filter(|_| first)
                    .and_then(|b| b.dyn_into::<Element>().ok()?.previous_element_sibling())
                    .filter(|t| tag(t) == "table");
                if let Some(t) = table {
                    ev.prevent_default();
                    if let Ok(all) = t.query_selector_all("td")
                        && let Some(c) = all.item(all.length().saturating_sub(1))
                    {
                        pad.put(&c, c.child_nodes().length());
                    }
                }
            }
            k if k.starts_with("format") && pre.is_some() => ev.prevent_default(),
            _ => {}
        }
    };
    let paste = move |ev: web_sys::ClipboardEvent| {
        ev.prevent_default();
        let Some(c) = ev.clipboard_data() else { return };
        let file = c.files().and_then(|f| f.get(0));
        let words = c.get_data("text/plain").unwrap_or_default();
        if words.is_empty() {
            if let (Some(f), true) = (file, files.is_some()) {
                pad.send(f, ui.lang.get_untracked());
            }
        } else if place.get_untracked().code {
            pad.type_in_code(&words);
        } else if place.get_untracked().table {
            let line = words.split_whitespace().collect::<Vec<_>>().join(" ");
            pad.ask("insertText", Some(&line));
        } else {
            pad.ask("insertText", Some(&words));
        }
    };
    let drop = move |ev: web_sys::DragEvent| {
        ev.prevent_default();
        let file = ev
            .data_transfer()
            .and_then(|d| d.files())
            .and_then(|f| f.get(0));
        if let (Some(f), true, false) = (file, files.is_some(), off.get_untracked()) {
            pad.send(f, ui.lang.get_untracked());
        }
    };
    let pressed_on = move |ev: web_sys::MouseEvent| {
        let Some(el) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        if let Ok(Some(f)) = el.closest("figure")
            && !off.get_untracked()
        {
            pad.choose(&f);
        }
    };
    let came_in = move |ev: web_sys::FocusEvent| {
        let on = ev.target().and_then(|t| t.dyn_into::<Element>().ok());
        if let Some(f) = on.filter(|e| tag(e) == "figure") {
            pad.choose(&f);
        }
    };

    // The tools.
    let tools = NodeRef::<html::Div>::new();
    let code_now = Memo::new(move |_| place.get().code);
    // The pointer doesn't take the caret out of the text; a key or a tap acts on click.
    let keep = move |ev: web_sys::MouseEvent| ev.prevent_default();
    let tool = move |key: &'static str,
                     class: &'static str,
                     on: Signal<bool>,
                     words: bool,
                     act: Callback<()>,
                     shows: AnyView| {
        view! {
            <button type="button" class=format!("rt-tool {class}") class:rt-on=on
                aria-label=tr(key) title=tr(key)
                aria-pressed=move || if on.get() { "true" } else { "false" }
                disabled=move || off.get() || (words && code_now.get())
                on:mousedown=keep on:click=move |_| act.run(())>
                {shows}
            </button>
        }
    };
    let at = move |f: fn(Place) -> bool| Signal::derive(move || f(place.get()));
    let act = move |f: fn(&Pad)| Callback::new(move |_| f(&pad));
    let icon = |i: Icon| view! { <IconView icon=i size=18 /> }.into_any();
    let along = move |ev: leptos::ev::KeyboardEvent| {
        let step = match ev.key().as_str() {
            "ArrowRight" => 1,
            "ArrowLeft" => -1,
            _ => return,
        };
        let Some(bar) = tools.get_untracked() else {
            return;
        };
        let step = if document().dir() == "rtl" {
            -step
        } else {
            step
        };
        let Ok(all) = bar.query_selector_all("button:not(:disabled)") else {
            return;
        };
        let n = all.length() as i32;
        let now = document().active_element();
        let at = (0..n).find(|k| {
            all.item(*k as u32)
                .is_some_and(|b| now.as_ref().is_some_and(|x| b.is_same_node(Some(x))))
        });
        if let Some(at) = at
            && let Some(b) = all
                .item((at + step).rem_euclid(n) as u32)
                .and_then(|b| b.dyn_into::<HtmlElement>().ok())
        {
            ev.prevent_default();
            let _ = b.focus();
        }
    };
    let bar = view! {
        <div class="rt-tools" role="toolbar" aria-label=label node_ref=tools on:keydown=along>
            {tool("notify-bold", "rt-b", at(|p| p.b), true, act(|p| p.mark("bold")), "B".into_any())}
            {tool("notify-italic", "rt-i", at(|p| p.i), true, act(|p| p.mark("italic")), "I".into_any())}
            {tool("notify-underline", "rt-u", at(|p| p.u), true, act(|p| p.mark("underline")), "U".into_any())}
            {tool("rt-bullets", "rt-icon", at(|p| p.ul), true, act(|p| p.list("ul")), icon(Icon::Bullets))}
            {tool("rt-numbers", "", at(|p| p.ol), true, act(|p| p.list("ol")), "1.".into_any())}
            {tool("own-link", "rt-icon", at(|p| p.link), true, act(|p| p.start_link()), icon(Icon::Link))}
            {files.map(|_| view! {
                {tool("rt-picture", "rt-icon",
                    Signal::derive(move || picture_open.get() || (place.get().figure && !place.get().video)), false,
                    Callback::new(move |_| {
                        link_step.set(false);
                        media_step.set(false);
                        taking.set(None);
                        picture_address.set(String::new());
                        picture_wrong.set(None);
                        picture_open.set(true);
                    }), icon(Icon::Image))}
                {tool("rt-video", "rt-icon", at(|p| p.video), false,
                    Callback::new(move |_| if let Some(i) = video_input.get_untracked() { i.click() }),
                    icon(Icon::Video))}
            })}
            {clips.then(|| tool("rt-video", "rt-icon", Signal::derive(move || clip_open.get() || place.get().video), false,
                Callback::new(move |_| {
                    clip_link.set(String::new());
                    clip_name.set(String::new());
                    clip_wrong.set(false);
                    clip_open.set(true);
                }), icon(Icon::Video)))}
            {tool("rt-table", "rt-icon", Signal::derive(move || table_open.get() || place.get().table), false,
                Callback::new(move |_| table_open.set(true)), icon(Icon::Table))}
            {tool("rt-code", "rt-mono", at(|p| p.code), false, act(|p| p.code()), "<>".into_any())}
        </div>
    };

    // What comes under the text.
    let in_table = Memo::new(move |_| place.get().table && !off.get());
    let table_size = move || {
        place.track();
        value.track();
        let table = pad.cell().and_then(|c| pad.around(&c, &["table"]))?;
        let n = |q: &str| {
            table
                .query_selector_all(q)
                .map_or(0, |l| l.length() as usize)
        };
        let rows = n("tr");
        Some((rows, n("td") / rows.max(1)))
    };
    let table_actions = move || {
        in_table.get().then(|| {
            view! {
                <div class="rt-actions" on:mousedown=keep>
                    <Button label=tr("rt-add-row") kind=ButtonKind::Quiet
                        disabled=Signal::derive(move || table_size().is_some_and(|s| s.0 >= ROWS))
                        on_click=Callback::new(move |_| pad.add_row()) />
                    <Button label=tr("rt-add-column") kind=ButtonKind::Quiet
                        disabled=Signal::derive(move || table_size().is_some_and(|s| s.1 >= COLUMNS))
                        on_click=Callback::new(move |_| pad.add_column()) />
                    <Button label=tr("rt-remove-table") kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| {
                            if let Some(t) = pad.cell().and_then(|c| pad.around(&c, &["table"])) {
                                pad.remove(&t);
                            }
                        }) />
                </div>
            }
        })
    };
    let chosen = Memo::new(move |_| {
        let p = place.get();
        (p.figure && !off.get()).then_some(p.video)
    });
    let figure_actions = move || {
        chosen.get().map(|video| {
            view! {
                <div class="rt-actions">
                    <Button label=tr(if video { "rt-remove-video" } else { "rt-remove-picture" })
                        kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| if let Some(f) = pad.figure.get_value() { pad.remove(&f) }) />
                </div>
            }
        })
    };
    Effect::new(move |was: Option<String>| {
        let now = pad.address.get();
        // Typed, not shown for a link the caret came to.
        let own = pad.links.with_value(|l| {
            l.first()
                .and_then(|a| a.get_attribute("href"))
                .is_some_and(|h| h != "#" && h == now)
        });
        if was.is_some_and(|w| w != now) && !own {
            pad.typed_address(&now);
        }
        now
    });
    Effect::new(move |was: Option<String>| {
        let now = pad.caption.get();
        let own = pad.figure.with_value(|f| {
            f.as_ref()
                .and_then(|f| f.get_attribute("data-name"))
                .unwrap_or_default()
                == now
        });
        if was.is_some_and(|w| w != now) && !own {
            pad.typed_caption(&now);
        }
        now
    });
    let linking = Memo::new(move |_| place.get().link && !off.get());
    let link_box = NodeRef::<html::Div>::new();
    let ask_address = Callback::new(move |()| {
        if let Some(a) = link_box
            .get_untracked()
            .and_then(|d| d.query_selector("textarea").ok().flatten())
            .and_then(|a| a.dyn_into::<HtmlElement>().ok())
        {
            let _ = a.focus();
        }
    });
    // Asked for from the text: the address is what is written next.
    Effect::new(move |was: Option<bool>| {
        let on = linking.get();
        if on && was == Some(false) && pad.address.with_untracked(String::is_empty) {
            request_animation_frame(move || ask_address.run(()));
        }
        on
    });
    let address = move || {
        linking.get().then(|| {
            view! {
                <div class="rt-link" node_ref=link_box
                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                        if matches!(ev.key().as_str(), "Enter" | "Escape") {
                            ev.prevent_default();
                            ev.stop_propagation();
                            pad.end_link(true);
                        }
                    }
                    on:focusout=move |_| { pad.end_link(false); }>
                    <TextArea label=tr("own-link") value=pad.address
                        error=Signal::derive(move || pad.address_wrong.get()
                            .then(|| t(ui.lang.get(), "rt-link-wrong", None))) />
                </div>
            }
        })
    };
    let caption = move || {
        (chosen.get().is_some() && place.get().named).then(
            || view! { <TextField label=tr("rt-caption") value=pad.caption autocomplete="off" /> },
        )
    };
    let numbers = move |to: usize| {
        Signal::derive(move || {
            (1..=to)
                .map(|n| SelectOption {
                    value: n.to_string(),
                    label: n.to_string(),
                })
                .collect::<Vec<_>>()
        })
    };

    #[cfg(debug_assertions)]
    if let Some(s) = start {
        if s == "from-media" {
            media_step.set(true);
            picture_open.set(true);
        }
        if s == "add-video" || s == "not-a-video" {
            clip_link.set(
                if s == "add-video" {
                    "youtu.be/7Fq2wameedh"
                } else {
                    "instagram.com/p/C9x"
                }
                .into(),
            );
            clip_name.set(
                match ui.lang.get_untracked() {
                    Lang::En => "From the main gate to the club room",
                    Lang::Fr => "De l’entrée principale au local du club",
                    Lang::Ar => "من الباب الرئيسي إلى قاعة النادي",
                }
                .into(),
            );
            clip_open.set(true);
            request_animation_frame(move || clip_wrong.set(s == "not-a-video"));
        }
        start_at(pad, s, picture_open, table_open, ui.lang.get_untracked());
    }
    #[cfg(not(debug_assertions))]
    let _ = start;

    view! {
        <div class="rt field">
            <span class="field-label t-label" id=label_id.clone()>{label}</span>
            <div class="rt-box" class:rt-off=off>
                {bar}
                <div class="rt-text t-body" contenteditable=move || if off.get() { "false" } else { "true" }
                    role="textbox" aria-multiline="true" aria-labelledby=label_id
                    aria-readonly=move || off.get().then_some("true")
                    node_ref=pad.root on:keydown=on_key on:beforeinput=before
                    on:input=move |_| pad.changed(false)
                    on:paste=paste on:drop=drop on:click=pressed_on on:focusin=came_in></div>
                {table_actions}
                {figure_actions}
            </div>
            {move || pad.failed.get().map(|m| view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{m}</span>
                </p>
            })}
            {move || newer.get().then(|| view! { <p class="field-note t-caption">{tr("rt-newer")}</p> })}
            {address}
            {caption}
            {files.map(|_| view! {
                <input type="file" accept=PICTURES.join(",") hidden node_ref=picture_input
                    on:change=on_file(picture_input) />
                <input type="file" accept="video/*" hidden node_ref=video_input on:change=on_file(video_input) />
                <Sheet open=picture_open form=true
                    title=Signal::derive(move || t(ui.lang.get(), if media_step.get() { "rt-from-media" } else { "rt-add-picture" }, None))
                    body=Signal::derive(move || if media_step.get() { String::new() } else { t(ui.lang.get(), "rt-picture-kinds", None) })>
                    {move || if let Some(m) = media.filter(|_| media_step.get()) {
                        view! {
                            {move || picture_wrong.get().map(|m| view! {
                                <p class="form-message form-message-error t-label-regular" role="alert">
                                    <IconView icon=Icon::Alert size=18 />
                                    <span>{m}</span>
                                </p>
                            })}
                            <MediaPicker from=m bringing=taking on_pick=take />
                        }.into_any()
                    } else if link_step.get() {
                        view! {
                            <TextField label=tr("own-link") value=picture_address inputmode="url"
                                autocomplete="off" error=picture_wrong />
                            <Button label=tr("rt-add") busy=bringing on_click=bring />
                        }.into_any()
                    } else {
                        view! {
                            <ListCard>
                                <ListRow title=Signal::derive(move || t(ui.lang.get(), if pc.get() { "rt-from-pc" } else { "rt-from-phone" }, None))
                                    end=RowEnd::Chevron
                                    on_click=Callback::new(move |_| if let Some(i) = picture_input.get_untracked() { i.click() }) />
                                {media.map(|_| view! {
                                    <ListRow title=tr("rt-from-media") end=RowEnd::Chevron
                                        on_click=Callback::new(move |_| media_step.set(true)) />
                                })}
                                <ListRow title=tr("rt-from-link") end=RowEnd::Chevron
                                    on_click=Callback::new(move |_| link_step.set(true)) />
                            </ListCard>
                        }.into_any()
                    }}
                </Sheet>
            })}
            {clips.then(|| view! {
                <Sheet open=clip_open form=true title=tr("rt-add-video")>
                    <TextField label=tr("rt-clip-link") value=clip_link inputmode="url" autocomplete="off"
                        error=Signal::derive(move || clip_wrong.get().then(|| t(ui.lang.get(), "rt-clip-wrong", None))) />
                    <TextField label=tr("rt-caption") value=clip_name autocomplete="off" />
                    <div class="close-actions">
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| clip_open.set(false)) />
                        <Button label=tr("rt-add") on_click=add_clip />
                    </div>
                </Sheet>
            })}
            <Sheet open=table_open title=tr("rt-add-table") form=true>
                <div class="rt-size">
                    <Select label=tr("rt-rows") options=numbers(20) value=rows />
                    <Select label=tr("rt-columns") options=numbers(COLUMNS) value=columns />
                </div>
                <Button label=tr("rt-add") on_click=make_table />
            </Sheet>
        </div>
    }
}

/// The drawn states: the caret where Figma has it, a sheet open, a picture refused.
#[cfg(debug_assertions)]
fn start_at(
    pad: Pad,
    state: &'static str,
    picture: RwSignal<bool>,
    table: RwSignal<bool>,
    lang: Lang,
) {
    let caret = move |q: &'static str, last: bool| {
        set_timeout(
            move || {
                let Some(root) = pad.el() else { return };
                let Ok(all) = root.query_selector_all(q) else {
                    return;
                };
                let k = if last {
                    all.length().saturating_sub(1)
                } else {
                    0
                };
                if let Some(n) = all.item(k) {
                    let _ = root.focus();
                    let inside = n.first_child().filter(|c| c.node_type() == Node::TEXT_NODE);
                    pad.put(inside.as_ref().unwrap_or(&n), 0);
                    pad.look();
                }
            },
            std::time::Duration::from_millis(200),
        );
    };
    match state {
        "bold" => caret("b", false),
        "link" => caret("a", false),
        "table" => caret("td", true),
        "add-picture" => picture.set(true),
        "add-table" => table.set(true),
        "not-read" => pad.failed.set(Some(refused(lang, "plan.heic", "F-415"))),
        _ => {}
    }
}
