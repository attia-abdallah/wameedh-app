//! P9.07 A borrower (section 337:38675, phone 336:40431): everything they hold, a loan to a
//! card, what they gave back, the receipt to sign (337:37895), and Link to an account for
//! someone who had none (1023:74472).

use crate::screens::ticket_form::Started;
use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::loans::{Borrower, Found, Loan};
use wameedh_supa::notify::{Draft, Piece};
use wameedh_supa::people::FoundPerson;

use super::logistics_lend::{form_page, with_code, wrong};
use super::logistics_loans::{avatar, lent_by};
use super::logistics_notice::{NoticeLine, Said};
use super::logistics_photo::ItemPhoto;
use super::logistics_words::{
    back_by, borrower_line, by, capital, day, days_late, first, found_line, given_back, inside,
    item_name, of, out, sentences, since,
};
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SkeletonCard, SkeletonRow, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::pdf;
use crate::screens::media::Thumbs;
use crate::screens::unlock::first_name;
use crate::shared::load::{Load, load_error};
use crate::shared::names::PersonName;

pub type BorrowerState = Load<Borrower>;

/// "Hack It 2027", its items with their photos, since when. `line` says the rest.
#[component]
pub(crate) fn LoanCard(
    loan: Loan,
    thumbs: Thumbs,
    line: String,
    /// Opens an item; None and its name is only a name.
    #[prop(optional_no_strip)]
    on_item: Option<Callback<String>>,
    /// What each item can have done to it, by its id and name.
    #[prop(optional, into)]
    each: Option<Callback<(String, String), AnyView>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    // Lent for nothing said: the items are its title already.
    let title = loan.purpose.clone().map(|p| {
        view! { <h2 class="t-body-strong lg-own">{p}</h2> }
    });
    let items = loan
        .items
        .into_iter()
        .map(|i| {
            let act = each.map(|f| f.run((i.item.clone(), i.name.clone())));
            view! {
                <li class="ln-item">
                    <span class="ln-item-photo">
                        {i.photo.clone().map(|p| view! { <ItemPhoto item=i.item.clone() photo=p thumbs=thumbs class="ln-photo" /> })}
                    </span>
                    <span class="t-body ln-item-name">{item_name(i.name, &i.item, on_item)}</span>
                    <span class="t-body">{i.n}</span>
                    {act}
                </li>
            }
        })
        .collect_view();
    let note = loan
        .note
        .map(|n| view! { <p class="t-caption lg-own">{n}</p> });
    view! {
        <section class="ln-card">
            <div class="ln-card-head">
                <div class="ln-card-words">
                    {title}
                    <p class="t-caption">{line}</p>
                    {note}
                </div>
                {children.map(|c| c())}
            </div>
            <ul class="ln-items">{items}</ul>
        </section>
    }
}

/// Link to an account: who it is, then the word that it can't be taken back.
#[derive(Clone, Copy)]
pub struct LinkForm {
    pub open: RwSignal<bool>,
    pub words: RwSignal<String>,
    /// None until an answer is here.
    pub found: RwSignal<Option<Vec<Found>>>,
    pub to: RwSignal<Option<Found>>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl LinkForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            words: RwSignal::new(String::new()),
            found: RwSignal::new(None),
            to: RwSignal::new(None),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn start(&self) {
        self.words.set(String::new());
        self.found.set(None);
        self.to.set(None);
        self.busy.set(false);
        self.failed.set(None);
        self.open.set(true);
    }
}

impl Default for LinkForm {
    fn default() -> Self {
        Self::new()
    }
}

#[component]
pub fn LinkView(
    form: LinkForm,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_link: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    Effect::new(move |_| {
        let words = form.words.get();
        if form
            .to
            .with_untracked(|f| f.as_ref().is_some_and(|f| f.name != words))
        {
            form.to.set(None);
        }
    });
    let results = move || {
        let lang = ui.lang.get();
        let all: Vec<Found> = form
            .found
            .get()?
            .into_iter()
            .filter(|f| f.person.is_some())
            .collect();
        if form.to.with(Option::is_some) || form.words.with(|w| w.trim().is_empty()) {
            return None;
        }
        if all.is_empty() {
            let mut a = FluentArgs::new();
            a.set("q", form.words.get().trim().to_string());
            let words = t(lang, "ln-link-nobody", Some(&a));
            return Some(view! { <p class="t-caption" role="status">{words}</p> }.into_any());
        }
        let rows = all
            .into_iter()
            .map(|f| {
                let (name, line) = (f.name.clone(), found_line(lang, &f));
                let pick = Callback::new(move |_: ()| {
                    form.words.set(f.name.clone());
                    form.to.set(Some(f.clone()));
                });
                view! { <ListRow title=name caption=Signal::stored(line) end=RowEnd::Chevron on_click=pick /> }
            })
            .collect_view();
        Some(view! { <ListCard>{rows}</ListCard> }.into_any())
    };
    let what = move || {
        let f = form.to.get()?;
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("of", of(lang, &f.name));
        a.set("who", f.name);
        Some(view! { <p class="t-caption ln-says">{t(lang, "ln-link-body", Some(&a))}</p> })
    };
    let body = view! {
        {move || form.failed.get().map(|c| wrong(with_code(ui.lang.get(), "ln-not-saved", &c)))}
        <TextField label=tr("ln-link-find") value=form.words autocomplete="off" />
        {results}
        {what}
    }
    .into_any();
    let close = Callback::new(move |_: ()| form.open.set(false));
    let main = move || {
        form.to.with(Option::is_some).then(|| {
            view! { <Button label=tr("ln-link-go") busy=form.busy disabled=offline on_click=on_link /> }
        })
    };
    let actions = ViewFn::from(move || {
        view! {
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=close />
            {main}
        }
    });
    let foot = ViewFn::from(move || {
        form.to
            .with(Option::is_some)
            .then(|| view! { <div class="lg-foot lg-foot-wide">{main}</div> })
    });
    form_page(phone, form.open, tr("ln-link"), close, body, actions, foot)
}

/// What a receipt says of one loan (1200:211838).
fn receipt_of(lang: Lang, b: &Borrower, l: &Loan, today: &str) -> pdf::Receipt {
    // It is kept for longer than the year it is written in.
    let on = |iso: &str| {
        Day::parse(iso).map_or(String::new(), |d| {
            capital(&first(lang, d, d.format_with_weekday(lang)))
        })
    };
    // "9 December 2026".
    let long = |d: Day| {
        let n = match (lang, d.day) {
            (Lang::Fr, 1) => "1er".to_string(),
            (_, n) => n.to_string(),
        };
        format!("{n} {}", d.month_year(lang))
    };
    let fact = |key: &str, value: Option<String>| Some((t(lang, key, None), value?));
    let lender = l.lent_by.as_deref().map(first_name);
    let bare = |s: String| s.replace(['\u{2068}', '\u{2069}', '\u{2066}'], "");
    pdf::Receipt {
        title: t(lang, "ln-r-title", None),
        line: Day::parse(today).map_or(String::new(), long),
        who: b.name.clone(),
        names: bare(super::logistics_words::names(lang, &b.members)),
        facts: [
            fact("ln-for", l.purpose.clone()),
            fact("ln-lent-day", Some(on(&l.since))),
            fact("ln-back-by", l.back_by.as_deref().map(on)),
            fact("ln-r-by", lender),
        ]
        .into_iter()
        .flatten()
        .collect(),
        heads: ["inv-code", "ln-r-item", "it-how-many"].map(|k| t(lang, k, None)),
        items: l
            .items
            .iter()
            .map(|i| (i.code.clone(), i.name.clone(), i.n))
            .collect(),
        signed: t(lang, "ln-r-signed", None),
        rtl: lang == Lang::Ar,
    }
}

/// What a page says, for someone who can't see the picture.
fn read_out(r: &pdf::Receipt) -> String {
    let facts = r.facts.iter().map(|(a, b)| format!("{a}: {b}"));
    let items = r.items.iter().map(|(_, name, n)| format!("{name}, {n}"));
    std::iter::once(format!("{}: {}", r.title, r.who))
        .chain(facts)
        .chain(items)
        .collect::<Vec<_>>()
        .sentences()
}

/// The pages drawn: the pictures themselves, and an address for each to show it.
type Drawn = (Vec<Vec<u8>>, Vec<String>);

/// The receipt: the PDF's own pages, a loan to a page.
#[component]
fn ReceiptSheet(
    open: RwSignal<bool>,
    borrower: Signal<Option<Borrower>>,
    today: StoredValue<String>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let failed = RwSignal::new(false);
    let drawn = RwSignal::new(None::<Drawn>);
    let turn = StoredValue::new(0u32);
    let drop_drawn = move || {
        if let Some(Some((_, urls))) = drawn.try_update(Option::take) {
            for u in urls {
                let _ = web_sys::Url::revoke_object_url(&u);
            }
        }
    };
    on_cleanup(drop_drawn);
    Effect::new(move |_| {
        let Some(d) = dialog.get() else { return };
        match (open.get(), d.open()) {
            (true, false) => {
                let _ = d.show_modal();
            }
            (false, true) => d.close(),
            _ => {}
        }
    });
    let all = Memo::new(move |_| {
        if !open.get() {
            return vec![];
        }
        let lang = ui.lang.get();
        borrower.with(|b| {
            b.as_ref().map_or(vec![], |b| {
                let of = |l| receipt_of(lang, b, l, &today.get_value());
                b.loans.iter().map(of).collect::<Vec<_>>()
            })
        })
    });
    Effect::new(move |_| {
        let all = all.get();
        turn.update_value(|n| *n += 1);
        let mine = turn.get_value();
        drop_drawn();
        failed.set(false);
        if all.is_empty() {
            return;
        }
        leptos::task::spawn_local(async move {
            let pages = pdf::receipt_pages(&all).await;
            // Closed, or in another language since.
            if turn.try_get_value() != Some(mine) {
                return;
            }
            let shown = pages.and_then(|p| {
                let urls: Option<Vec<_>> = p
                    .iter()
                    .map(|b| crate::screens::public_profile::bytes_url(b))
                    .collect();
                Some((p, urls?))
            });
            failed.set(shown.is_none());
            drawn.set(shown);
        });
    });
    let pages = move || {
        let said = all.with(|l| l.iter().map(read_out).collect::<Vec<_>>());
        drawn.with(|d| {
            let Some((_, urls)) = d else {
                return (!failed.get()).then(|| {
                    view! { <div class="ln-receipt ln-receipt-waits" aria-busy="true"></div> }
                        .into_any()
                });
            };
            // A loan over two pages is read out on the first.
            let one = |(i, u): (usize, &String)| {
                let alt = said.get(i).cloned().unwrap_or_default();
                view! { <img class="ln-receipt" src=u.clone() alt=alt /> }
            };
            Some(urls.iter().enumerate().map(one).collect_view().into_any())
        })
    };
    let save = Callback::new(move |_: ()| {
        use crate::screens::{media_export, people};
        let lang = ui.lang.get_untracked();
        let made = drawn.with_untracked(|d| {
            let (pages, _) = d.as_ref()?;
            media_export::made(&pdf::receipts(pages), "application/pdf")
        });
        let name =
            borrower.with_untracked(|b| b.as_ref().map_or(String::new(), |b| b.name.clone()));
        failed.set(made.is_none());
        if let Some(b) = made {
            let title = t(lang, "ln-r-title", None);
            people::save_blob(&b, &format!("{title}, {name}.pdf"));
        }
    });
    let print = Callback::new(move |_: ()| {
        if let Some(w) = web_sys::window() {
            let _ = w.print();
        }
    });
    let waits = Signal::derive(move || drawn.with(Option::is_none));
    view! {
        <dialog class="ln-receipts" aria-label=tr("ln-r-title") node_ref=dialog on:close=move |_| open.set(false)>
            {move || open.get().then(|| view! {
                <div class="ln-pages">{pages}</div>
                {move || failed.get().then(|| wrong(with_code(ui.lang.get(), "ln-r-failed", "F-500")))}
                <div class="ln-receipt-actions">
                    <Button label=tr("ln-close") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                    // A phone hands the PDF to whatever prints.
                    {(!phone).then(|| view! { <Button label=tr("ln-print") kind=ButtonKind::Secondary disabled=waits on_click=print /> })}
                    <Button label=tr("ln-download") disabled=waits on_click=save />
                </div>
            })}
        </dialog>
    }
}

/// The ticket about a late loan before anyone changes it, to everyone of it with an account.
pub fn late_ticket(lang: Lang, b: &Borrower, loan: &Loan, today: &str) -> Started {
    let person = |id: &Option<String>, name: &str| {
        id.clone().map(|id| FoundPerson {
            id,
            name: name.to_string(),
            ..FoundPerson::default()
        })
    };
    let alone = person(&b.person, &b.name);
    let members = b.members.iter().filter_map(|m| person(&m.person, &m.name));
    Started {
        people: alone.into_iter().chain(members).collect(),
        title: t(lang, "ln-ticket-title", None),
        said: t(lang, "ln-ticket-text", Some(&late_words(lang, loan, today))),
        ..Started::default()
    }
}

/// What a late loan is of, and the day it was due.
fn late_words(lang: Lang, loan: &Loan, today: &str) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    a.set("items", inside(lang, out(lang, &loan.items)));
    let due = loan.back_by.as_deref();
    a.set("day", due.map(|d| day(lang, d, today)).unwrap_or_default());
    a
}

/// What a reminder says before anyone changes it.
pub fn reminder_words(lang: Lang, loan: &Loan, today: &str) -> Draft {
    let a = late_words(lang, loan, today);
    Draft {
        tone: "note".into(),
        title: t(lang, "ln-reminder-title", None),
        body: vec![Piece {
            t: t(lang, "ln-reminder-text", Some(&a)),
            ..Piece::default()
        }],
        by_email: true,
    }
}

#[derive(Clone, Copy)]
pub struct BorrowerActions {
    /// Take back, with the loan's id, and the item's when it is only that one.
    pub take_back: Callback<(String, Option<String>)>,
    /// An item's page.
    pub item: Callback<String>,
    /// Lend to them again.
    pub lend: Callback<Found>,
    pub link: Callback<()>,
    /// Edit the group.
    pub group: Callback<()>,
    /// Write a reminder about a late loan.
    pub remind: Callback<Loan>,
    /// And, when that wasn't enough, open a ticket about it (R141).
    pub ticket: Callback<Started>,
    pub undo: Callback<u32>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

#[component]
pub fn BorrowerScreen(
    #[prop(into)] state: Signal<BorrowerState>,
    /// May lend and take back.
    #[prop(into)]
    edits: Signal<bool>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    said: Signal<Said>,
    thumbs: Thumbs,
    #[prop(into)] today: String,
    receipt: RwSignal<bool>,
    actions: BorrowerActions,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    let there = Signal::derive(move || match state.get() {
        Load::Ready(b) => Some(b),
        _ => None,
    });
    let holds = Memo::new(move |_| there.with(|b| b.as_ref().is_some_and(|b| !b.loans.is_empty())));
    let lend_to = Callback::new(move |_: ()| {
        let Some(b) = there.get_untracked() else {
            return;
        };
        actions.lend.run(Found {
            // Whoever they are, the loan goes to the same page.
            borrower: Some(b.id),
            name: b.name,
            phone: b.phone,
            members: b.grouped.then_some(b.members),
            ..Default::default()
        });
    });
    let lend = move || {
        edits
            .get()
            .then(|| view! { <Button label=tr("inv-lend") disabled=offline on_click=lend_to /> })
    };
    let paper = move || {
        let (key, kind) = if phone {
            ("ln-receipt", ButtonKind::Secondary)
        } else {
            ("ln-receipt-pdf", ButtonKind::Quiet)
        };
        holds.get().then(|| {
            view! { <Button label=tr(key) kind=kind on_click=Callback::new(move |_| receipt.set(true)) /> }
        })
    };
    let head = move |b: &Borrower| {
        let lang = ui.lang.get();
        let words = view! {
            <div class="ln-head-words">
                <h1 class="t-large-title lg-own"><PersonName id=b.person.clone() name=b.name.clone() /></h1>
                <p class="t-body lg-copy">{borrower_line(lang, b)}</p>
            </div>
        };
        // A person without an account gets one; a group written here changes here.
        let change = match (b.account || b.fixed, b.grouped) {
            (true, _) => None,
            (_, true) => Some(("ln-gr-edit", actions.group)),
            _ => Some(("ln-link", actions.link)),
        };
        let link = change.filter(|_| edits.get()).map(|(key, go)| {
            view! {
                <div class="lg-actions">
                    <Button label=tr(key) kind=ButtonKind::Secondary disabled=offline on_click=go />
                </div>
            }
        });
        view! {
            <header class="ln-head">{avatar(&b.name)}{words}{(!phone).then(|| view! { {paper}{lend} })}</header>
            {link}
        }
    };
    // Only someone with an account has an Inbox.
    let reaches = Memo::new(move |_| {
        there.with(|b| {
            b.as_ref()
                .is_some_and(|b| b.account || b.members.iter().any(|m| m.person.is_some()))
        })
    });
    let card = move |l: Loan| {
        let whole = StoredValue::new(l.clone());
        let lang = ui.lang.get();
        let stored = today;
        let today = today.get_value();
        let late = days_late(&l, &today) > 0;
        let lender = (!phone).then(|| lent_by(lang, &l)).flatten();
        let line = sentences(
            std::iter::once(since(lang, &l, &today))
                .chain(back_by(lang, &l, &today))
                .chain(lender),
        );
        let id = StoredValue::new(l.id.clone());
        // One item alone has the loan's own button.
        let several = l.items.len() > 1;
        let each = Callback::new(move |(item, name): (String, String)| {
            let item = StoredValue::new(item);
            let label = Signal::derive(move || {
                let mut a = FluentArgs::new();
                a.set("name", name.clone());
                t(ui.lang.get(), "ln-take-back-item", Some(&a))
            });
            (move || (several && edits.get()).then(|| view! {
                <button type="button" class="btn btn-quiet t-label ln-item-back" aria-label=label disabled=offline
                    on:click=move |_| actions.take_back.run((id.get_value(), Some(item.get_value())))>{tr("ln-take-back")}</button>
            })).into_any()
        });
        view! {
            <LoanCard loan=l thumbs=thumbs line=line on_item=Some(actions.item) each=each>
                {move || edits.get().then(|| view! {
                    <Button label=tr("ln-take-back") kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |_| actions.take_back.run((id.get_value(), None))) />
                })}
            </LoanCard>
            {move || (late && edits.get() && reaches.get()).then(|| view! {
                <div class="lg-actions">
                    <Button label=tr("ln-reminder") kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |_| actions.remind.run(whole.get_value())) />
                    <Button label=tr("ln-ticket") kind=ButtonKind::Quiet disabled=offline
                        on_click=Callback::new(move |_| {
                            if let Some(b) = there.get_untracked() {
                                let lang = ui.lang.get_untracked();
                                actions.ticket.run(late_ticket(lang, &b, &whole.get_value(), &stored.get_value()));
                            }
                        }) />
                </div>
            })}
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        let b = match state.get() {
            Load::Loading => {
                return view! {
                    <div class="lg-loading" aria-busy="true"><SkeletonRow /><SkeletonCard /><SkeletonRow /><SkeletonRow /></div>
                }
                .into_any();
            }
            Load::Error(code) => {
                return load_error(
                    lang,
                    "ln-borrower-error",
                    super::logistics_inventory::one_piece(&code),
                    actions.on_retry,
                );
            }
            Load::Ready(b) => b,
        };
        let top = head(&b);
        let back = given_back(lang, &b, &today.get_value());
        let nothing = b.loans.is_empty();
        view! {
            {top}
            {b.loans.into_iter().map(card).collect_view()}
            {nothing.then(|| view! { <p class="t-body lg-copy">{t(lang, "ln-nothing-held", None)}</p> })}
            {(!back.is_empty()).then(|| view! {
                <h2 class="t-label lg-copy">{t(lang, "ln-given-back", None)}</h2>
                <ListCard>
                    {back.into_iter().map(|(title, line)| if phone {
                        view! {
                            <div class="row"><span class="row-text">
                                <span class="row-title t-body">{title.view(lang, Some(actions.item))}</span><span class="row-caption t-caption">{line.view(lang, Some(actions.item))}</span>
                            </span></div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="row">
                                <span class="row-text t-body lg-own">{title.view(lang, Some(actions.item))}</span><span class="row-value t-body lg-own">{line.view(lang, Some(actions.item))}</span>
                            </div>
                        }.into_any()
                    }).collect_view()}
                </ListCard>
            })}
        }
        .into_any()
    };
    let on_top = view! { <nav class="lg-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=actions.on_back /></nav> };
    view! {
        <div class="lg ln-borrower" class:lg-phone=phone class:lg-full=phone>
            <div class="lg-main">
                {on_top}
                <NoticeLine said=said on_undo=actions.undo />
                {body}
            </div>
            {phone.then_some(move || (holds.get() || (edits.get() && there.with(Option::is_some)))
                .then(|| view! { <div class="lg-foot">{paper}{lend}</div> }))}
        </div>
        <ReceiptSheet open=receipt borrower=there today=today phone=phone />
    }
}

/// "Since Mon 7 Dec. Back by Sat 23 Jan. From Ayoub", to the one who has it (P9.09).
pub(crate) fn my_line(lang: Lang, l: &Loan, today: &str) -> String {
    sentences(
        std::iter::once(since(lang, l, today))
            .chain(back_by(lang, l, today))
            .chain(by(lang, "ln-from", l)),
    )
}

/// Debug pages: `#bo-*`, with Figma's samples (P9.07).
#[cfg(debug_assertions)]
#[component]
pub fn BorrowerPreview(state: String) -> impl IntoView {
    use super::logistics_group::{GroupEdit, GroupForm};
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let which = match state.as_str() {
        "person" | "view" | "back" | "remind" | "reminded" => "person",
        "noaccount" | "link" | "linked" | "linknobody" | "notlinked" => "noaccount",
        "group" | "editgroup" | "notgrouped" => "group",
        "groupphone" => "groupphone",
        _ => "team",
    };
    let mut b = sample::borrower(lang, which);
    if state == "back" {
        b.loans.clear();
    }
    let late = StoredValue::new((state == "remind").then(|| b.loans[0].clone()));
    let said = Signal::stored((state == "reminded").then(|| {
        let who = b.name.clone();
        (super::logistics_notice::Notice::Reminded { who }, None)
    }));
    let st = StoredValue::new(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-500".into()),
        _ => Load::Ready(b),
    });
    let link = LinkForm::new();
    if state.starts_with("link") || state == "notlinked" {
        link.start();
        link.words.set("Ily".into());
        let mut all = sample::found(lang);
        if state == "linknobody" {
            all.clear();
        }
        link.found.set(Some(all.clone()));
        if matches!(state.as_str(), "linked" | "notlinked") {
            link.words.set(all[0].name.clone());
            link.to.set(Some(all[0].clone()));
        }
        if state == "notlinked" {
            link.failed.set(Some("D-500".into()));
        }
    }
    let linking = link.open.get_untracked();
    let group = GroupForm::new();
    if matches!(state.as_str(), "editgroup" | "notgrouped") {
        sample::fill_group(lang, group);
        if state == "notgrouped" {
            group.failed.set(Some("D-500".into()));
        }
    }
    let grouping = group.open.get_untracked();
    let edits = state != "view";
    let receipt = RwSignal::new(state == "receipt");
    let thumbs = sample::thumbs();
    let nothing = Callback::new(|_: ()| ());
    let with = Callback::new(|_: String| ());
    let actions = BorrowerActions {
        take_back: Callback::new(|_| ()),
        item: with,
        lend: Callback::new(|_| ()),
        link: nothing,
        group: nothing,
        remind: Callback::new(|_| ()),
        ticket: Callback::new(|_| ()),
        undo: Callback::new(|_| ()),
        on_retry: nothing,
        on_back: nothing,
    };
    let screen = move |phone: bool| {
        if phone && linking {
            return view! { <LinkView form=link phone=true offline=Signal::stored(false) on_link=nothing /> }.into_any();
        }
        if phone && grouping {
            return view! { <GroupEdit form=group phone=true offline=Signal::stored(false) on_save=nothing /> }.into_any();
        }
        view! {
            <BorrowerScreen state=Signal::stored(st.get_value()) edits=Signal::stored(edits) phone=phone
                offline=Signal::stored(false) said=said thumbs=thumbs today="2026-12-09" receipt=receipt actions=actions />
            {late.get_value().map(|l| {
                let draft = reminder_words(lang, &l, "2026-12-09");
                view! {
                    <super::notify::SendNotification to=l.name.clone() count=Signal::stored(1u32)
                        state=Signal::stored(super::notify::NotifyState::Editing) phone=false on_send=Callback::new(|_| ())
                        dialog=RwSignal::new(true) initial=draft on_back=Callback::new(|_| ()) />
                }
            })}
            {(!phone).then(|| view! {
                <LinkView form=link phone=false offline=Signal::stored(false) on_link=nothing />
                <GroupEdit form=group phone=false offline=Signal::stored(false) on_save=nothing />
            })}
        }
        .into_any()
    };
    sample::full(screen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::loans::Member;

    #[test]
    fn a_reminder_says_what_and_since_when() {
        let loan: Loan = serde_json::from_value(serde_json::json!({
            "id": "l", "borrower": "b", "name": "Karim Bouzid", "since": "2026-11-15", "back_by": "2026-11-30",
            "items": [{ "item": "a", "name": "Ultrasonic sensor", "n": 2 }, { "item": "b", "name": "Arduino Uno", "n": 1 }]
        }))
        .unwrap();
        // The Arabic list goes from the right, whatever its first name is written in.
        assert!(
            reminder_words(Lang::Ar, &loan, "2026-12-09").body[0]
                .t
                .contains('\u{200F}')
        );
        let d = reminder_words(Lang::En, &loan, "2026-12-09");
        assert_eq!(d.title, "What the club lent you is due back");
        assert_eq!(
            d.body[0].t.replace(['\u{2068}', '\u{2069}'], ""),
            "Ultrasonic sensor 2, Arduino Uno 1. It was due back Mon 30 Nov. If you need more time, tell us."
        );
    }

    #[test]
    fn a_receipt_says_who_what_and_until_when() {
        let b = Borrower {
            name: "Team Volt".into(),
            grouped: true,
            members: ["Yasmine Kaci", "Karim Bouzid"]
                .map(|n| wameedh_supa::loans::Member {
                    name: n.into(),
                    ..Default::default()
                })
                .to_vec(),
            ..Default::default()
        };
        let l = Loan {
            purpose: Some("Hack It 2027".into()),
            since: "2026-12-07".into(),
            back_by: Some("2027-01-23".into()),
            lent_by: Some("Ayoub Bensalem".into()),
            items: vec![wameedh_supa::loans::Out {
                name: "Arduino Uno".into(),
                n: 2,
                ..Default::default()
            }],
            ..Default::default()
        };
        let r = receipt_of(Lang::En, &b, &l, "2026-12-09");
        assert_eq!(
            (&*r.who, &*r.names),
            ("Team Volt", "Yasmine Kaci, Karim Bouzid")
        );
        let facts: Vec<&str> = r.facts.iter().map(|f| f.1.as_str()).collect();
        assert_eq!(
            facts,
            ["Hack It 2027", "Mon 7 Dec 2026", "Sat 23 Jan 2027", "Ayoub"]
        );
        assert_eq!(r.line, "9 December 2026");
        assert!(read_out(&r).ends_with("Arduino Uno, 2"));
        let l = Loan {
            purpose: None,
            back_by: None,
            ..l
        };
        let r = receipt_of(Lang::En, &b, &l, "2026-12-09");
        assert_eq!(r.facts.len(), 2, "what isn't said isn't there");
        assert_eq!(r.items, [(String::new(), "Arduino Uno".to_string(), 2)]);
    }

    #[test]
    fn a_late_loans_ticket_goes_to_whoever_has_an_account() {
        let loan = Loan {
            back_by: Some("2026-11-30".into()),
            ..Loan::default()
        };
        let member = |person: Option<&str>, name: &str| Member {
            person: person.map(Into::into),
            name: name.into(),
            ..Member::default()
        };
        let team = Borrower {
            grouped: true,
            members: vec![member(None, "Samir"), member(Some("p2"), "Lina")],
            ..Borrower::default()
        };
        let to = |b: &Borrower| {
            late_ticket(Lang::En, b, &loan, "2026-12-09")
                .people
                .into_iter()
                .map(|p| p.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(to(&team), ["p2"]);
        let one = Borrower {
            account: true,
            person: Some("p1".into()),
            name: "Karim".into(),
            ..Borrower::default()
        };
        assert_eq!(to(&one), ["p1"]);
        let t = late_ticket(Lang::En, &one, &loan, "2026-12-09");
        assert!(t.day.is_empty() && !t.title.is_empty() && t.said.contains("30 Nov"));
    }
}
