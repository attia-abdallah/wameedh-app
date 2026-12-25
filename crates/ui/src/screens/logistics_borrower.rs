//! P9.07 A borrower (section 337:38675, phone 336:40431): everything they hold, a loan to a
//! card, what they gave back, the receipt to sign (337:37895), and Link to an account for
//! someone who had none (1023:74472).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::loans::{Borrower, Found, Loan};

use super::logistics_lend::{form_page, with_code, wrong};
use super::logistics_loans::{avatar, lent_by};
use super::logistics_notice::{NoticeLine, Said};
use super::logistics_photo::ItemPhoto;
use super::logistics_words::{
    back_by, borrower_line, by, day, days_late, found_line, given_back, of, sentences, since,
};
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SkeletonCard, SkeletonRow, TextField,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::pdf;
use crate::screens::media::Thumbs;
use crate::shared::load::{Load, load_error};

pub type BorrowerState = Load<Borrower>;

/// "Hack It 2027", its items with their photos, since when. `line` says the rest.
#[component]
pub(crate) fn LoanCard(
    loan: Loan,
    thumbs: Thumbs,
    line: String,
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
            view! {
                <li class="ln-item">
                    <span class="ln-item-photo">
                        {i.photo.clone().map(|p| view! { <ItemPhoto item=i.item.clone() photo=p thumbs=thumbs class="ln-photo" /> })}
                    </span>
                    <span class="t-body ln-item-name lg-own">{i.name}</span>
                    <span class="t-body">{i.n}</span>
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

/// What a receipt says of one loan, a line to a line: its title, who, what for and when, the
/// items, where to sign.
fn receipt_of(lang: Lang, b: &Borrower, l: &Loan, today: &str) -> pdf::Receipt {
    let who = if b.members.is_empty() {
        b.name.clone()
    } else {
        let mut a = FluentArgs::new();
        a.set("team", b.name.clone());
        a.set("names", super::logistics_words::names(lang, &b.members));
        t(lang, "ln-r-team", Some(&a))
    };
    let lent = {
        let day = day(lang, &l.since, today);
        let mut a = FluentArgs::new();
        a.set("day", day);
        match l.lent_by.as_deref() {
            Some(by) => {
                a.set("by", crate::screens::unlock::first_name(by));
                t(lang, "ln-r-lent", Some(&a))
            }
            None => t(lang, "ln-lent-on", Some(&a)),
        }
    };
    // Late or not, a receipt only says the day.
    let back = l.back_by.as_deref().map(|d| {
        let mut a = FluentArgs::new();
        a.set("day", day(lang, d, today));
        t(lang, "ln-back-by-day", Some(&a))
    });
    let bare = |s: String| s.replace(['\u{2068}', '\u{2069}', '\u{2066}'], "");
    pdf::Receipt {
        club: t(lang, "ln-r-club", None),
        title: t(lang, "ln-r-title", None),
        who: bare(who),
        line: bare(sentences(
            l.purpose.clone().into_iter().chain([lent]).chain(back),
        )),
        items: l
            .items
            .iter()
            .map(|i| (i.code.clone(), i.name.clone(), i.n))
            .collect(),
        signed: t(lang, "ln-r-signed", None),
        rtl: lang == Lang::Ar,
    }
}

async fn save_receipt(lang: Lang, all: Vec<pdf::Receipt>, name: String) -> bool {
    use crate::screens::{media_export, people};
    let blob = pdf::receipts(&all)
        .await
        .and_then(|b| media_export::made(&b, "application/pdf"));
    let title = t(lang, "ln-r-title", None);
    blob.map(|b| people::save_blob(&b, &format!("{title}, {name}.pdf")))
        .is_some()
}

/// The receipt as it will be printed, a page to a loan.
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
    let busy = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(d) = dialog.get() else { return };
        match (open.get(), d.open()) {
            (true, false) => {
                failed.set(false);
                let _ = d.show_modal();
            }
            (false, true) => d.close(),
            _ => {}
        }
    });
    let all = move || {
        let lang = ui.lang.get();
        borrower.with(|b| {
            b.as_ref().map_or(vec![], |b| {
                b.loans
                    .iter()
                    .map(|l| receipt_of(lang, b, l, &today.get_value()))
                    .collect::<Vec<_>>()
            })
        })
    };
    let pages = move || {
        all()
            .into_iter()
            .map(|r| {
                let items = r
                    .items
                    .into_iter()
                    .map(|(_, name, n)| {
                        view! { <li class="t-body"><bdi>{name}</bdi>", "{n}</li> }
                    })
                    .collect_view();
                view! {
                    <article class="ln-receipt" data-theme="day">
                        <p class="t-caption">{r.club}</p>
                        <h2 class="t-title">{r.title}</h2>
                        <p class="t-body">{r.who}</p>
                        <p class="t-caption">{r.line}</p>
                        <ul>{items}</ul>
                        <p class="ln-sign t-caption">{r.signed}</p>
                    </article>
                }
            })
            .collect_view()
    };
    let save = Callback::new(move |_: ()| {
        let (lang, pages) = (ui.lang.get_untracked(), untrack(all));
        let name =
            borrower.with_untracked(|b| b.as_ref().map_or(String::new(), |b| b.name.clone()));
        failed.set(false);
        busy.set(true);
        leptos::task::spawn_local(async move {
            let ok = save_receipt(lang, pages, name).await;
            let _ = busy.try_set(false);
            let _ = failed.try_set(!ok);
        });
    });
    let print = Callback::new(move |_: ()| {
        if let Some(w) = web_sys::window() {
            let _ = w.print();
        }
    });
    view! {
        <dialog class="ln-receipts" aria-label=tr("ln-r-title") node_ref=dialog on:close=move |_| open.set(false)>
            {move || open.get().then(|| view! {
                <div class="ln-pages">{pages}</div>
                {move || failed.get().then(|| wrong(with_code(ui.lang.get(), "ln-r-failed", "F-500")))}
                <div class="ln-receipt-actions">
                    <Button label=tr("ln-close") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                    // A phone hands the PDF to whatever prints.
                    {(!phone).then(|| view! { <Button label=tr("ln-print") kind=ButtonKind::Secondary on_click=print /> })}
                    <Button label=tr("ln-download") busy=busy on_click=save />
                </div>
            })}
        </dialog>
    }
}

#[derive(Clone, Copy)]
pub struct BorrowerActions {
    /// Take back, with the loan's id.
    pub take_back: Callback<String>,
    /// Lend to them again.
    pub lend: Callback<Found>,
    pub link: Callback<()>,
    /// Edit the group.
    pub group: Callback<()>,
    /// Write a reminder; not until the Inbox is there (P2.14).
    pub remind: Option<Callback<String>>,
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
                <h1 class="t-large-title lg-own">{b.name.clone()}</h1>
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
    let card = move |l: Loan| {
        let lang = ui.lang.get();
        let today = today.get_value();
        let late = days_late(&l, &today) > 0;
        let lender = (!phone).then(|| lent_by(lang, &l)).flatten();
        let line = sentences(
            std::iter::once(since(lang, &l, &today))
                .chain(back_by(lang, &l, &today))
                .chain(lender),
        );
        let id = StoredValue::new(l.id.clone());
        view! {
            <LoanCard loan=l thumbs=thumbs line=line>
                {move || edits.get().then(|| view! {
                    <Button label=tr("ln-take-back") kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |_| actions.take_back.run(id.get_value())) />
                })}
            </LoanCard>
            {actions.remind.filter(|_| late && edits.get_untracked()).map(|go| view! {
                <div class="lg-actions">
                    <Button label=tr("ln-reminder") kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |_| go.run(id.get_value())) />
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
                                <span class="row-title t-body">{title}</span><span class="row-caption t-caption">{line}</span>
                            </span></div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="row">
                                <span class="row-text t-body lg-own">{title}</span><span class="row-value t-body lg-own">{line}</span>
                            </div>
                        }.into_any()
                    }).collect_view()}
                </ListCard>
            })}
        }
        .into_any()
    };
    let on_top = if phone {
        view! { <nav class="lg-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=actions.on_back /></nav> }
            .into_any()
    } else {
        view! { <div class="lg-back"><Button label=tr("inv-loans") kind=ButtonKind::Quiet on_click=actions.on_back /></div> }
            .into_any()
    };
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
        "person" | "view" | "back" => "person",
        "noaccount" | "link" | "linked" | "linknobody" | "notlinked" => "noaccount",
        "group" | "editgroup" | "notgrouped" => "group",
        "groupphone" => "groupphone",
        _ => "team",
    };
    let mut b = sample::borrower(lang, which);
    if state == "back" {
        b.loans.clear();
    }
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
        take_back: with,
        lend: Callback::new(|_| ()),
        link: nothing,
        group: nothing,
        remind: Some(with),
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
                offline=Signal::stored(false) said=Signal::stored(None) thumbs=thumbs today="2026-12-09" receipt=receipt actions=actions />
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
        assert_eq!(r.who, "Team Volt: Yasmine Kaci, Karim Bouzid");
        assert_eq!(
            r.line,
            "Hack It 2027. Lent Mon 7 Dec by Ayoub. Back by Sat 23 Jan"
        );
        assert_eq!(r.items, [(String::new(), "Arduino Uno".to_string(), 2)]);
    }
}
