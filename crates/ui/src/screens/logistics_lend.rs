//! P9.04 Lend (section 336:33632, PC 336:33633, phone 336:38989): to someone with an account,
//! to a team or a project (`logistics_group`), or without an account (336:35678), several items in one loan, for a workshop or anything typed,
//! back by a day or no day. On PC a dialog over the page it was opened from, on a phone a page
//! of its own. The parts of its form that taking back uses too are here.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::{Day, calendar_title, days_in_month, week_heads};
use wameedh_supa::loans::{Found, Lines, LoanDraft, Purpose, To};
use wameedh_supa::logistics::Item;

use super::logistics_form::tidy;
use super::logistics_group::{GroupFields, GroupForm};
use super::logistics_inventory::{InventoryState, one_piece, with_n};
use super::logistics_many::HowMany;
use super::logistics_photo::ItemPhoto;
use super::logistics_pick::AddItems;
use super::logistics_words::{capital, day, found_line, names};
use crate::app::Ui;
use crate::controls::menu::OwnChoice;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RowEnd, Sheet, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::Thumbs;
use crate::screens::unlock::first_name;

/// Before what was typed as the reason; a workshop's is its id.
const OWN: &str = "own:";

/// One item on the way out.
#[derive(Clone, Copy)]
pub struct Pick {
    pub item: RwSignal<String>,
    pub n: RwSignal<String>,
    /// The database said there are only this many.
    pub short: RwSignal<Option<u32>>,
    /// More were asked than are there: it is all of them, and says so.
    capped: RwSignal<bool>,
}

/// A press and what it sent: the same again keeps its id, so an answer that got lost never
/// does it twice.
pub struct Tried<T: Send + Sync + 'static>(StoredValue<Option<(String, T)>>);

impl<T: Send + Sync + 'static> Clone for Tried<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Send + Sync + 'static> Copy for Tried<T> {}

impl<T: PartialEq + Clone + Send + Sync + 'static> Tried<T> {
    pub fn new() -> Self {
        Self(StoredValue::new(None))
    }
    pub fn id(&self, sends: &T) -> String {
        if let Some((id, _)) = self.0.get_value().filter(|(_, was)| was == sends) {
            return id;
        }
        let id = super::logistics_words::new_id();
        self.0.set_value(Some((id.clone(), sends.clone())));
        id
    }
    pub fn forget(&self) {
        self.0.set_value(None);
    }
}

#[derive(Clone, Copy)]
pub struct LendForm {
    pub open: RwSignal<bool>,
    /// What is typed under "To"; the name of who was picked.
    pub words: RwSignal<String>,
    pub to: RwSignal<Option<Found>>,
    /// None until an answer is here.
    pub found: RwSignal<Option<Vec<Found>>>,
    /// The step for someone without an account.
    pub without: RwSignal<bool>,
    pub name: RwSignal<String>,
    pub phone: RwSignal<String>,
    /// The step for a new group.
    pub group: GroupForm,
    pub lines: RwSignal<Vec<Pick>>,
    pub purposes: RwSignal<Vec<Purpose>>,
    pub purpose: RwSignal<String>,
    pub back_by: RwSignal<String>,
    /// "" is today.
    pub lent_on: RwSignal<String>,
    /// The step that adds items, and what is typed in it.
    pub adding: RwSignal<bool>,
    pub add_words: RwSignal<String>,
    pub note: RwSignal<String>,
    /// Lend was pressed: what is missing says so.
    pub tried: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    /// The error's code.
    pub failed: RwSignal<Option<String>>,
    pub sent: Tried<LoanDraft>,
    /// Where it was made: its lines live as long as it does, not as long as the button that
    /// opened it.
    owner: StoredValue<Option<Owner>>,
}

impl LendForm {
    pub fn new() -> Self {
        let text = || RwSignal::new(String::new());
        Self {
            open: RwSignal::new(false),
            words: text(),
            to: RwSignal::new(None),
            found: RwSignal::new(None),
            without: RwSignal::new(false),
            name: text(),
            phone: text(),
            group: GroupForm::new(),
            lines: RwSignal::new(vec![]),
            purposes: RwSignal::new(vec![]),
            purpose: text(),
            back_by: text(),
            lent_on: text(),
            adding: RwSignal::new(false),
            add_words: text(),
            note: text(),
            tried: RwSignal::new(false),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            sent: Tried::new(),
            owner: StoredValue::new(Owner::current()),
        }
    }

    pub fn start(&self, item: Option<String>, to: Option<Found>) {
        self.words
            .set(to.as_ref().map(|f| f.name.clone()).unwrap_or_default());
        self.to.set(to);
        self.found.set(None);
        self.without.set(false);
        self.group.clear();
        self.group.open.set(false);
        self.adding.set(false);
        for s in [
            self.name,
            self.phone,
            self.purpose,
            self.back_by,
            self.lent_on,
            self.add_words,
            self.note,
        ] {
            s.set(String::new());
        }
        self.lines.set(vec![]);
        if let Some(i) = item {
            self.add(i, 1);
        }
        self.tried.set(false);
        self.busy.set(false);
        self.failed.set(None);
        self.sent.forget();
        self.open.set(true);
    }

    pub fn add(&self, item: String, n: u32) {
        let make = || Pick {
            item: RwSignal::new(item),
            n: RwSignal::new(n.to_string()),
            short: RwSignal::new(None),
            capped: RwSignal::new(false),
        };
        let pick = match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        };
        self.lines.update(|l| l.push(pick));
    }

    /// The items picked, by their ids.
    fn picked(&self) -> Vec<String> {
        self.lines
            .with(|l| l.iter().map(|p| p.item.get()).collect())
    }

    /// Back before it was lent.
    fn too_early(&self) -> bool {
        let day = self.lent_on.get();
        self.back_by
            .with(|b| !b.is_empty() && !day.is_empty() && *b < day)
    }

    /// How many pieces in all.
    pub fn total(&self) -> u32 {
        self.lines
            .with(|l| l.iter().map(|p| p.n.with(|n| n.parse().unwrap_or(0))).sum())
    }

    /// What is typed is a search: nobody is picked yet.
    fn choosing(&self) -> bool {
        self.to.with(Option::is_none) && self.words.with(|w| !w.trim().is_empty())
    }

    /// What to send; None while it says nobody or nothing.
    pub fn draft(&self) -> Option<LoanDraft> {
        let f = self.to.get_untracked()?;
        let to = match (f.person, f.borrower, f.source.zip(f.id), f.members) {
            (Some(p), ..) => To::Person(p),
            (_, Some(b), ..) => To::Borrower(b),
            (_, _, Some((source, id)), _) => To::Of { source, id },
            (.., Some(members)) => To::Group {
                name: f.name,
                members,
            },
            _ => To::Without {
                name: f.name,
                phone: f.phone.unwrap_or_default(),
            },
        };
        let lines: Lines = self.lines.with_untracked(|l| {
            l.iter()
                .map(|p| {
                    let n = p.n.with_untracked(|n| n.parse().unwrap_or(0));
                    (p.item.get_untracked(), n)
                })
                .filter(|(_, n)| *n > 0)
                .collect()
        });
        let some = |s: String| Some(tidy(&s)).filter(|s| !s.is_empty());
        let picked = self.purpose.get_untracked();
        let (purpose, workshop) = match picked.strip_prefix(OWN) {
            Some(typed) => (some(typed.to_string()), None),
            None => {
                let named =
                    |l: &Vec<Purpose>| l.iter().find(|p| p.id == picked).map(|p| p.name.clone());
                let name = self.purposes.with_untracked(named);
                (name, some(picked))
            }
        };
        (!lines.is_empty()).then_some(LoanDraft {
            to,
            lines,
            purpose,
            workshop,
            back_by: some(self.back_by.get_untracked()),
            note: some(self.note.get_untracked()),
            lent_on: some(self.lent_on.get_untracked()),
        })
    }
}

impl Default for LendForm {
    fn default() -> Self {
        Self::new()
    }
}

/// An item with its photo, a line about it, how many of it, and what ends the row.
#[component]
pub(super) fn ItemLine(
    item: String,
    #[prop(into)] name: String,
    photo: Option<String>,
    thumbs: Thumbs,
    #[prop(into)] line: Signal<String>,
    /// The line is what matters now.
    #[prop(optional, into)]
    strong: Signal<bool>,
    n: RwSignal<String>,
    from: u32,
    #[prop(into)] most: Signal<Option<u32>>,
    capped: RwSignal<bool>,
    /// Under the line.
    #[prop(optional, into)]
    under: ViewFn,
    /// The number can't change.
    #[prop(optional)]
    fixed: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let label = Signal::stored(name.clone());
    view! {
        <div class="ln-line">
            <span class="ln-line-photo">
                {photo.map(|p| view! { <ItemPhoto item=item photo=p thumbs=thumbs class="lg-photo-row" /> })}
            </span>
            <span class="ln-line-text">
                <span class="t-body-strong lg-name lg-own">{name}</span>
                <span class="t-caption lg-copy" class:lg-ink=strong role=move || strong.get().then_some("alert")>{line}</span>
                {move || under.run()}
            </span>
            <div class="ln-many"><HowMany label=label n=n from=from most=most capped=capped fixed=fixed /></div>
            {children.map(|c| c())}
        </div>
    }
}

/// "Not lent. Try again. Error D-500", on top of the form it leaves as it was.
pub(super) fn wrong(words: String) -> impl IntoView {
    view! {
        <p class="form-message form-message-error t-label-regular lg-message" role="alert">
            <IconView icon=Icon::Alert size=18 />
            <span>{words}</span>
        </p>
    }
}

pub(super) fn with_code(lang: Lang, key: &str, code: &str) -> String {
    let mut a = FluentArgs::new();
    a.set("code", one_piece(code));
    t(lang, key, Some(&a))
}

/// A form of Logistics: a dialog on PC, a page of its own on a phone. `actions` are the
/// dialog's buttons, `foot` the phone's.
pub(super) fn form_page(
    phone: bool,
    open: RwSignal<bool>,
    title: Signal<String>,
    on_back: Callback<()>,
    body: AnyView,
    actions: ViewFn,
    foot: ViewFn,
) -> AnyView {
    let ui = expect_context::<Ui>();
    if phone {
        return view! {
            <div class="lg lg-phone lg-full lg-form-page">
                <div class="lg-main">
                    <nav class="lg-nav"><IconButton icon=Icon::Back label=Signal::derive(move || t(ui.lang.get(), "go-back", None)) on_click=on_back /></nav>
                    <h1 class="t-large-title lg-title lg-own">{title}</h1>
                    <div class="lg-form">{body}</div>
                </div>
                {move || foot.run()}
            </div>
        }
        .into_any();
    }
    view! {
        <Sheet open=open title=title form=true wide=true actions=Box::new(move || view! { {move || actions.run()} }.into_any())>
            <div class="lg-form">{body}</div>
        </Sheet>
    }
    .into_any()
}

/// A field that opens a menu or a sheet.
#[component]
fn OpensField(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] shown: Signal<String>,
    #[prop(optional, into)] wrong: Signal<bool>,
    on_click: Callback<()>,
) -> impl IntoView {
    view! {
        <button type="button" class="field-box field-select t-body" class:field-error=wrong aria-haspopup="dialog"
            aria-invalid=move || wrong.get().then_some("true")
            aria-label=move || format!("{}: {}", label.get(), shown.get()) on:click=move |_| on_click.run(())>
            <span class="field-input">{shown}</span>
            <IconView icon=Icon::ChevronDown size=20 />
        </button>
    }
}

/// "Lent on" and "Back by": a month to pick a day in, or none.
#[component]
fn DaySheet(
    open: RwSignal<bool>,
    day: RwSignal<String>,
    today: String,
    /// The first day and the last that can be picked, "" for no such day.
    #[prop(into)]
    within: Signal<(String, String)>,
    /// What no day is called.
    none: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let now = Day::parse(&today).unwrap_or(Day {
        year: 2026,
        month: 1,
        day: 1,
    });
    let month = RwSignal::new(now.month_shift(0));
    Effect::new(move |_| {
        if open.get() {
            month.set(
                Day::parse(&day.get_untracked())
                    .unwrap_or(now)
                    .month_shift(0),
            );
        }
    });
    let pick = move |d: String| {
        day.set(d);
        open.set(false);
    };
    let edge = move |of: fn(&(String, String)) -> &String| {
        within.with(|w| Day::parse(of(w)).map(|d| (d.year, d.month)))
    };
    let at = move || month.with(|m| (m.year, m.month));
    let first = Signal::derive(move || edge(|w| &w.0).is_some_and(|e| at() <= e));
    let last = Signal::derive(move || edge(|w| &w.1).is_some_and(|e| at() >= e));
    let nav = ViewFn::from(move || {
        view! {
            <span class="dt-nav">
                <IconButton icon=Icon::ChevronStart label=tr("dt-prev") disabled=first
                    on_click=Callback::new(move |_| month.update(|m| *m = m.month_shift(-1))) />
                <IconButton icon=Icon::Chevron label=tr("dt-next") disabled=last
                    on_click=Callback::new(move |_| month.update(|m| *m = m.month_shift(1))) />
            </span>
        }
    });
    let grid = move || {
        let lang = ui.lang.get();
        let m = month.get();
        let (from, to) = within.get();
        let blanks = (m.weekday() + 2) % 7;
        view! {
            <div class="dt-grid">
                {week_heads(lang).iter().map(|h| view! { <span class="dt-head t-caption">{*h}</span> }).collect_view()}
                {(0..blanks).map(|_| view! { <span aria-hidden="true"></span> }).collect_view()}
                {(1..=days_in_month(m.year, m.month)).map(|n| {
                    let iso = Day { day: n, ..m }.iso();
                    let on = {
                        let iso = iso.clone();
                        Memo::new(move |_| day.with(|d| *d == iso))
                    };
                    let off = iso < from || (!to.is_empty() && iso > to);
                    view! {
                        <button type="button" class="dt-day t-body" class:dt-day-on=on disabled=off
                            aria-pressed=move || on.get().to_string() on:click=move |_| pick(iso.clone())>{n}</button>
                    }
                }).collect_view()}
            </div>
        }
    };
    let title = Signal::derive(move || calendar_title(month.get(), ui.lang.get()));
    view! {
        <Sheet open=open title=title form=true wide=true title_end=nav
            actions=Box::new(move || view! {
                <Button label=tr(none) kind=ButtonKind::Quiet on_click=Callback::new(move |_| pick(String::new())) />
            }.into_any())>
            {grid}
        </Sheet>
    }
}

#[component]
pub fn LendView(
    form: LendForm,
    #[prop(into)] state: Signal<InventoryState>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] today: String,
    thumbs: Thumbs,
    on_lend: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    let item = move |id: &str| -> Option<Item> {
        state.with(|s| match s {
            InventoryState::Ready(inv) => inv.item(id).cloned(),
            _ => None,
        })
    };
    // Typing over the name picks nobody again.
    Effect::new(move |_| {
        let words = form.words.get();
        if form
            .to
            .with_untracked(|f| f.as_ref().is_some_and(|f| f.name != words))
        {
            form.to.set(None);
        }
    });
    let choosing = Memo::new(move |_| form.choosing());
    let pick_who = Callback::new(move |f: Found| {
        form.words.set(f.name.clone());
        form.to.set(Some(f));
    });
    let start_without = Callback::new(move |_: ()| {
        form.name.set(tidy(&form.words.get_untracked()));
        form.phone.set(String::new());
        form.tried.set(false);
        form.without.set(true);
    });
    let start_group = Callback::new(move |_: ()| {
        form.group.start(tidy(&form.words.get_untracked()));
    });
    let step = Memo::new(move |_| form.without.get() || form.group.open.get());
    let adding = form.adding;

    let who_missing = Signal::derive(move || {
        (form.tried.get() && !step.get() && form.to.with(Option::is_none))
            .then(|| t(ui.lang.get(), "ln-who-missing", None))
    });
    let results = move || {
        let lang = ui.lang.get();
        let all = form.found.get()?;
        let mut a = FluentArgs::new();
        a.set("name", tidy(&form.words.get()));
        Some(view! {
            <ListCard>
                {all.into_iter().map(|f| {
                    let (name, line) = (f.name.clone(), found_line(lang, &f));
                    view! {
                        <ListRow title=name caption=Signal::stored(line) end=RowEnd::Chevron
                            on_click=Callback::new(move |_| pick_who.run(f.clone())) />
                    }
                }).collect_view()}
                <ListRow title=t(lang, "ln-without", Some(&a)) caption=tr("ln-without-line") end=RowEnd::Chevron on_click=start_without />
                <ListRow title=t(lang, "ln-gr-new", Some(&a)) caption=tr("ln-gr-new-line") end=RowEnd::Chevron on_click=start_group />
            </ListCard>
        })
    };
    let team = move || {
        let lang = ui.lang.get();
        form.to.with(|f| {
            let members = f.as_ref()?.members.as_ref().filter(|m| !m.is_empty())?;
            let who = if phone {
                with_n(lang, "ln-people", members.len() as u32)
            } else {
                names(lang, members)
            };
            let once = t(lang, "ln-once", None);
            Some(view! { <p class="t-caption ln-team">{format!("{who}. {once}")}</p> })
        })
    };

    let line = move |p: Pick| {
        let it = item(&p.item.get_untracked())?;
        let here = Memo::new(move |_| p.item.with(|id| item(id)).map_or(0, |i| i.in_cabinet()));
        // What the database counted is as true as what the page read, whichever is less.
        let most = Memo::new(move |_| p.short.get().map_or(here.get(), |s| s.min(here.get())));
        let words = Signal::derive(move || {
            let key = if p.capped.get() {
                "ln-only-here"
            } else {
                "inv-here"
            };
            with_n(ui.lang.get(), key, most.get())
        });
        let off = Signal::derive(move || {
            let mut a = FluentArgs::new();
            a.set(
                "name",
                p.item.with(|id| item(id)).map_or(String::new(), |i| i.name),
            );
            t(ui.lang.get(), "ln-take-off", Some(&a))
        });
        Some(view! {
            <ItemLine item=it.id name=it.name photo=it.photo thumbs=thumbs line=words strong=p.capped n=p.n from=1
                most=Signal::derive(move || Some(most.get())) capped=p.capped>
                <IconButton icon=Icon::Close label=off
                    on_click=Callback::new(move |_| form.lines.update(|l| l.retain(|x| x.item != p.item))) />
            </ItemLine>
        })
    };
    // A line comes back in its place only when the list itself changes.
    let lines = move || {
        form.lines
            .get()
            .into_iter()
            .map(|p| untrack(|| line(p)))
            .collect_view()
    };
    let all = Signal::derive(move || {
        state.with(|s| match s {
            InventoryState::Ready(inv) => Some(inv.clone()),
            _ => None,
        })
    });
    let none_there = Signal::derive(move || {
        all.with(|inv| {
            inv.as_ref()
                .is_none_or(|inv| inv.items.iter().all(|i| i.in_cabinet() == 0))
        })
    });
    let add = move || {
        let open = Callback::new(move |_| {
            form.add_words.set(String::new());
            adding.set(true);
        });
        view! { <Button label=tr("inv-add") kind=ButtonKind::Secondary disabled=none_there on_click=open /> }
    };
    let picked = Signal::derive(move || form.picked());
    let pick_item = Callback::new(move |id: String| {
        if form.picked().contains(&id) {
            form.lines
                .update(|l| l.retain(|p| p.item.with_untracked(|i| *i != id)));
        } else {
            form.add(id, 1);
        }
    });

    let choosing_for = RwSignal::new(false);
    let reasons = Signal::derive(move || {
        let mut l = vec![(String::new(), t(ui.lang.get(), "ln-for-none", None))];
        let picked = form.purpose.get();
        if let Some(typed) = picked.strip_prefix(OWN) {
            l.push((picked.clone(), typed.to_string()));
        }
        form.purposes
            .with(|p| l.extend(p.iter().map(|p| (p.id.clone(), p.name.clone()))));
        l
    });
    let reason = Signal::derive(move || {
        let v = form.purpose.get();
        let of = |l: &Vec<(String, String)>| l.iter().find(|r| r.0 == v).map(|r| r.1.clone());
        if v.is_empty() {
            String::new()
        } else {
            reasons.with(of).unwrap_or_default()
        }
    });
    let own_reason = OwnChoice {
        offer: Callback::new(move |typed: String| {
            let what = tidy(&typed);
            let plain = crate::screens::search::plain;
            let there = || reasons.with(|l| l.iter().any(|r| plain(&r.1) == plain(&what)));
            if what.is_empty() || what.chars().count() > 200 || there() {
                return None;
            }
            let mut a = FluentArgs::new();
            a.set("what", what);
            Some(t(ui.lang.get(), "ln-for-own", Some(&a)))
        }),
        add: Callback::new(move |typed: String| {
            form.purpose.set(format!("{OWN}{}", tidy(&typed)));
            choosing_for.set(false);
        }),
    };
    let picking_day = RwSignal::new(false);
    let back = Signal::derive(move || {
        let d = form.back_by.get();
        if d.is_empty() {
            return t(ui.lang.get(), "ln-no-date", None);
        }
        capital(&day(ui.lang.get(), &d, &today.get_value()))
    });
    let picking_lent = RwSignal::new(false);
    let lent = Signal::derive(move || {
        let (lang, d) = (ui.lang.get(), form.lent_on.get());
        if d.is_empty() || d == today.get_value() {
            return t(lang, "ln-today", None);
        }
        capital(&day(lang, &d, &today.get_value()))
    });
    let early = Signal::derive(move || form.too_early());
    let note_long = Signal::derive(move || {
        form.note.with(|n| {
            (n.trim().chars().count() > 500).then(|| with_n(ui.lang.get(), "itf-too-long", 500))
        })
    });
    let the_loan = move || {
        view! {
            {team}
            <p class="t-label lg-copy">{tr("ln-items")}</p>
            {lines}
            {add()}
            <div class="field ln-reason">
                <span class="field-label t-label">{tr("ln-for")}</span>
                <div class="menu-anchor menu-anchor-wide">
                    <OpensField label=tr("ln-for") shown=reason on_click=Callback::new(move |_| choosing_for.update(|o| *o = !*o)) />
                    <ChoiceMenu title=tr("ln-for") options=reasons value=form.purpose open=choosing_for
                        phone=Signal::stored(phone) wide=true search=tr("ln-for-search") still=true own=Some(own_reason) />
                </div>
            </div>
            <div class="ln-two">
                <div class="field">
                    <span class="field-label t-label">{tr("ln-lent-day")}</span>
                    <OpensField label=tr("ln-lent-day") shown=lent on_click=Callback::new(move |_| picking_lent.set(true)) />
                </div>
                <div class="field">
                    <span class="field-label t-label">{tr("ln-back-by")}</span>
                    <OpensField label=tr("ln-back-by") shown=back wrong=early on_click=Callback::new(move |_| picking_day.set(true)) />
                    {move || early.get().then(|| view! { <p class="field-note t-caption field-note-error" role="alert">{tr("ln-back-early")}</p> })}
                </div>
            </div>
            <TextField label=tr("ln-note") value=form.note error=note_long autocomplete="off" />
        }
    };

    // Someone without an account.
    let name_missing = Signal::derive(move || {
        let lang = ui.lang.get();
        form.name.with(|n| match n.trim().chars().count() {
            0 if form.tried.get() => Some(t(lang, "ln-name-missing", None)),
            0..=120 => None,
            _ => Some(with_n(lang, "itf-too-long", 120)),
        })
    });
    let phone_long = Signal::derive(move || {
        let long = form.phone.with(|n| n.trim().chars().count() > 40);
        long.then(|| with_n(ui.lang.get(), "itf-too-long", 40))
    });
    let go_on = Callback::new(move |_: ()| {
        form.tried.set(true);
        if name_missing.with_untracked(Option::is_some)
            || phone_long.with_untracked(Option::is_some)
        {
            return;
        }
        let phone = tidy(&form.phone.get_untracked());
        pick_who.run(Found {
            name: tidy(&form.name.get_untracked()),
            phone: Some(phone).filter(|p| !p.is_empty()),
            ..Default::default()
        });
        form.tried.set(false);
        form.without.set(false);
    });
    let group_done = Callback::new(move |_: ()| {
        if !form.group.ready() {
            return;
        }
        pick_who.run(Found {
            name: tidy(&form.group.name.get_untracked()),
            members: Some(form.group.members()),
            ..Default::default()
        });
        form.group.open.set(false);
    });
    let without = move || {
        let later = move || {
            let lang = ui.lang.get();
            let first = first_name(&form.name.get());
            if first.is_empty() {
                return t(lang, "ln-later-they", None);
            }
            let mut a = FluentArgs::new();
            a.set("name", first);
            t(lang, "ln-later", Some(&a))
        };
        view! {
            <TextField label=tr("ln-name") value=form.name error=name_missing autocomplete="off" />
            <TextField label=tr("ln-phone") value=form.phone error=phone_long kind="tel" inputmode="tel" autocomplete="off" />
            <p class="t-caption">{later}</p>
        }
    };

    let body = view! {
        {move || form.failed.get().map(|c| wrong(with_code(ui.lang.get(), "ln-not-lent", &c)))}
        {move || if form.without.get() {
            without().into_any()
        } else if form.group.open.get() {
            view! { <GroupFields form=form.group /> }.into_any()
        } else if adding.get() {
            view! { <AddItems items=all words=form.add_words picked=picked on_pick=pick_item phone=phone thumbs=thumbs /> }.into_any()
        } else {
            view! {
                <TextField label=tr("ln-to") value=form.words error=who_missing autocomplete="off" />
                {move || if choosing.get() { results.into_any() } else { the_loan().into_any() }}
            }
            .into_any()
        }}
    }
    .into_any();
    // Never lent in the future, never back before it was lent.
    let lent_within = Signal::derive(move || (String::new(), today.get_value()));
    let back_within = Signal::derive(move || {
        let from = form.lent_on.get();
        let from = if from.is_empty() {
            today.get_value()
        } else {
            from
        };
        (from, String::new())
    });
    let title = Signal::derive(move || {
        let key = if form.group.open.get() {
            "ln-gr-title"
        } else if adding.get() {
            "ln-add-items"
        } else if form.without.get() && !phone {
            "ln-without-title"
        } else {
            "inv-lend"
        };
        t(ui.lang.get(), key, None)
    });
    let step_back = Callback::new(move |_: ()| {
        if form.without.get_untracked() {
            form.tried.set(false);
            form.without.set(false);
        } else if form.group.open.get_untracked() {
            form.group.open.set(false);
        } else if adding.get_untracked() {
            adding.set(false);
        } else {
            form.open.set(false);
        }
    });
    let lend = Callback::new(move |_: ()| {
        form.tried.set(true);
        if form.to.with_untracked(Option::is_some)
            && note_long.with_untracked(Option::is_none)
            && !early.get_untracked()
        {
            on_lend.run(());
        }
    });
    let main = move || {
        if step.get() {
            let next = if form.without.get() {
                go_on
            } else {
                group_done
            };
            return view! { <Button label=tr("ln-continue") on_click=next /> }.into_any();
        }
        if adding.get() {
            let done = Callback::new(move |_| adding.set(false));
            return view! { <Button label=tr("close-done") on_click=done /> }.into_any();
        }
        let word = Signal::derive(move || match form.total() {
            0 => t(ui.lang.get(), "inv-lend", None),
            n => with_n(ui.lang.get(), "ln-lend-n", n),
        });
        view! {
            <Button label=word busy=form.busy disabled=Signal::derive(move || offline.get() || form.total() == 0) on_click=lend />
        }
        .into_any()
    };
    let actions = ViewFn::from(move || {
        let key = if step.get() { "ln-back" } else { "give-cancel" };
        view! {
            // What is ticked is in the loan already: there is only Done.
            {move || (!adding.get()).then(|| view! { <Button label=tr(key) kind=ButtonKind::Quiet on_click=step_back /> })}
            {main}
        }
    });
    let foot = ViewFn::from(move || {
        // On a phone the results have the page to themselves.
        (step.get() || adding.get() || !choosing.get())
            .then(|| view! { <div class="lg-foot lg-foot-wide">{main}</div> })
    });
    view! {
        {form_page(phone, form.open, title, step_back, body, actions, foot)}
        <DaySheet open=picking_lent day=form.lent_on today=today.get_value() within=lent_within none="ln-today" />
        <DaySheet open=picking_day day=form.back_by today=today.get_value() within=back_within none="ln-no-date" />
    }
}

/// Debug pages: `#le-*`, with Figma's samples, over the inventory.
#[cfg(debug_assertions)]
#[component]
pub fn LendPreview(state: String) -> impl IntoView {
    use super::logistics_inventory::InventoryPreview;
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    if state == "lent" {
        return view! { <InventoryPreview state="justlent".into() /> }.into_any();
    }
    let form = LendForm::new();
    form.purposes.set(vec![Purpose {
        id: "h".into(),
        name: "Hack It 2027".into(),
    }]);
    let person = matches!(
        state.as_str(),
        "person" | "nobody" | "for" | "day" | "lentday"
    );
    let to = match state.as_str() {
        "nobody" => None,
        _ if person => Some(sample::rami(lang)),
        _ => Some(sample::volt(lang)),
    };
    form.start(None, to);
    form.add("MCU-001".into(), if state == "more" { 14 } else { 2 });
    if !person && state != "more" && state != "who" {
        form.add("MOT-003".into(), 4);
    }
    form.purpose.set("h".into());
    form.back_by.set("2027-01-23".into());
    match state.as_str() {
        "who" => {
            form.words.set("Ily".into());
            form.to.set(None);
            form.found.set(Some(sample::found(lang)));
        }
        "noaccount" => {
            form.name.set(sample::ilyes(lang));
            form.phone.set("0555 12 34 56".into());
            form.without.set(true);
        }
        "group" | "groupadd" | "groupphone" | "groupnoname" => {
            sample::fill_group(lang, form.group);
            if state == "groupphone" {
                sample::lead_alone(lang, form.group);
            }
            if state == "groupadd" {
                form.group.mates.update(|l| l.truncate(1));
                form.group.add_words.set(sample::sam(lang));
                form.group.add_found.set(Some(sample::sams(lang)));
            }
            if state == "groupnoname" {
                form.group.name.set(String::new());
                form.group.tried.set(true);
            }
        }
        "noname" => {
            form.without.set(true);
            form.tried.set(true);
        }
        "nobody" => form.tried.set(true),
        "lenton" => form.lent_on.set("2026-12-02".into()),
        "early" => {
            form.lent_on.set("2026-12-02".into());
            form.back_by.set("2026-12-01".into());
        }
        "add" | "addwrong" | "addnothing" => {
            form.adding.set(true);
            form.add_words.set(
                match state.as_str() {
                    "addwrong" => "ardiuno",
                    "addnothing" => "raspberry",
                    _ => "",
                }
                .into(),
            );
        }
        "saving" => form.busy.set(true),
        "notsaved" => form.failed.set(Some("D-500".into())),
        _ => {}
    }
    let inv = StoredValue::new(sample::inventory(lang, "full"));
    let thumbs = sample::thumbs();
    let pc = crate::screens::shell::use_pc();
    let nothing = Callback::new(|_: ()| ());
    let one = move |phone: bool| {
        view! {
            <LendView form=form state=Signal::stored(InventoryState::Ready(inv.get_value())) phone=phone
                offline=Signal::stored(false) today="2026-12-09" thumbs=thumbs on_lend=nothing />
        }
    };
    // The menus and the days open like a press would.
    if matches!(state.as_str(), "for" | "day" | "lentday") {
        let of = match state.as_str() {
            "for" => ".ln-reason button",
            "lentday" => ".ln-two > .field:first-child button",
            _ => ".ln-two > .field:last-child button",
        };
        crate::screens::logistics_sample::press_soon(of);
    }
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{one(true)}</div> }>
            <InventoryPreview state="full".into() />
            {one(false)}
        </Show>
    }
    .into_any()
}
