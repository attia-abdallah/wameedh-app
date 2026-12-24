//! P7.08 Add a paper (phone 292:43455, PC 1032:91942) and changing one: only the title is
//! asked for (R78). Its scans go to the club's Drive while the rest is written. On PC it
//! takes the place of the pane beside the list. Half written, it stays when the form is left
//! with Back or by opening another paper, until it is saved, cancelled or another is started.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_supa::contacts::{Part, PartKind};
use wameedh_supa::papers::{Paper, Status};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ListCard, ListRow, RowEnd, Sheet, TextArea, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{capital, whole};
use crate::screens::page_camera::Camera;
use crate::screens::paper_scans::{Pages, PagesField, SendPage, Shots};
use crate::screens::sessions::{DateTimeSheet, PickBox};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Row {
    key: u32,
    kind: PartKind,
    label: RwSignal<String>,
    value: RwSignal<String>,
}

#[derive(Clone, Copy)]
pub struct Form {
    pub open: RwSignal<bool>,
    /// The paper being changed; empty for a new one.
    id: RwSignal<String>,
    /// Its status when it was opened, to keep it.
    status: RwSignal<Option<Status>>,
    /// What it said when it was opened: changed since, leaving and coming back finds it as
    /// it was; else it is read again. None when nothing is being written.
    before: RwSignal<Option<Paper>>,
    title: RwSignal<String>,
    followed: RwSignal<bool>,
    recipient: RwSignal<String>,
    day: RwSignal<String>,
    rows: RwSignal<Vec<Row>>,
    pub pages: Pages,
    /// Save was pressed: what is wrong shows until it's right.
    tried: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    /// The code of a save that failed.
    pub failed: RwSignal<Option<String>>,
    parts_open: RwSignal<bool>,
    next: StoredValue<u32>,
    /// Where it was made: its rows live as long as it does, not as long as what is drawn.
    owner: StoredValue<Option<Owner>>,
}

impl Form {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            id: RwSignal::new(String::new()),
            status: RwSignal::new(None),
            before: RwSignal::new(None),
            title: RwSignal::new(String::new()),
            followed: RwSignal::new(true),
            recipient: RwSignal::new(String::new()),
            day: RwSignal::new(String::new()),
            rows: RwSignal::new(Vec::new()),
            pages: Pages::new(),
            tried: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            parts_open: RwSignal::new(false),
            next: StoredValue::new(0),
            owner: StoredValue::new(Owner::current()),
        }
    }

    fn row(&self, kind: PartKind, label: &str, value: &str) -> u32 {
        self.next.update_value(|n| *n += 1);
        let key = self.next.get_value();
        let make = || Row {
            key,
            kind,
            label: RwSignal::new(label.into()),
            value: RwSignal::new(value.into()),
        };
        let row = match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        };
        self.rows.update(|r| r.push(row));
        key
    }

    fn fill(&self, p: &Paper) {
        self.id.set(p.id.clone());
        self.status.set(p.status);
        self.title.set(p.title.clone());
        self.followed.set(p.status.is_some());
        self.recipient.set(p.recipient.clone().unwrap_or_default());
        self.day.set(p.day.clone());
        self.rows.set(Vec::new());
        for x in &p.parts {
            self.row(x.kind, &x.label, &x.value);
        }
        self.pages.fill(&p.scans);
        self.tried.set(false);
        self.failed.set(None);
        self.before.set(Some(self.written()));
    }

    /// A new one, followed or kept as the list shows.
    pub fn add(&self, kept: bool, today: Day) {
        self.open.set(true);
        if self.keeps("") {
            return;
        }
        self.throw_away();
        self.fill(&Paper {
            status: (!kept).then_some(Status::Waiting),
            day: today.iso(),
            ..Paper::default()
        });
    }

    pub fn edit(&self, p: &Paper) {
        self.open.set(true);
        if self.keeps(&p.id) {
            return;
        }
        self.throw_away();
        self.fill(p);
    }

    /// The scans sent for what another form held.
    fn throw_away(&self) {
        let had = untrack(|| self.before.get().map(|b| b.scans).unwrap_or_default());
        let sent = untrack(|| self.pages.written());
        self.pages.loose.update(|l| {
            for s in sent {
                if !had.contains(&s) && !l.contains(&s.id) {
                    l.push(s.id);
                }
            }
        });
    }

    /// It is this paper that is being changed.
    pub fn changes(&self, id: &str) -> bool {
        self.id.with(|i| i == id)
    }

    /// Cancelled or saved: nothing of it is kept.
    pub fn end(&self) {
        self.open.set(false);
        self.before.set(None);
        self.failed.set(None);
        self.pages.empty();
    }

    /// This paper's form was left half written.
    fn keeps(&self, id: &str) -> bool {
        untrack(|| {
            self.id.with(|i| i == id)
                && self.before.with(|b| {
                    b.as_ref()
                        .is_some_and(|b| *b != self.written() || self.pages.going() > 0)
                })
        })
    }

    /// The files to clear away once the form is over: `None` while it is being written.
    pub fn left_over(&self) -> Option<Vec<String>> {
        let (over, ids) = (self.before.with(Option::is_none), self.pages.loose.get());
        (over && !ids.is_empty()).then_some(ids)
    }

    /// The paper as written.
    pub fn written(&self) -> Paper {
        untrack(|| {
            let typed = |s: String| Some(s.trim().to_string()).filter(|s| !s.is_empty());
            let followed = self.followed.get();
            Paper {
                id: self.id.get(),
                title: self.title.get().trim().into(),
                recipient: typed(self.recipient.get()).filter(|_| followed),
                day: self.day.get(),
                status: followed.then(|| self.status.get().unwrap_or(Status::Waiting)),
                parts: self
                    .rows
                    .get()
                    .into_iter()
                    .filter_map(|r| {
                        Some(Part {
                            kind: r.kind,
                            label: r.label.get().trim().into(),
                            value: typed(r.value.get())?,
                            ..Part::default()
                        })
                    })
                    .collect(),
                scans: self.pages.written(),
                ..Paper::default()
            }
        })
    }
}

fn kind_key(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Link => "ct-a-link",
        PartKind::Date => "ct-a-date",
        _ => "ct-own-field",
    }
}

#[component]
pub fn PaperForm(
    form: Form,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    shots: Shots,
    on_save: Callback<()>,
    on_send: SendPage,
    #[prop(optional_no_strip)] camera_start: Option<Camera>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let title = Signal::derive(move || {
        let new = form.id.with(String::is_empty);
        t(ui.lang.get(), if new { "of-add" } else { "of-edit" }, None)
    });
    let no_title = Signal::derive(move || {
        (form.tried.get() && form.title.with(|n| n.trim().is_empty()))
            .then(|| t(ui.lang.get(), "of-no-title", None))
    });
    let root = NodeRef::<leptos::html::Div>::new();
    let focus = move |at: String, wait: u64| {
        set_timeout(
            move || {
                use wasm_bindgen::JsCast;
                if let Some(el) = root
                    .get_untracked()
                    .and_then(|r| r.query_selector(&at).ok().flatten())
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = el.focus();
                }
            },
            std::time::Duration::from_millis(wait),
        );
    };
    let pages = form.pages;
    let save = Callback::new(move |_| {
        form.tried.set(true);
        if form.title.with_untracked(|n| n.trim().is_empty()) {
            focus("[aria-invalid=\"true\"]".into(), 30);
        } else if untrack(|| pages.failed()).is_some() {
            focus(".of-note-retry .btn".into(), 30);
        } else {
            // With pages on their way it is saved once they are there.
            pages.waits.set(true);
        }
    });
    Effect::new(move |_| {
        if pages.waits.get() && pages.going() == 0 {
            pages.waits.set(false);
            if pages.failed().is_none() {
                on_save.run(());
            }
        }
    });
    on_cleanup(move || {
        let _ = pages.waits.try_set(false);
    });
    let busy = Signal::derive(move || form.saving.get() || pages.waits.get());

    let choice = move || {
        let one = move |followed: bool, label: &'static str| {
            let on = move || form.followed.get() == followed;
            view! {
                <button type="button" role="radio" class="choice-option t-label" class:choice-chosen=on
                    aria-checked=move || on().to_string() on:click=move |_| form.followed.set(followed)>{tr(label)}</button>
            }
        };
        view! {
            <div class="choice ct-kinds" role="radiogroup" aria-label=tr("of-status")>
                {one(true, "of-follow")}
                {one(false, "of-only-keep")}
            </div>
        }
    };
    let day_open = RwSignal::new(false);
    let day_label = Signal::derive(move || {
        let key = if form.followed.get() {
            "of-sent"
        } else {
            "of-kept-on"
        };
        t(ui.lang.get(), key, None)
    });
    let day_shown = Signal::derive(move || {
        Day::parse(&form.day.get())
            .map(|d| capital(&d.short_with_weekday(ui.lang.get())))
            .unwrap_or_default()
    });
    let part = move |r: Row| {
        let remove = Callback::new(move |_| {
            form.rows.update(|all| all.retain(|x| x.key != r.key));
        });
        let field = match r.kind {
            PartKind::Link => view! {
                <TextField label=tr("ct-link") value=r.value kind="url" inputmode="url" autocomplete="off" />
            }
            .into_any(),
            PartKind::Date => {
                view! { <TextField label=tr("ct-date") value=r.value kind="date" /> }.into_any()
            }
            _ => view! { <TextField label=tr("ct-own-value") value=r.value autocomplete="off" /> }
                .into_any(),
        };
        view! {
            <div class="ct-part" data-row=r.key>
                <div class="ct-part-head">
                    <h3 class="t-label">{tr(kind_key(r.kind))}</h3>
                    <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=remove />
                </div>
                <TextField label=tr("ct-what-it-is") value=r.label autocomplete="off" />
                {field}
            </div>
        }
    };
    let message = move || {
        let lang = ui.lang.get();
        if offline.get() {
            return Some(
                view! {
                    <p class="offline-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 />
                        <span>{t(lang, "ct-form-offline", None)}</span>
                    </p>
                }
                .into_any(),
            );
        }
        let mut a = FluentArgs::new();
        a.set("code", whole(&form.failed.get()?));
        Some(
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(lang, "of-not-saved", Some(&a))}</span>
                </p>
            }
            .into_any(),
        )
    };
    let save_button = move || {
        view! { <Button label=tr("profile-save") busy=busy disabled=offline on_click=save /> }
    };
    let add_part = Callback::new(move |kind: PartKind| {
        form.parts_open.set(false);
        let key = form.row(kind, "", "");
        // Once the sheet is gone.
        focus(format!("[data-row=\"{key}\"] input"), 200);
    });
    let unused = (
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new("date"),
    );
    view! {
        <div class="ct-form of-form" class:ct-form-phone=phone node_ref=root>
            <h2 class=if phone { "t-title" } else { "t-title ct-form-title" }>{title}</h2>
            {message}
            <div class="of-title">
                <TextArea label=tr("of-title-must") value=form.title error=no_title />
                <Show when=move || no_title.get().is_some()>
                    <IconView icon=Icon::Alert size=20 />
                </Show>
            </div>
            <PagesField pages=pages shots=shots phone=phone on_send=on_send camera_start=camera_start />
            {choice}
            <Show when=move || form.followed.get()>
                <TextField label=tr("of-to") value=form.recipient autocomplete="off" />
            </Show>
            <PickBox label=day_label shown=day_shown on_click=Callback::new(move |_| day_open.set(true)) />
            <For each=move || form.rows.get() key=|r| r.key let:r>{part(r)}</For>
            <Button label=tr("ct-add-part") kind=ButtonKind::Secondary
                on_click=Callback::new(move |_| form.parts_open.set(true)) />
            {if phone {
                view! { <div class="ct-form-bar">{save_button()}</div> }.into_any()
            } else {
                view! {
                    <div class="ct-form-end">
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=busy
                            on_click=Callback::new(move |_| {
                                form.throw_away();
                                form.end();
                            }) />
                        {save_button()}
                    </div>
                }
                .into_any()
            }}
            <DateTimeSheet open=day_open day=form.day starts=unused.0 ends=unused.1
                marked=Signal::stored(Vec::new()) focus=unused.2 day_only=true />
            <Sheet open=form.parts_open title=tr("ct-add-part") form=true wide=true>
                <div class="ct-sheet">
                    <ListCard>
                        {[PartKind::Link, PartKind::Date, PartKind::Text].map(|k| view! {
                            <ListRow title=tr(kind_key(k)) end=RowEnd::Chevron
                                on_click=Callback::new(move |_| add_part.run(k)) />
                        }).collect_view()}
                    </ListCard>
                </div>
            </Sheet>
        </div>
    }
}

impl Form {
    /// Debug addresses: a new paper with these words.
    pub fn show(&self, p: &Paper) {
        self.open.set(true);
        self.fill(p);
        if !p.id.is_empty() {
            return;
        }
        self.status.set(Some(Status::Waiting));
    }
    pub fn show_parts(&self) {
        self.parts_open.set(true);
    }
    pub fn show_tried(&self) {
        self.tried.set(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_paper_goes_to_nobody_and_empty_parts_are_left_out() {
        Owner::new().with(|| {
            let form = Form::new();
            form.show(&Paper {
                title: " Guests ".into(),
                recipient: Some("The director".into()),
                status: Some(Status::Waiting),
                ..Paper::default()
            });
            form.row(PartKind::Link, "Form", "  ");
            form.row(PartKind::Text, "", "Room 3");
            let p = form.written();
            assert_eq!(
                (p.title.as_str(), p.status),
                ("Guests", Some(Status::Waiting))
            );
            assert_eq!(p.parts.len(), 1);
            form.followed.set(false);
            let p = form.written();
            assert_eq!((p.recipient, p.status), (None, None));
        });
    }

    #[test]
    fn a_form_half_written_stays_for_its_paper() {
        Owner::new().with(|| {
            let form = Form::new();
            let today = Day {
                year: 2026,
                month: 12,
                day: 8,
            };
            form.add(false, today);
            form.title.set("Guests".into());
            form.open.set(false);
            form.add(false, today);
            assert_eq!(form.title.get_untracked(), "Guests");
            form.edit(&Paper {
                id: "a".into(),
                title: "Room".into(),
                ..Paper::default()
            });
            assert_eq!(form.title.get_untracked(), "Room");
            form.end();
            form.add(true, today);
            assert_eq!(form.title.get_untracked(), "");
            assert_eq!(form.written().status, None);
        });
    }
}
