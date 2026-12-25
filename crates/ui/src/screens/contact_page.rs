//! P7.05 A contact (phone 291:40885 and the states beside it in 291:37191; on PC the pane of
//! P7.04): who it is, what they gave, the notes and what is around it, with Call, Email,
//! Edit and a ⋯ that has Add a note, Share with and Delete. Someone it is only shared with
//! reads it (291:41075). What wasn't written isn't there.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::contacts::{Book, Entry, GroupTitle, Kind, Part, PartKind, Reader};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RowEnd, Sheet, StateBlock,
    TextArea,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::{Form, Picker, Sending, ShareSheet, reader_line, reader_name};
use crate::screens::contacts::{
    Avatar, EntryRow, capital, comma, day, groups_of, is_sponsoring, joined, ltr, whole,
};
use crate::screens::public_profile::spaced_phone;
use crate::shared::own_field;

/// What is being done to a contact: its form, and the sheets of its page.
#[derive(Clone, Copy)]
pub struct Doing {
    pub form: Form,
    pub picker: Picker,
    /// The contact its sheets are about; the picker without it belongs to the form.
    pub of: RwSignal<Entry>,
    pub sharing: RwSignal<bool>,
    pub readers_open: RwSignal<bool>,
    pub note_open: RwSignal<bool>,
    pub note: RwSignal<String>,
    /// Save was pressed: an empty note says so.
    pub note_tried: RwSignal<bool>,
    pub note_saving: RwSignal<bool>,
    pub note_failed: RwSignal<Option<String>>,
    pub delete_open: RwSignal<bool>,
    pub deleting: RwSignal<bool>,
    pub delete_failed: RwSignal<Option<String>>,
    /// The file whose address is asked for, and one that didn't open, with its code.
    pub file_opening: RwSignal<Option<String>>,
    pub file_failed: RwSignal<Option<(String, String)>>,
}

impl Doing {
    pub fn new() -> Self {
        Self {
            form: Form::new(),
            picker: Picker::new(),
            of: RwSignal::new(Entry::default()),
            sharing: RwSignal::new(false),
            readers_open: RwSignal::new(false),
            note_open: RwSignal::new(false),
            note: RwSignal::new(String::new()),
            note_tried: RwSignal::new(false),
            note_saving: RwSignal::new(false),
            note_failed: RwSignal::new(None),
            delete_open: RwSignal::new(false),
            deleting: RwSignal::new(false),
            delete_failed: RwSignal::new(None),
            file_opening: RwSignal::new(None),
            file_failed: RwSignal::new(None),
        }
    }
    /// Another account signed in: nothing of the last one stays.
    pub fn clear(&self) {
        self.form.end();
        for open in [
            self.picker.open,
            self.readers_open,
            self.note_open,
            self.delete_open,
        ] {
            open.set(false);
        }
        self.note.set(String::new());
        self.of.set(Entry::default());
    }
    pub fn add_note(&self, e: &Entry) {
        // A note half written stays for its contact only.
        if self.of.with_untracked(|o| o.id != e.id) {
            self.note.set(String::new());
        }
        self.of.set(e.clone());
        self.note_tried.set(false);
        self.note_failed.set(None);
        self.note_open.set(true);
    }
    pub fn readers(&self, e: &Entry) {
        self.about(e);
        self.readers_open.set(true);
    }
    pub fn share(&self, e: &Entry) {
        self.about(e);
        self.readers_open.set(false);
        self.sharing.set(true);
        self.picker.start(e.shared.clone());
    }
    pub fn delete(&self, e: &Entry) {
        self.about(e);
        self.delete_failed.set(None);
        self.delete_open.set(true);
    }
    fn about(&self, e: &Entry) {
        if self.of.with_untracked(|o| o.id != e.id) {
            self.note.set(String::new());
        }
        self.of.set(e.clone());
    }
}

/// What the section does when it is asked.
#[derive(Clone, Copy)]
pub struct Acts {
    /// The form, as written.
    pub on_save: Callback<()>,
    /// Who the contact is shared with, now.
    pub on_share: Callback<Vec<Reader>>,
    pub on_note: Callback<()>,
    pub on_delete: Callback<()>,
    /// Sends a part's file to the club's Drive.
    pub on_send: Callback<Sending>,
    /// Saves a contact's file on this device.
    pub on_file: Callback<String>,
}

/// A link typed with or without its beginning; only a web address opens.
fn web(link: &str) -> String {
    let low = link.to_lowercase();
    if low.starts_with("https://") || low.starts_with("http://") {
        link.to_string()
    } else {
        format!("https://{link}")
    }
}

fn first_name(name: &str) -> &str {
    name.split_whitespace().next().unwrap_or(name)
}

pub(crate) fn value(label: String, v: impl IntoView + 'static) -> AnyView {
    view! {
        <div class="row">
            <span class="row-text"><span class="row-title t-body">{label}</span></span>
            <span class="row-value t-body"><bdi>{v}</bdi></span>
        </div>
    }
    .into_any()
}

fn named(lang: Lang, p: &Part, k: &'static str) -> String {
    match p.label.is_empty() {
        true => t(lang, k, None),
        false => p.label.clone(),
    }
}

/// A part that isn't a file: a link, a date or a field.
pub(crate) fn said_part(lang: Lang, p: &Part) -> AnyView {
    let named = |k| named(lang, p, k);
    match p.kind {
        PartKind::Link => {
            let shown = p.value.trim_start_matches("https://").to_string();
            value(
                named("ct-link"),
                view! { <a class="ct-value-link" dir="ltr" href=web(&p.value) target="_blank" rel="noopener noreferrer">{shown}</a> },
            )
        }
        PartKind::Text => value(named("ct-own-field"), p.value.clone()),
        PartKind::File => value(named("ct-file"), p.value.clone()),
        kind => value(
            named(own_field::kind_key(kind)),
            own_field::said(lang, kind, &p.value),
        ),
    }
}

fn part(
    lang: Lang,
    p: &Part,
    doing: Doing,
    offline: Signal<bool>,
    on_file: Callback<String>,
) -> AnyView {
    let (PartKind::File, Some(id)) = (p.kind, p.file.clone()) else {
        return said_part(lang, p);
    };
    let one = id.clone();
    let opening = move || doing.file_opening.with(|o| o.as_ref() == Some(&one));
    value(
        named(lang, p, "ct-file"),
        view! {
            <button type="button" class="ct-value-link" dir="auto" disabled=offline
                aria-busy=move || opening().to_string()
                on:click=move |_| on_file.run(id.clone())>{p.value.clone()}</button>
        },
    )
}

fn failure(lang: Lang, key: &'static str, code: Option<String>) -> Option<impl IntoView> {
    let mut a = FluentArgs::new();
    a.set("code", whole(&code?));
    Some(view! {
        <p class="form-message form-message-error t-label-regular" role="alert">
            <IconView icon=Icon::Alert size=18 />
            <span>{t(lang, key, Some(&a))}</span>
        </p>
    })
}

/// The contact itself, beside the list on PC or as a page on a phone.
#[component]
pub fn ContactBody(
    entry: Entry,
    book: Book,
    this_year: i32,
    doing: Doing,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// It was just saved.
    #[prop(into)]
    saved: Signal<bool>,
    /// Opens another contact.
    on_go: Callback<(Kind, String)>,
    /// Saves one of its files.
    on_file: Callback<String>,
    #[prop(optional_no_strip)] on_ticket: Option<Callback<String>>,
    /// The tickets about it, by id and title.
    #[prop(optional, into)]
    tickets: Signal<Vec<(String, String)>>,
    /// The options open (debug page only).
    #[prop(optional)]
    options_open: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let w = move |k: &'static str| t(lang, k, None);
    let e = entry;
    let person = e.kind == Kind::Person;
    let org = e.organisation_name.clone();
    let opens = |label: String, caption: String, go: Callback<()>| {
        // What was typed keeps its own order inside Arabic.
        let caption = format!("\u{2068}{caption}\u{2069}");
        view! { <ListRow title=label caption=caption end=RowEnd::Chevron on_click=go /> }.into_any()
    };
    let card =
        |rows: Vec<AnyView>| (!rows.is_empty()).then(|| view! { <ListCard>{rows}</ListCard> });
    let tel = e
        .phone
        .as_ref()
        .map(|p| format!("tel:{}", p.replace(' ', "")));
    let mailto = e.email.as_ref().map(|m| format!("mailto:{m}"));

    // Read only (291:41075): none, and the phone and email themselves still open.
    let actions = e.edit.then(|| {
        let link = |href: String, label: &'static str| {
            view! { <a class="btn btn-secondary t-label" href=href><span class="btn-face">{w(label)}</span></a> }
        };
        let options = RwSignal::new(options_open);
        let mut a = FluentArgs::new();
        a.set("name", e.name.clone());
        let more = t(lang, "pq-more", Some(&a));
        let choices = ["ct-add-note", "ct-share-with", "ct-delete"]
            .map(|k| (k.to_string(), w(k)))
            .to_vec();
        let (one, two, all) = (e.clone(), e.clone(), book.clone());
        let pick = Callback::new(move |k: String| match k.as_str() {
            "ct-add-note" => doing.add_note(&one),
            "ct-share-with" => doing.share(&one),
            _ => doing.delete(&one),
        });
        view! {
            <div class="ct-actions">
                {tel.clone().map(|h| link(h, "ct-call"))}
                {mailto.clone().map(|h| link(h, "ct-email"))}
                <Button label=w("ct-edit") kind=ButtonKind::Quiet disabled=offline
                    on_click=Callback::new(move |_| doing.form.edit(&all, &two)) />
                <span class="menu-anchor wo-more ct-more">
                    <IconButton icon=Icon::More label=more disabled=offline
                        on_click=Callback::new(move |_| options.update(|o| *o = !*o)) />
                    <ChoiceMenu title=e.name.clone() value=RwSignal::new(String::new()) open=options
                        phone=Signal::stored(phone) options=Signal::stored(choices) on_pick=pick />
                </span>
            </div>
        }
    });

    let groups = groups_of(lang, &book, &e).join(comma(lang));
    let mut facts = Vec::new();
    let said = |k: &'static str, v: &Option<String>| v.clone().map(|v| value(w(k), v));
    let linked = |k: &'static str, href: Option<String>, v: Option<String>| {
        Some(value(
            w(k),
            view! { <a class="ct-value-link" href=href?>{ltr(&v?)}</a> },
        ))
    };
    if person {
        facts.extend((!groups.is_empty()).then(|| value(w("ct-groups"), groups.clone())));
    }
    facts.extend(linked(
        "ct-phone",
        tel,
        e.phone.as_deref().map(spaced_phone),
    ));
    facts.extend(linked("ct-email", mailto, e.email.clone()));
    facts.extend(said("ct-met", &e.met));
    facts.extend(said("ct-speciality", &e.speciality));
    facts.extend(said("ct-interests", &e.interests));
    facts.extend(
        e.parts
            .iter()
            .map(|p| part(lang, p, doing, offline, on_file)),
    );

    let years: Vec<AnyView> = e
        .years
        .iter()
        .map(|y| match (on_ticket, y.ticket.clone()) {
            (Some(open), Some(id)) => opens(
                y.year.to_string(),
                y.what.clone(),
                Callback::new(move |_| open.run(id.clone())),
            ),
            _ => value(y.year.to_string(), y.what.clone()),
        })
        .collect();
    let gives = is_sponsoring(&book, &e.groups);
    let label = move |k: &'static str| view! { <h3 class="ct-label t-label">{w(k)}</h3> };

    let notes = (!e.notes.is_empty()).then(|| {
        let all = e
            .notes
            .iter()
            .map(|n| {
                let on = day(lang, &n.on, this_year);
                let head = joined(lang, &[n.by.as_deref(), Some(on.as_str())]);
                view! {
                    <li class="ct-one-note">
                        <Avatar name=n.by.clone().unwrap_or_default() class="ct-avatar-small" />
                        <div>
                            <p class="ct-note-by t-caption">{head}</p>
                            <p class="t-body" dir="auto">{n.body.clone()}</p>
                        </div>
                    </li>
                }
            })
            .collect_view();
        view! { {label("ct-notes")} <ul class="ct-notes">{all}</ul> }
    });

    let mut around = Vec::new();
    if let Some(name) = org.clone().filter(|_| person) {
        // One this person doesn't see is only its name.
        let seen = e
            .organisation
            .clone()
            .filter(|id| book.entries.iter().any(|o| o.id == *id));
        around.push(match seen {
            Some(id) => opens(
                w("ct-organisation"),
                name,
                Callback::new(move |_| on_go.run((Kind::Organisation, id.clone()))),
            ),
            None => value(w("ct-organisation"), name),
        });
    }
    if let Some(open) = on_ticket {
        // One opens at once; several are chosen from.
        let several = RwSignal::new(false);
        let go = Callback::new(move |_| match tickets.get_untracked().as_slice() {
            [one] => open.run(one.0.clone()),
            _ => several.set(true),
        });
        let row = move || {
            let all = tickets.get();
            (!all.is_empty()).then(|| {
                let names: Vec<_> = all.iter().map(|x| x.1.as_str()).collect();
                let names = format!("\u{2068}{}\u{2069}", names.join(comma(lang)));
                view! {
                    <div class="menu-anchor menu-anchor-wide">
                        <ListRow title=w("ct-tickets") caption=names end=RowEnd::Chevron on_click=go />
                        <ChoiceMenu title=w("ct-tickets") value=RwSignal::new(String::new()) open=several wide=true
                            phone=Signal::stored(phone) options=Signal::stored(all) on_pick=open />
                    </div>
                }
            })
        };
        around.push(row.into_any());
    }
    if let Some(by) = e.added_by.as_deref() {
        let on = day(lang, &e.added_on, this_year);
        around.push(value(
            w("ct-added-by"),
            joined(lang, &[Some(by), Some(on.as_str())]),
        ));
    }
    if !e.shared.is_empty() {
        let who: Vec<_> = e.shared.iter().map(|r| reader_name(lang, r)).collect();
        let who = who.join(comma(lang));
        let one = e.clone();
        around.push(match e.edit {
            true => opens(
                w("ct-shared"),
                who,
                Callback::new(move |_| doing.readers(&one)),
            ),
            false => value(w("ct-shared"), who),
        });
    }

    let there: Vec<Entry> = book
        .entries
        .iter()
        .filter(|p| !person && p.organisation.as_deref() == Some(e.id.as_str()))
        .cloned()
        .collect();
    let there = (!there.is_empty()).then(|| {
        let open = Callback::new(move |p: Entry| on_go.run((Kind::Person, p.id)));
        let rows = there
            .into_iter()
            .map(|p| view! { <EntryRow entry=p this_year=this_year on=false on_open=Some(open) /> })
            .collect_view();
        view! { {label("ct-there")} <div class="ct-rows ct-there">{rows}</div> }
    });

    let head = if person {
        let role = e.role.as_deref().map(capital);
        let under = joined(lang, &[role.as_deref(), org.as_deref()]);
        view! {
            <div class="ct-who">
                <Avatar name=e.name.clone() class="ct-avatar-big" />
                <div>
                    <h2 class="t-title">{e.name.clone()}</h2>
                    {(!under.is_empty()).then(|| view! { <p class="t-body"><bdi>{under}</bdi></p> })}
                </div>
            </div>
        }
        .into_any()
    } else {
        view! {
            <h2 class="t-title ct-org">{e.name.clone()}</h2>
            {e.about.clone().map(|a| view! { <p class="ct-about t-body" dir="auto">{a}</p> })}
        }
        .into_any()
    };
    let files: Vec<_> = e.parts.iter().filter_map(|p| p.file.clone()).collect();
    let not_opened = move || {
        let (_, code) = doing.file_failed.get().filter(|(f, _)| files.contains(f))?;
        failure(lang, "ct-file-not-opened", Some(code))
    };
    view! {
        <div class="ct-pane">
            {move || saved.get().then(|| view! {
                <p class="form-message form-message-success t-label-regular ct-note" role="status">
                    <IconView icon=Icon::Check size=18 />
                    <span>{w("ct-saved")}</span>
                </p>
            })}
            {head}
            {actions}
            {not_opened}
            {(!person && !groups.is_empty()).then(|| view! {
                <p class="ct-in t-label-regular"><span>{w("ct-groups")}</span>" "{groups}</p>
            })}
            {card(facts)}
            {(!years.is_empty()).then(|| view! {
                {label(if gives { "ct-gave" } else { "ct-together" })}
                {card(years)}
            })}
            {e.how.clone().filter(|_| !person).map(|h| view! {
                {label(if gives { "ct-yes" } else { "ct-ask" })}
                <p class="ct-how t-body" dir="auto">{h}</p>
            })}
            {there}
            {notes}
            {card(around)}
        </div>
    }
}

/// It was deleted, or it isn't shared with them (291:41418).
#[component]
pub fn ContactGone(on_back: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let body = Signal::derive(move || whole(&t(ui.lang.get(), "ct-gone-body", None)));
    view! {
        <div class="ct-gone">
            <StateBlock icon=Icon::Workshop title=tr("ct-gone") body=body
                action=Box::new(move || view! {
                    <Button label=tr("ct-back") kind=ButtonKind::Secondary on_click=on_back />
                }.into_any()) />
        </div>
    }
}

/// The sheets of a contact's page: who it is shared with, a note, deleting it. The picker is
/// the form's too.
#[component]
pub fn ContactSheets(
    doing: Doing,
    acts: Acts,
    #[prop(into)] titles: Signal<Vec<GroupTitle>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let form = doing.form;

    let picked = Callback::new(move |who: Vec<Reader>| {
        if doing.sharing.get_untracked() {
            acts.on_share.run(who);
        } else {
            form.shared.set(who);
            doing.picker.open.set(false);
        }
    });

    let who_may = move || {
        let lang = ui.lang.get();
        doing.of.with(|e| {
            let who = match &e.added_by {
                _ if e.mine => return t(lang, "ct-readers-you", None),
                Some(by) => first_name(by).to_string(),
                None => return t(lang, "ct-readers-group", None),
            };
            let mut a = FluentArgs::new();
            a.set("name", who);
            t(lang, "ct-readers", Some(&a))
        })
    };
    let readers = move || {
        let lang = ui.lang.get();
        doing.of.with(|e| {
            e.shared
                .iter()
                .map(|r| value(reader_name(lang, r), reader_line(lang, r)))
                .collect::<Vec<_>>()
        })
    };

    let empty = Signal::derive(move || {
        (doing.note_tried.get() && doing.note.with(|n| n.trim().is_empty()))
            .then(|| t(ui.lang.get(), "ct-note-empty", None))
    });
    let save_note = Callback::new(move |_| {
        doing.note_tried.set(true);
        if doing.note.with_untracked(|n| !n.trim().is_empty()) {
            acts.on_note.run(());
        }
    });

    let question = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", doing.of.with(|e| e.name.clone()));
        t(ui.lang.get(), "ct-delete-title", Some(&a))
    });
    let goes = Signal::derive(move || {
        let (notes, files) = doing.of.with(|e| {
            let files = e.parts.iter().any(|p| p.kind == PartKind::File);
            (!e.notes.is_empty(), files)
        });
        let key = match (notes, files) {
            (true, true) => "ct-delete-all",
            (true, false) => "ct-delete-body",
            (false, true) => "ct-delete-files",
            (false, false) => "ct-delete-only",
        };
        t(ui.lang.get(), key, None)
    });
    view! {
        <ShareSheet picker=doing.picker titles=titles on_done=picked />
        <Sheet open=doing.readers_open title=tr("ct-shared") form=true wide=true>
            <div class="ct-sheet">
                <p class="t-caption">{who_may}</p>
                <ListCard>{readers}</ListCard>
                <span class="ct-wide-action">
                    <Button label=tr("ct-share-someone") kind=ButtonKind::Secondary
                        on_click=Callback::new(move |_| doing.share(&doing.of.get_untracked())) />
                </span>
            </div>
        </Sheet>
        <Sheet open=doing.note_open title=tr("ct-add-note") form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=doing.note_saving
                    on_click=Callback::new(move |_| {
                        doing.note.set(String::new());
                        doing.note_open.set(false);
                    }) />
                <Button label=tr("profile-save") busy=doing.note_saving on_click=save_note />
            }.into_any())>
            <div class="ct-sheet">
                {move || failure(ui.lang.get(), "ct-not-saved", doing.note_failed.get())}
                <TextArea label=tr("ct-a-note") value=doing.note error=empty />
            </div>
        </Sheet>
        <Sheet open=doing.delete_open title=question body=goes form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <Button label=tr("ct-keep") kind=ButtonKind::Quiet disabled=doing.deleting
                    on_click=Callback::new(move |_| doing.delete_open.set(false)) />
                <Button label=tr("pq-delete") kind=ButtonKind::Destructive busy=doing.deleting
                    on_click=acts.on_delete />
            }.into_any())>
            {move || failure(ui.lang.get(), "ct-not-deleted", doing.delete_failed.get())}
        </Sheet>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_only_opens_the_web() {
        assert_eq!(web("brandt.dz/list"), "https://brandt.dz/list");
        assert_eq!(web("http://brandt.dz"), "http://brandt.dz");
        assert_eq!(web("HTTPS://brandt.dz"), "HTTPS://brandt.dz");
        assert_eq!(web("javascript:alert(1)"), "https://javascript:alert(1)");
    }

    #[test]
    fn a_note_half_written_stays_for_its_contact() {
        Owner::new().with(|| {
            let doing = Doing::new();
            let (a, b) = (
                Entry {
                    id: "a".into(),
                    ..Entry::default()
                },
                Entry {
                    id: "b".into(),
                    ..Entry::default()
                },
            );
            doing.add_note(&a);
            doing.note.set("Call in March".into());
            doing.note_open.set(false);
            doing.add_note(&a);
            assert_eq!(doing.note.get_untracked(), "Call in March");
            doing.add_note(&b);
            assert_eq!(doing.note.get_untracked(), "");
        });
    }
}
