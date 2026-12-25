//! Who can open tickets to whom (P7.13: PC 290:35566, phone 290:39436): on PC a table to
//! tick, on a phone one title at a time. Nothing changes until Save.

use std::collections::BTreeSet;

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::tasks::{Rule, Rules, TargetTitle};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, ListCard, ListRow, RowEnd, Sheet, SkeletonRow,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{capital, comma, not_loaded};
use crate::screens::ticket::failure;
use crate::screens::ticket_words::{args, target_name};
use crate::shared::load::Load;

pub type RulesState = Load<Rules>;

/// (opener, target): none opens for everyone with an account, none is any one person.
type Pair = (Option<String>, Option<String>);

/// The rules as ticked, and as they were read.
#[derive(Clone, Copy)]
pub struct Ticks {
    pub on: RwSignal<BTreeSet<Pair>>,
    was: RwSignal<BTreeSet<Pair>>,
    /// The columns after "A person", and as they were read.
    pub targets: RwSignal<Vec<String>>,
    targets_was: RwSignal<Vec<String>>,
    /// Titles shown as rows with nothing ticked yet.
    rows: RwSignal<Vec<String>>,
    /// The title open on a phone: the outer none is the list.
    pub open: RwSignal<Option<Option<String>>>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    /// Saved, and what to say of it.
    pub saved: RwSignal<bool>,
    adding: RwSignal<Option<Adding>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Adding {
    Opener,
    Target,
}

impl Ticks {
    pub fn new() -> Self {
        Self {
            on: RwSignal::new(BTreeSet::new()),
            was: RwSignal::new(BTreeSet::new()),
            targets: RwSignal::new(Vec::new()),
            targets_was: RwSignal::new(Vec::new()),
            rows: RwSignal::new(Vec::new()),
            open: RwSignal::new(None),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            saved: RwSignal::new(false),
            adding: RwSignal::new(None),
        }
    }

    pub fn fill(&self, r: &Rules) {
        let on: BTreeSet<Pair> = r
            .rules
            .iter()
            .map(|x| (x.opener.clone(), x.target.clone()))
            .collect();
        let openers: BTreeSet<_> = on.iter().filter_map(|p| p.0.clone()).collect();
        self.rows.set(
            r.titles
                .iter()
                .map(|x| x.id.clone())
                .filter(|id| openers.contains(id))
                .collect(),
        );
        self.was.set(on.clone());
        self.on.set(on);
        self.targets_was.set(r.targets.clone());
        self.targets.set(r.targets.clone());
        self.failed.set(None);
    }

    pub fn changed(&self) -> bool {
        self.on.with(|a| self.was.with(|b| a != b))
            || self.targets.with(|a| self.targets_was.with(|b| a != b))
    }

    pub fn undo(&self) {
        self.on.set(self.was.get_untracked());
        self.targets.set(self.targets_was.get_untracked());
        self.failed.set(None);
    }

    /// What is saved: the columns, and the ticks in them.
    pub fn written(&self) -> (Vec<String>, Vec<Rule>) {
        let targets = self.targets.get_untracked();
        let rules = self
            .on
            .get_untracked()
            .into_iter()
            .filter(|(_, t)| t.as_ref().is_none_or(|t| targets.contains(t)))
            .map(|(opener, target)| Rule { opener, target })
            .collect();
        (targets, rules)
    }

    fn turn(&self, pair: Pair, on: bool) {
        self.saved.set(false);
        self.on.update(|s| {
            if on {
                s.insert(pair);
            } else {
                s.remove(&pair);
            }
        });
    }
}

/// Titles that several hold, as openers: "Members", not "Member".
fn opener_name(lang: Lang, titles: &[TargetTitle], id: Option<&str>) -> String {
    let Some(id) = id else {
        return t(lang, "tkr-everyone", None);
    };
    let Some(x) = titles.iter().find(|x| x.id == id) else {
        return String::new();
    };
    let said = target_name(lang, x.builtin.as_deref(), &x.name);
    match x.builtin.as_deref() {
        Some("member") if said == t(lang, "title-member", None) => t(lang, "tkr-members", None),
        Some("board_member") if said == t(lang, "tkt-board", None) => t(lang, "tkr-board", None),
        _ => said,
    }
}

/// "A person, Board, Media team and 3 more".
fn line(lang: Lang, all: &[String]) -> String {
    if all.is_empty() {
        return t(lang, "tkr-nobody", None);
    }
    if all.len() <= 3 {
        return all.join(comma(lang));
    }
    let first = all[..3].join(comma(lang));
    t(
        lang,
        "tkr-more",
        Some(&args([
            ("names", first.into()),
            ("n", ((all.len() - 3) as u32).into()),
        ])),
    )
}

#[component]
pub fn TicketRules(
    #[prop(into)] state: Signal<RulesState>,
    ticks: Ticks,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let titles = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(r) => r.titles.clone(),
            _ => Vec::new(),
        })
    });
    let edit = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(r) if r.edit)));
    let target_said = move |lang: Lang, id: Option<&str>| match id {
        None => t(lang, "tkt-part-person", None),
        Some(id) => titles.with(|all| {
            all.iter()
                .find(|x| x.id == id)
                .map(|x| target_name(lang, x.builtin.as_deref(), &x.name))
                .unwrap_or_default()
        }),
    };
    let targets = move || {
        std::iter::once(None)
            .chain(ticks.targets.get().into_iter().map(Some))
            .collect::<Vec<Option<String>>>()
    };
    let openers = move || {
        std::iter::once(None)
            .chain(ticks.rows.get().into_iter().map(Some))
            .collect::<Vec<Option<String>>>()
    };
    let tick = move |pair: Pair| {
        let first = ticks.on.with_untracked(|s| s.contains(&pair));
        let on = RwSignal::new(first);
        let p = pair.clone();
        // Undo and a new read change it from outside.
        Effect::new(move |_| {
            let now = ticks.on.with(|s| s.contains(&p));
            if on.get_untracked() != now {
                on.set(now);
            }
        });
        Effect::new(move |was: Option<bool>| {
            let now = on.get();
            if was.is_some_and(|w| w != now)
                && ticks.on.with_untracked(|s| s.contains(&pair)) != now
            {
                ticks.turn(pair.clone(), now);
            }
            now
        });
        on
    };
    let locked = Signal::derive(move || !edit.get() || offline.get() || ticks.saving.get());
    let message = move || {
        let lang = ui.lang.get();
        if let Some(e) = failure(lang, "tkr-not-saved", ticks.failed.get()) {
            return Some(e.into_any());
        }
        ticks.saved.get().then(|| {
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{t(lang, "tkr-saved", None)}</span>
                </p>
            }
            .into_any()
        })
    };
    let changed = Memo::new(move |_| ticks.changed());
    let save = move || {
        view! {
            <Button label=tr("profile-save") busy=ticks.saving disabled=offline on_click=on_save />
        }
    };
    let add =
        move || {
            edit.get().then(|| view! {
        <div class="tkr-adds">
            <Button label=tr("tkr-add-title") kind=ButtonKind::Secondary disabled=locked
                on_click=Callback::new(move |_| ticks.adding.set(Some(Adding::Opener))) />
            <Button label=tr("tkr-add-target") kind=ButtonKind::Quiet disabled=locked
                on_click=Callback::new(move |_| ticks.adding.set(Some(Adding::Target))) />
        </div>
    })
        };
    let sheet_open = RwSignal::new(false);
    Effect::new(move |_| sheet_open.set(ticks.adding.with(Option::is_some)));
    Effect::new(move |was: Option<bool>| {
        let now = sheet_open.get();
        if was == Some(true) && !now {
            ticks.adding.set(None);
        }
        now
    });
    let sheet_title = Signal::derive(move || {
        let key = if ticks.adding.get() == Some(Adding::Target) {
            "tkr-add-target"
        } else {
            "tkr-add-title"
        };
        t(ui.lang.get(), key, None)
    });
    let left =
        move || {
            let lang = ui.lang.get();
            let what = ticks.adding.get()?;
            let have = if what == Adding::Target {
                ticks.targets.get()
            } else {
                ticks.rows.get()
            };
            let rows = titles.get().into_iter().filter(|x| !have.contains(&x.id)).map(|x| {
            let id = x.id.clone();
            let name = target_name(lang, x.builtin.as_deref(), &x.name);
            view! {
                <ListRow title=name end=RowEnd::Chevron on_click=Callback::new(move |_| {
                    let list = if what == Adding::Target { ticks.targets } else { ticks.rows };
                    list.update(|l| l.push(id.clone()));
                    ticks.saved.set(false);
                    ticks.adding.set(None);
                }) />
            }
        }).collect_view();
            Some(view! { <ListCard>{rows}</ListCard> })
        };
    let sheet = view! {
        <Sheet open=sheet_open title=sheet_title form=true wide=true><div class="ct-sheet">{left}</div></Sheet>
    };

    let ready = move || {
        match state.with(|s| match s {
        Load::Loading => Err(None),
        Load::Error(c) => Err(Some(c.clone())),
        Load::Ready(_) => Ok(()),
    }) {
        Ok(()) => None,
        Err(None) => Some(view! {
            <div role="status" aria-label=tr("tkr-loading")>{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
        }.into_any()),
        Err(Some(code)) => Some(not_loaded(ui.lang.get(), "tkr-error", code, on_retry)),
    }
    };

    if phone {
        let list = move || {
            let lang = ui.lang.get();
            let rows = openers().into_iter().map(|o| {
                let name = titles.with(|all| opener_name(lang, all, o.as_deref()));
                let said: Vec<_> = targets()
                    .into_iter()
                    .filter(|x| ticks.on.with(|s| s.contains(&(o.clone(), x.clone()))))
                    .map(|x| target_said(lang, x.as_deref()))
                    .collect();
                view! {
                    <ListRow title=name caption=line(lang, &said) end=RowEnd::Chevron
                        on_click=Callback::new(move |_| { ticks.saved.set(false); ticks.open.set(Some(o.clone())); }) />
                }
            }).collect_view();
            view! { <ListCard>{rows}</ListCard> }
        };
        let one = move |o: Option<String>| {
            let name = {
                let o = o.clone();
                move || {
                    let lang = ui.lang.get();
                    let who = titles.with(|all| opener_name(lang, all, o.as_deref()));
                    t(lang, "tkr-can-open", Some(&args([("name", who.into())])))
                }
            };
            view! {
                <h1 class="t-title">{name}</h1>
                {message}
                <ListCard>{move || {
                    let lang = ui.lang.get();
                    targets().into_iter().map(|x| {
                        let said = target_said(lang, x.as_deref());
                        let on = tick((o.clone(), x));
                        if locked.get() {
                            let value = t(lang, if on.get_untracked() { "tkr-yes" } else { "tkr-no" }, None);
                            view! { <ListRow title=said end=RowEnd::Value(Signal::stored(value)) /> }.into_any()
                        } else {
                            view! { <ListRow title=said end=RowEnd::Switch(on) /> }.into_any()
                        }
                    }).collect_view()
                }}</ListCard>
                {move || changed.get().then(|| view! { <div class="ct-form-bar">{save()}</div> })}
            }
        };
        return view! {
            <div class="tkr ct-phone">
                <div class="auth-nav give-nav ct-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| {
                        if ticks.open.with_untracked(Option::is_some) { ticks.open.set(None) } else { on_back.run(()) }
                    }) />
                </div>
                <div class="ct-page">
                    {move || match (ready(), ticks.open.get()) {
                        (Some(v), _) => view! { <h1 class="t-title">{tr("tkr-title")}</h1>{v} }.into_any(),
                        (None, Some(o)) => one(o).into_any(),
                        (None, None) => view! {
                            <h1 class="t-title">{tr("tkr-title")}</h1>
                            {message}
                            {list}
                            {add}
                            {move || changed.get().then(|| view! { <div class="ct-form-bar">{save()}</div> })}
                        }.into_any(),
                    }}
                </div>
                {sheet}
            </div>
        }
        .into_any();
    }
    let table = move || {
        let lang = ui.lang.get();
        let all = targets();
        let heads = all.iter().map(|x| view! { <th scope="col" class="t-label">{target_said(lang, x.as_deref())}</th> }).collect_view();
        let rows = openers().into_iter().map(|o| {
            let name = titles.with(|all| opener_name(lang, all, o.as_deref()));
            let row = o.clone();
            // The row changed since the last save, as Figma marks it (290:36245).
            let moved = move || {
                let of = |s: &BTreeSet<Pair>| s.iter().filter(|p| p.0 == row).cloned().collect::<Vec<_>>();
                ticks.on.with(of) != ticks.was.with(of)
            };
            let cells = all.iter().map(|x| {
                let label = t(lang, "tkr-cell", Some(&args([("opener", name.clone().into()), ("target", target_said(lang, x.as_deref()).into())])));
                view! { <td><Checkbox checked=tick((o.clone(), x.clone())) label=label disabled=locked /></td> }
            }).collect_view();
            view! { <tr class:tkr-moved=moved><th scope="row" class="t-body">{name.clone()}</th>{cells}</tr> }
        }).collect_view();
        view! {
            <div class="tkr-scroll"><table class="tkr-table">
                <thead><tr><th scope="col" class="t-label">{tr("tkr-opens")}</th>{heads}</tr></thead>
                <tbody>{rows}</tbody>
            </table></div>
        }
    };
    view! {
        <div class="tkr pc-page">
            <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></nav>
            <h1 class="t-large-title">{tr("tkr-title")}</h1>
            <p class="t-body tkr-lead">{tr("tkr-always")}</p>
            {move || match ready() {
                Some(v) => v,
                None => view! {
                    {message}
                    {table}
                    {add}
                    {move || (changed.get() || ticks.saving.get()).then(|| view! {
                        <div class="tkr-end">
                            <Button label=tr("tkr-undo") kind=ButtonKind::Quiet disabled=ticks.saving on_click=Callback::new(move |_| ticks.undo()) />
                            {save()}
                        </div>
                    })}
                }.into_any(),
            }}
            {sheet}
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_and_what_is_saved() {
        Owner::new().with(|| {
            let k = Ticks::new();
            let rule = |o: Option<&str>, x: Option<&str>| Rule {
                opener: o.map(Into::into),
                target: x.map(Into::into),
            };
            k.fill(&Rules {
                targets: vec!["board".into()],
                rules: vec![rule(None, Some("board")), rule(Some("m"), None)],
                ..Rules::default()
            });
            assert!(!k.changed());
            k.turn((None, Some("board".into())), false);
            assert!(k.changed());
            assert_eq!(k.written().1, [rule(Some("m"), None)]);
            k.undo();
            assert!(!k.changed());
            k.targets.set(Vec::new());
            assert_eq!(
                k.written().1.len(),
                1,
                "a column taken away takes its ticks"
            );
        });
    }

    #[test]
    fn says_the_first_three() {
        let all: Vec<String> = ["A person", "Board", "Media team", "Logistics"]
            .map(Into::into)
            .to_vec();
        assert_eq!(
            line(Lang::En, &all).replace(['\u{2068}', '\u{2069}'], ""),
            "A person, Board, Media team and 1 more"
        );
        assert_eq!(capital("a"), "A");
    }
}
