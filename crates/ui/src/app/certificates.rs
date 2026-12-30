//! Certificates: every design (P4.10), and the design of a workshop's certificates (P4.01): reading it with its page, its pictures
//! and its fonts, sending a page, a font or a picture, and saving.

use std::collections::HashMap;

use super::{Nav, Screen};
use crate::screens::certificate_design::{Acts, CertificateDesign, Desk, Problem, Sending};
use crate::screens::certificate_designs::CertificateDesigns;
use crate::screens::certificate_sheet::face_name;
use crate::screens::certificates_all::Tabs;
use crate::screens::public_profile::bytes_url;
use crate::screens::shell::Tool;
use crate::session::Account;
use crate::shared::drive;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::certificates::{Designs, Editor, Font, Layout, Sent, Zone};

const PAGE_LIMIT: f64 = 20_000_000.0;
const FACES: &str = "wameedh-certificate-fonts";

/// What the editor is open for.
#[derive(Debug, Clone, PartialEq)]
pub enum About {
    /// The certificates of a workshop.
    Workshop(String),
    /// A design by itself, from the list.
    Design(String),
    Standard,
    /// A design that isn't uploaded yet.
    New,
}

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: RwSignal<Option<About>>,
    pub open_for: Callback<Option<About>>,
    /// The editor.
    pub screen: Screen,
    /// Certificates, in Manage: the designs, and the editor over them.
    pub section: Screen,
    /// Certificates, "all" or "designs"; only the designs for whoever hasn't the other power.
    pub view: RwSignal<String>,
    pub has_all: Signal<bool>,
    pub tabs: Tabs,
}

/// The type a file is sent as, by its ending: browsers name fonts and SVGs differently.
fn mime(name: &str) -> Option<&'static str> {
    let (_, end) = name.rsplit_once('.')?;
    Some(match end.to_ascii_lowercase().as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => return None,
    })
}

/// What is wrong with a page before it is sent.
fn refused(name: &str, size: f64) -> Option<Problem> {
    if !mime(name).is_some_and(|m| !m.starts_with("font/")) {
        Some(Problem::Kind(name.to_string()))
    } else if size > PAGE_LIMIT || size <= 0.0 {
        Some(Problem::Large(size))
    } else {
        None
    }
}

fn problem_of(code: ErrorCode, name: &str, size: f64) -> Problem {
    match code {
        ErrorCode::F415 => Problem::Kind(name.to_string()),
        ErrorCode::F413 => Problem::Large(size),
        ErrorCode::F500 | ErrorCode::D503 => Problem::Stopped,
        c => Problem::Other(c.as_str().into()),
    }
}

/// `@font-face` for each uploaded font read so far.
fn write_faces(fonts: &[Font], urls: &HashMap<String, String>) {
    let css: String = fonts
        .iter()
        .filter_map(|f| {
            let url = urls.get(&f.id)?;
            let style = if f.italic { "italic" } else { "normal" };
            Some(format!(
                "@font-face {{ font-family: \"{}\"; font-weight: {}; font-style: {style}; src: url(\"{url}\"); }}\n",
                face_name(f),
                f.weight
            ))
        })
        .collect();
    let doc = document();
    let el = doc.get_element_by_id(FACES).or_else(|| {
        let el = doc.create_element("style").ok()?;
        el.set_id(FACES);
        doc.head()?.append_child(&el).ok()?;
        Some(el)
    });
    if let Some(el) = el {
        el.set_text_content(Some(&css));
    }
}

/// Whether the page is dark where the name goes, so the first zones can be read on it.
async fn is_dark(url: &str) -> Option<bool> {
    use wasm_bindgen::JsCast;
    let img = web_sys::HtmlImageElement::new().ok()?;
    img.set_src(url);
    wasm_bindgen_futures::JsFuture::from(img.decode())
        .await
        .ok()?;
    let canvas: web_sys::HtmlCanvasElement =
        document().create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(84);
    canvas.set_height(60);
    let ctx: web_sys::CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    ctx.draw_image_with_html_image_element_and_dw_and_dh(&img, 0.0, 0.0, 84.0, 60.0)
        .ok()?;
    let data = ctx.get_image_data(6.0, 19.0, 44.0, 20.0).ok()?.data();
    let sum: u64 = data
        .chunks(4)
        .map(|p| (u64::from(p[0]) * 3 + u64::from(p[1]) * 6 + u64::from(p[2])) / 10)
        .sum();
    Some(sum / (data.len() as u64 / 4).max(1) < 128)
}

/// Reads what a page is drawn with: its picture, the zones' pictures and the fonts.
#[derive(Clone, Copy)]
pub(super) struct Dresser {
    pub account: Account,
    pub desk: Desk,
    /// Counts the openings: what was asked for another one isn't shown.
    pub turn: StoredValue<u32>,
    font_urls: StoredValue<HashMap<String, String>>,
}

impl Dresser {
    pub fn new(account: Account, desk: Desk) -> Self {
        Self {
            account,
            desk,
            turn: StoredValue::new(0),
            font_urls: StoredValue::new(HashMap::new()),
        }
    }

    pub async fn part(self, what: &'static str, id: String) -> Option<String> {
        let (supa, s) = self.account.server().ok()?;
        let bytes = supa.certificate_part(&s, what, &id).await.ok()?;
        bytes_url(&bytes)
    }

    pub fn forget(self) {
        for url in self
            .desk
            .images
            .get_untracked()
            .into_values()
            .chain(self.desk.page.get_untracked())
        {
            let _ = web_sys::Url::revoke_object_url(&url);
        }
        self.desk.images.set(HashMap::new());
        self.desk.page.set(None);
    }

    pub fn page(self, design: &str) {
        let (now, id) = (self.turn.get_value(), design.to_string());
        leptos::task::spawn_local(async move {
            let url = self.part("design", id).await;
            if self.turn.get_value() == now && url.is_some() {
                self.desk.page.set(url);
            }
        });
    }

    pub fn images(self, layout: &Layout) {
        let now = self.turn.get_value();
        let files = layout.zones.iter().map(|z| z.file.clone());
        for file in files.filter(|f| !f.is_empty()) {
            leptos::task::spawn_local(async move {
                let url = self.part("image", file.clone()).await;
                if let Some(u) = url.filter(|_| self.turn.get_value() == now) {
                    self.desk.images.update(|m| {
                        m.insert(file, u);
                    });
                }
            });
        }
    }

    pub fn fonts(self, fonts: Vec<Font>) {
        write_faces(&fonts, &self.font_urls.get_value());
        for f in fonts.clone() {
            if self.font_urls.with_value(|u| u.contains_key(&f.id)) {
                continue;
            }
            let fonts = fonts.clone();
            leptos::task::spawn_local(async move {
                let Some(url) = self.part("font", f.id.clone()).await else {
                    return;
                };
                self.font_urls.update_value(|m| {
                    m.insert(f.id.clone(), url);
                });
                write_faces(&fonts, &self.font_urls.get_value());
                // Drawn once with it, names can be measured.
                let load =
                    document()
                        .fonts()
                        .load(&format!("{} 16px \"{}\"", f.weight, face_name(&f)));
                let _ = wasm_bindgen_futures::JsFuture::from(load).await;
                self.desk.fonts_ready.update(|n| *n += 1);
            });
        }
    }
}

/// A font or a picture for a zone, sent to the Drive and recorded.
pub(super) async fn send_part(
    account: Account,
    what: &'static str,
    file: web_sys::File,
) -> Result<Sent, ErrorCode> {
    let limit = if what == "font" {
        10_000_000.0
    } else {
        PAGE_LIMIT
    };
    let good = mime(&file.name()).is_some_and(|m| {
        m.starts_with("font/") == (what == "font") && (what == "font" || m != "application/pdf")
    });
    if !good {
        return Err(ErrorCode::F415);
    }
    if file.size() > limit {
        return Err(ErrorCode::F413);
    }
    let (supa, s) = account.server()?;
    let link = supa
        .certificate_link(&s, what, &file.name(), file.size() as u64, None, None)
        .await?;
    let id = drive::send(&link, &file, mime(&file.name()), |_| (), |_| ())
        .await
        .map_err(|c| ErrorCode::parse(c).unwrap_or(ErrorCode::F500))?;
    let (supa, s) = account.server()?;
    supa.certificate_sent(&s, &id, "", false).await
}

/// Where a new picture lands on the page: its lower end corner.
pub(super) fn picture_zone(l: &Layout, file: String) -> Zone {
    Zone {
        id: l.new_id("image"),
        kind: "image".into(),
        x: 652.0,
        y: 455.0,
        w: 130.0,
        h: 90.0,
        file,
        ..Zone::default()
    }
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        ..
    } = nav;
    let open = RwSignal::new(None::<About>);
    let desk = Desk::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    // The upload going, to stop it, and the file, to send it again.
    let going = StoredValue::new_local(None::<web_sys::XmlHttpRequest>);
    let sending_turn = StoredValue::new(0_u32);
    let last_file = StoredValue::new_local(None::<web_sys::File>);
    // Sent but not A4: its id on the Drive.
    let waiting = StoredValue::new(None::<String>);

    let dresser = Dresser::new(account, desk);
    let (turn, font_urls) = (dresser.turn, dresser.font_urls);
    let part = move |what: &'static str, id: String| dresser.part(what, id);
    let forget = move || dresser.forget();
    let dress = move |e: &Editor| {
        if let Some(d) = &e.design {
            dresser.page(&d.id);
            dresser.images(&d.layout);
        }
        dresser.fonts(e.fonts.clone());
    };
    let ask = move || async move {
        let about = open.get_untracked().ok_or(ErrorCode::W404)?;
        let (supa, s) = account.server()?;
        let (workshop, design) = match &about {
            About::Workshop(w) => (Some(w.as_str()), None),
            About::Design(d) => (None, Some(d.as_str())),
            About::Standard | About::New => (None, None),
        };
        supa.certificate_editor(&s, workshop, design).await
    };
    let load = move || {
        if open.with_untracked(Option::is_none) {
            return;
        }
        turn.update_value(|t| *t += 1);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let got = ask().await;
            if turn.get_value() != now {
                return;
            }
            match got {
                Ok(e) => {
                    forget();
                    dress(&e);
                    desk.show(e);
                    if open.get_untracked() == Some(About::Standard) {
                        desk.which.set("standard".into());
                    }
                }
                Err(code) => desk.state.set(Load::Error(code.as_str().into())),
            }
        });
    };
    // What waits on the Drive for an answer that won't come goes.
    let leave_waiting = move || {
        if let Some(id) = waiting.try_update_value(Option::take).flatten() {
            leptos::task::spawn_local(async move {
                if let Ok((supa, s)) = account.server() {
                    let _ = supa.certificate_leave(&s, &id).await;
                }
            });
        }
    };
    let stop = move || {
        sending_turn.update_value(|t| *t += 1);
        if let Some(x) = going.try_update_value(Option::take).flatten() {
            let _ = x.abort();
        }
        desk.sending.set(None);
    };
    let open_for = Callback::new(move |w: Option<About>| {
        if open.with_untracked(Option::is_some) {
            stop();
            leave_waiting();
            forget();
        }
        desk.state.set(Load::Loading);
        desk.problem.set(None);
        desk.failed.set(None);
        desk.replacing.set(false);
        desk.name.set(String::new());
        turn.update_value(|t| *t += 1);
        open.set(w.clone());
        load();
        desk.others.set(Vec::new());
        if matches!(w, Some(About::Workshop(_))) {
            let now = turn.get_value();
            leptos::task::spawn_local(async move {
                let Ok((supa, s)) = account.server() else {
                    return;
                };
                let got = supa.certificate_designs(&s).await;
                if let (Ok(all), true) = (got, turn.get_value() == now || open.get_untracked() == w)
                {
                    desk.others
                        .set(all.designs.into_iter().map(|d| (d.id, d.name)).collect());
                }
            });
        }
    });
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            open_for.run(None);
        }
        who
    });
    // Online again, it is read again, unless something was changed meanwhile.
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now && !untrack(|| desk.changed()) {
            load();
        }
        now
    });

    // A page sent to the Drive; the id it has there.
    let to_drive = move |file: web_sys::File| async move {
        let (supa, s) = account.server()?;
        let in_place = desk.editor().and_then(|e| e.design).map(|d| d.id);
        let workshop = match open.get_untracked() {
            Some(About::Workshop(w)) => Some(w),
            _ => None,
        };
        let link = supa
            .certificate_link(
                &s,
                "design",
                &file.name(),
                file.size() as u64,
                workshop.as_deref(),
                in_place.as_deref(),
            )
            .await?;
        let sent = move |n: f64| {
            desk.sending.update(|s| {
                if let Some(s) = s {
                    s.sent = n;
                }
            });
        };
        let id = drive::send(&link, &file, mime(&file.name()), sent, |x| {
            going.set_value(Some(x.clone()));
        })
        .await;
        id.map_err(|c| ErrorCode::parse(c).unwrap_or(ErrorCode::F500))
    };
    let record = move |drive_id: String, called: String, fitted: bool| async move {
        let (supa, s) = account.server()?;
        supa.certificate_sent(&s, &drive_id, &called, fitted).await
    };
    // The list's pictures of the pages, by design.
    let pages = RwSignal::new(HashMap::<String, String>::new());
    // The name written beside a new design; without one, its file's.
    let called = move || {
        if open.with_untracked(|o| matches!(o, Some(About::New | About::Design(_)))) {
            desk.name.get_untracked().trim().to_string()
        } else {
            String::new()
        }
    };
    let settled = move |sent: Result<Sent, ErrorCode>, name: &str, size: f64| match sent {
        Ok(Sent::NotA4(w, h)) => {
            desk.sending.set(None);
            desk.problem.set(Some(Problem::NotA4(w, h)));
        }
        Ok(sent) => {
            // The new design is there: from now on it is the one open.
            if let (Sent::Design(id), Some(About::New)) = (sent, open.get_untracked()) {
                open.set(Some(About::Design(id)));
            }
            // Another page for a design is another picture in the list.
            if let Some(d) = desk.editor().and_then(|e| e.design) {
                pages.update(|m| {
                    m.remove(&d.id);
                });
            }
            waiting.set_value(None);
            desk.sending.set(None);
            desk.problem.set(None);
            desk.replacing.set(false);
            load();
        }
        Err(code) => {
            desk.sending.set(None);
            desk.problem.set(Some(problem_of(code, name, size)));
        }
    };
    let send = move |file: web_sys::File| {
        if desk.sending.with_untracked(Option::is_some) {
            return;
        }
        leave_waiting();
        let (name, size) = (file.name(), file.size());
        if let Some(p) = refused(&name, size) {
            desk.problem.set(Some(p));
            return;
        }
        last_file.set_value(Some(file.clone()));
        desk.problem.set(None);
        desk.sending.set(Some(Sending {
            name: name.clone(),
            sent: 0.0,
            total: size,
        }));
        sending_turn.update_value(|t| *t += 1);
        let now = sending_turn.get_value();
        leptos::task::spawn_local(async move {
            let got = to_drive(file).await;
            going.set_value(None);
            if sending_turn.get_value() != now {
                return;
            }
            let id = match got {
                Ok(id) => id,
                Err(code) => return settled(Err(code), &name, size),
            };
            waiting.set_value(Some(id.clone()));
            let sent = record(id, called(), false).await;
            if sending_turn.get_value() != now {
                return;
            }
            // What the server refuses, it takes off the Drive itself.
            if sent.is_err() {
                waiting.set_value(None);
            }
            settled(sent, &name, size);
        });
    };
    let fit = move || {
        let (Some(id), Some(file)) = (waiting.get_value(), last_file.get_value()) else {
            return;
        };
        let (name, size) = (file.name(), file.size());
        desk.problem.set(None);
        desk.sending.set(Some(Sending {
            name: name.clone(),
            sent: size,
            total: size,
        }));
        sending_turn.update_value(|t| *t += 1);
        let now = sending_turn.get_value();
        leptos::task::spawn_local(async move {
            let sent = record(id, called(), true).await;
            if sending_turn.get_value() == now {
                settled(sent, &name, size);
            }
        });
    };
    let failed = move |code: ErrorCode| desk.failed.set(Some(code.as_str().into()));
    // A font or a picture for a zone: the page stays as it is meanwhile.
    let send_one = move |what: &'static str, file: web_sys::File| {
        desk.failed.set(None);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let sent = send_part(account, what, file.clone()).await;
            if turn.get_value() != now {
                return;
            }
            match sent {
                Ok(Sent::Font(id)) => {
                    // The fonts there are now; what was changed on the page stays.
                    let Ok(new) = ask().await else {
                        return failed(ErrorCode::D503);
                    };
                    let picked = new.fonts.iter().find(|f| f.id == id).cloned();
                    font_urls.update_value(|m| {
                        m.retain(|k, _| new.fonts.iter().any(|f| f.id == *k));
                    });
                    dress(&Editor {
                        design: None,
                        ..new.clone()
                    });
                    desk.state.update(|s| {
                        if let Load::Ready(e) = s {
                            e.fonts = new.fonts;
                        }
                    });
                    let zone = desk.picked.get_untracked();
                    desk.layout.update(|l| {
                        if let (Some(f), Some(z)) = (
                            picked,
                            l.zones.iter_mut().find(|z| Some(&z.id) == zone.as_ref()),
                        ) {
                            (z.font, z.weight, z.italic) = (f.id, f.weight, f.italic);
                        }
                    });
                }
                Ok(Sent::Image(id)) => {
                    if let Ok(u) = web_sys::Url::create_object_url_with_blob(&file) {
                        desk.images.update(|m| {
                            m.insert(id.clone(), u);
                        });
                    }
                    desk.add(desk.layout.with_untracked(|l| picture_zone(l, id)));
                }
                Ok(_) => failed(ErrorCode::D500),
                Err(code) => failed(code),
            }
        });
    };
    let place = move || {
        let Some(url) = desk.page.get_untracked() else {
            desk.layout.set(Layout::first(false));
            desk.picked.set(Some("name".into()));
            return;
        };
        leptos::task::spawn_local(async move {
            let dark = is_dark(&url).await.unwrap_or(false);
            desk.layout.set(Layout::first(dark));
            desk.picked.set(Some("name".into()));
        });
    };
    let save = move || {
        let (Some(e), Some(about)) = (desk.editor(), open.get_untracked()) else {
            return;
        };
        let Some(d) = e.design.clone().filter(|_| !desk.saving.get_untracked()) else {
            return;
        };
        let own = untrack(|| desk.own());
        let layout = desk.layout.get_untracked();
        let name = Some(desk.name.with_untracked(|n| n.trim().to_string()))
            .filter(|n| !n.is_empty())
            .unwrap_or(d.name);
        desk.failed.set(None);
        desk.saving.set(true);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let done = async {
                let (supa, s) = account.server()?;
                if own {
                    supa.save_certificate_design(&s, &d.id, &name, &layout)
                        .await
                } else if let About::Workshop(w) = &about {
                    supa.choose_certificate_design(&s, w, None).await
                } else {
                    Ok(())
                }
            }
            .await;
            desk.saving.set(false);
            if turn.get_value() != now {
                return;
            }
            match done {
                Ok(()) if own => desk.state.update(|s| {
                    if let Load::Ready(Editor {
                        design: Some(d), ..
                    }) = s
                    {
                        d.layout = layout;
                        d.name = name;
                    }
                }),
                Ok(()) => load(),
                Err(code) => failed(code),
            }
        });
    };
    let choose = move |design: String| {
        let Some(About::Workshop(w)) = open.get_untracked() else {
            return;
        };
        desk.failed.set(None);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let done = async {
                let (supa, s) = account.server()?;
                supa.choose_certificate_design(&s, &w, Some(&design)).await
            }
            .await;
            if turn.get_value() != now {
                return;
            }
            match done {
                Ok(()) => {
                    leave_waiting();
                    desk.problem.set(None);
                    desk.replacing.set(false);
                    load();
                }
                Err(code) => failed(code),
            }
        });
    };
    let acts = Acts {
        send: Callback::new(send),
        stop: Callback::new(move |()| {
            stop();
            leave_waiting();
        }),
        fit: Callback::new(move |()| fit()),
        again: Callback::new(move |()| {
            if let Some(f) = last_file.get_value() {
                send(f);
            }
        }),
        place: Callback::new(move |()| place()),
        font: Callback::new(move |f| send_one("font", f)),
        image: Callback::new(move |f| send_one("image", f)),
        save: Callback::new(move |()| save()),
        choose: Callback::new(choose),
        retry: Callback::new(move |()| {
            desk.state.set(Load::Loading);
            load();
        }),
        back: Callback::new(move |()| open_for.run(None)),
    };
    let screen = Screen::new(move |phone| {
        view! { <CertificateDesign desk=desk acts=acts offline=offline phone=phone /> }.into_any()
    });

    let view = RwSignal::new("all".to_string());
    let has_all = Signal::derive(move || account.powers.with(|p| p.certificates()));
    let tabs = Tabs {
        view,
        opens: Signal::derive(move || {
            account.powers.with(|p| {
                [
                    p.certificates(),
                    p.sees("certificate_designs"),
                    p.sees_somewhere("feedback"),
                ]
            })
        }),
    };
    // The list of designs, read each time it is come back to.
    let designs = RwSignal::new(Load::<Designs>::Loading);
    let list_images = RwSignal::new(HashMap::<String, String>::new());
    let list_turn = StoredValue::new(0_u32);
    let read_list = move || {
        list_turn.update_value(|t| *t += 1);
        let now = list_turn.get_value();
        leptos::task::spawn_local(async move {
            let got = async {
                let (supa, s) = account.server()?;
                supa.certificate_designs(&s).await
            }
            .await;
            if list_turn.get_value() != now {
                return;
            }
            let all = match got {
                Ok(all) => all,
                Err(code) => return designs.set(Load::Error(code.as_str().into())),
            };
            dress(&Editor {
                fonts: all.fonts.clone(),
                ..Editor::default()
            });
            let fetch =
                |what: &'static str, id: String, into: RwSignal<HashMap<String, String>>| {
                    if into.with_untracked(|m| m.contains_key(&id)) {
                        return;
                    }
                    leptos::task::spawn_local(async move {
                        if let Some(url) = part(what, id.clone()).await {
                            into.update(|m| {
                                m.insert(id, url);
                            });
                        }
                    });
                };
            for d in &all.designs {
                fetch("design", d.id.clone(), pages);
                for f in d.layout.zones.iter().filter(|z| !z.file.is_empty()) {
                    fetch("image", f.file.clone(), list_images);
                }
            }
            designs.set(Load::Ready(all));
        });
    };
    let shown = Memo::new(move |_| {
        (pc_section.get() == "certificates" || phone_tool.get() == Some(Tool::Certificates))
            && open.with(Option::is_none)
            && account.powers.with(|p| p.sees("certificate_designs"))
            && tabs.which() == "designs"
    });
    Effect::new(move |_| {
        if shown.get() && !offline.get() && user().is_some() {
            untrack(read_list);
        }
    });
    let section = Screen::new(move |phone| {
        view! {
            {move || if open.with(Option::is_some) {
                screen.run(phone)
            } else {
                view! {
                    <CertificateDesigns state=designs pages=pages images=list_images fonts_ready=desk.fonts_ready
                        offline=offline phone=phone tabs=Some(tabs)
                        on_new=Callback::new(move |()| open_for.run(Some(About::New)))
                        on_open=Callback::new(move |id: Option<String>| {
                            open_for.run(Some(id.map_or(About::Standard, About::Design)));
                        })
                        on_retry=Callback::new(move |()| {
                            designs.set(Load::Loading);
                            read_list();
                        })
                        on_back=Callback::new(move |()| phone_tool.set(None)) />
                }
                .into_any()
            }}
        }
        .into_any()
    });
    Section {
        open,
        open_for,
        screen,
        section,
        view,
        has_all,
        tabs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_refused_before_it_is_sent() {
        assert_eq!(refused("python.PDF", 5.0), None);
        assert_eq!(refused("a.psd", 5.0), Some(Problem::Kind("a.psd".into())));
        assert_eq!(refused("a.ttf", 5.0), Some(Problem::Kind("a.ttf".into())));
        assert_eq!(refused("a.png", 2.1e7), Some(Problem::Large(2.1e7)));
    }
}
