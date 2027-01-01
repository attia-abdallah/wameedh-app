//! P6.22 Members (Figma 404:61673; PC 405:95964): the club's teams down the copper trace,
//! everyone from A to Z, and who knows what, found by name, team or skill on the device. On PC
//! somebody's page stands beside the list: only what they chose to show.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::members::{Member, Members as Page, Place, Team};
use wameedh_supa::people::PublicProfile;

use crate::app::Ui;
use crate::controls::menu::plain;
use crate::controls::{Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{comma, not_loaded};
use crate::screens::people::title_name;
use crate::screens::person::answer_said;
use crate::screens::public_profile::{ProfileState, contact_key, contact_shown, titles_line};
use crate::screens::task_words::{count, say, sentences};
use crate::shared::kept::said_when;
use crate::shared::load::Load;
use crate::shared::names::first_name;

/// Read for who asks: none when it isn't for them.
pub type MembersState = Load<Option<Page>>;

/// How many of a team show in the list of teams.
const FIRST: usize = 3;

/// What is looked for, and what is open.
#[derive(Clone, Copy)]
pub struct Look {
    pub query: RwSignal<String>,
    pub a_to_z: RwSignal<bool>,
    /// A team on its own, by its id.
    pub team: RwSignal<Option<String>>,
    /// Who stands beside the list, on PC.
    pub person: RwSignal<Option<String>>,
}

impl Look {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            query: RwSignal::new(String::new()),
            a_to_z: RwSignal::new(false),
            team: RwSignal::new(None),
            person: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        self.query.set(String::new());
        self.a_to_z.set(false);
        self.team.set(None);
        self.person.set(None);
    }
}

#[derive(Clone, Copy)]
pub struct MembersActs {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    /// Somebody, by id and name: beside the list on PC, their profile on a phone.
    pub person: Callback<(String, String)>,
    /// Their whole profile, from beside the list.
    pub profile: Callback<(String, String)>,
    /// A ticket for them.
    pub ticket: Callback<(String, String)>,
    pub retry_person: Callback<()>,
}

pub fn team_name(lang: Lang, builtin: Option<&str>, name: &str) -> String {
    let key = match builtin {
        Some("board") => "mbr-team-board",
        Some("media") => "mbr-team-media",
        Some("projects") => "mbr-team-projects",
        Some("logistics") => "mbr-team-logistics",
        Some("sponsoring") => "mbr-team-sponsoring",
        Some("external_relations") => "mbr-team-external",
        Some("learning") => "mbr-team-learning",
        Some("events") => "mbr-team-events",
        _ => return name.to_string(),
    };
    t(lang, key, None)
}

/// "KiCad, soldering, STM32" one by one, however they were separated.
pub fn skills_of(said: &str) -> Vec<&str> {
    said.split([',', '،', ';', '؛', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

/// What a search finds: people by name, teams by name, and people by what they know.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub names: Vec<Member>,
    pub teams: Vec<Team>,
    /// The skill as its people write it, and who has it.
    pub skill: Option<(String, Vec<Member>)>,
}

impl Found {
    pub fn nothing(&self) -> bool {
        self.names.is_empty() && self.teams.is_empty() && self.skill.is_none()
    }
}

/// One word starts with what is asked, or it is in the middle of a longer one.
fn starts(text: &str, asked: &str) -> bool {
    let text = plain(text);
    text.starts_with(asked)
        || text
            .match_indices(asked)
            .any(|(at, _)| !text[..at].ends_with(char::is_alphanumeric))
}

pub fn find(lang: Lang, page: &Page, asked: &str) -> Found {
    let asked = plain(asked.trim().trim_start_matches('@'));
    if asked.is_empty() {
        return Found::default();
    }
    let named = |m: &&Member| {
        starts(&m.name, &asked)
            || m.username
                .as_ref()
                .is_some_and(|u| plain(u).starts_with(&asked))
    };
    let has = |m: &Member| {
        skills_of(m.skills.as_deref().unwrap_or_default())
            .into_iter()
            .filter(|s| starts(s, &asked))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let knows: Vec<Member> = page
        .people
        .iter()
        .filter(|m| !has(m).is_empty())
        .cloned()
        .collect();
    // "KiCad" rather than "KiCad basics", and as most write it.
    let all: Vec<String> = knows.iter().flat_map(has).collect();
    let skill = all
        .iter()
        .min_by_key(|s| {
            let same = all.iter().filter(|x| x == s).count();
            (s.chars().count(), std::cmp::Reverse(same))
        })
        .cloned();
    Found {
        names: page.people.iter().filter(named).cloned().collect(),
        teams: page
            .teams
            .iter()
            .filter(|m| {
                starts(&team_name(lang, m.builtin.as_deref(), &m.name), &asked)
                    || starts(&m.name, &asked)
            })
            .cloned()
            .collect(),
        skill: skill.map(|s| (s, knows)),
    }
}

/// The letter somebody is under: "Élodie" under E, "أمينة" under ا.
fn letter(name: &str) -> String {
    plain(name.trim())
        .chars()
        .next()
        .map(|c| match c {
            'أ' | 'إ' | 'آ' => 'ا',
            _ => c,
        })
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

fn joined(lang: Lang, parts: [Option<String>; 2]) -> String {
    let parts: Vec<String> = parts
        .into_iter()
        .flatten()
        .filter(|p| !p.is_empty())
        .collect();
    parts.join(comma(lang))
}

/// "Head of media, L3".
fn line(lang: Lang, title: &str, builtin: Option<&str>, level: Option<&String>) -> String {
    joined(
        lang,
        [Some(title_name(lang, builtin, title)), level.cloned()],
    )
}

#[component]
pub fn Members(
    #[prop(into)] state: Signal<MembersState>,
    /// When the copy that shows was read, when it isn't from now.
    #[prop(into)]
    loaded_at: Signal<Option<String>>,
    look: Look,
    #[prop(into)] beside: Signal<ProfileState>,
    /// The reader, who opens no ticket for themselves.
    #[prop(into)]
    me: Signal<Option<String>>,
    #[prop(into)] offline: Signal<bool>,
    acts: MembersActs,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let page = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(Some(p)) => p.clone(),
            _ => Page::default(),
        })
    });
    let asked = Memo::new(move |_| look.query.with(|q| q.trim().to_string()));
    let one_team = Memo::new(move |_| {
        let id = look.team.get()?;
        page.with(|p| p.teams.iter().find(|m| m.id == id).cloned())
    });
    let chosen = move |id: &str| {
        let id = id.to_string();
        Signal::derive(move || !phone && look.person.with(|p| p.as_deref() == Some(&id)))
    };
    let go = move |id: &str, name: &str| {
        let who = StoredValue::new((id.to_string(), name.to_string()));
        move || acts.person.run(who.get_value())
    };
    let of = move |id: &str| page.with(|p| p.people.iter().find(|m| m.id == id).cloned());

    // A row of a list: who, what they are, and on PC what they know.
    let row = move |m: &Member, under: String| {
        let open = go(&m.id, &m.name);
        view! {
            <ListRow title=m.name.clone() caption=under selected=chosen(&m.id) end=RowEnd::Chevron
                on_click=Callback::new(move |()| open()) />
        }
        .into_any()
    };
    let place_row = move |lang: Lang, p: &Place| {
        let m = of(&p.id)?;
        let under = line(lang, &p.title, p.builtin.as_deref(), m.level.as_ref());
        Some(row(&m, under))
    };
    let known = move |lang: Lang, m: &Member| {
        let what = line(lang, &m.title, m.builtin.as_deref(), m.level.as_ref());
        let skills = skills_of(m.skills.as_deref().unwrap_or_default()).join(comma(lang));
        if !phone {
            return row(m, sentences([what, skills]));
        }
        let open = go(&m.id, &m.name);
        view! {
            <button type="button" class="row row-button mbr-knows" on:click=move |_| open()>
                <span class="mbr-line">
                    <span class="t-body" dir="auto">{m.name.clone()}</span>
                    <span class="t-label-regular mbr-what">{what}</span>
                </span>
                <span class="t-caption mono mbr-skills">{skills}</span>
            </button>
        }
        .into_any()
    };

    let team = move |lang: Lang, k: usize, m: Team, last: bool| {
        let (n, id) = (m.people.len(), m.id.clone());
        let name = team_name(lang, m.builtin.as_deref(), &m.name);
        let first = m.people.iter().take(FIRST).filter_map(|p| {
            let who = of(&p.id)?;
            let (open, on) = (go(&who.id, &who.name), chosen(&who.id));
            Some(view! {
                <button type="button" class="mbr-person" aria-pressed=move || (!phone).then(|| on.get().to_string()) on:click=move |_| open()>
                    <span class="t-body" dir="auto">{who.name.clone()}</span>
                    <span class="t-label-regular mbr-what">{title_name(lang, p.builtin.as_deref(), &p.title)}</span>
                </button>
            })
        });
        view! {
            <li class="mbr-team">
                <span class="handover-via" class:handover-via-open=k != 0></span>
                {(!last).then(|| view! { <span class="handover-trace"></span> })}
                <h2 class="mbr-head"><span class="t-headline" dir="auto">{name.clone()}</span><span class="t-label-regular mono mbr-count">{n}</span></h2>
                {first.collect_view()}
                <button type="button" class="t-label mbr-all" aria-label=say(lang, "mbr-all-of", [("n", n.to_string()), ("team", name)])
                    on:click=move |_| look.team.set(Some(id.clone()))>{count(lang, "mbr-all", n as u32)}</button>
            </li>
        }
    };
    let teams = move |lang: Lang| {
        let all = page.with(|p| p.teams.clone());
        let n = all.len();
        let all = all
            .into_iter()
            .enumerate()
            .map(|(k, m)| team(lang, k, m, k + 1 == n))
            .collect_view();
        view! { <ol class="mbr-teams">{all}</ol> }
    };
    let a_to_z = move |lang: Lang| {
        let mut groups: Vec<(String, Vec<Member>)> = Vec::new();
        for m in page.with(|p| p.people.clone()) {
            let l = letter(&m.name);
            match groups.last_mut().filter(|g| g.0 == l) {
                Some(g) => g.1.push(m),
                None => groups.push((l, vec![m])),
            }
        }
        groups
            .into_iter()
            .map(|(l, people)| {
                let rows = people
                    .into_iter()
                    .map(|m| {
                        let (open, on) = (go(&m.id, &m.name), chosen(&m.id));
                        view! {
                            <button type="button" class="mbr-row" aria-pressed=move || (!phone).then(|| on.get().to_string()) on:click=move |_| open()>
                                <span class="mbr-who">
                                    <span class="t-body" dir="auto">{m.name.clone()}</span>
                                    <span class="t-label-regular mbr-what">{title_name(lang, m.builtin.as_deref(), &m.title)}</span>
                                </span>
                                {m.level.clone().map(|l| view! { <span class="t-label-regular mono mbr-count">{l}</span> })}
                            </button>
                        }
                    })
                    .collect_view();
                view! {
                    <section class="mbr-letter">
                        <h2 class="t-display mbr-initial">{l}</h2>
                        <div class="mbr-under">{rows}</div>
                    </section>
                }
            })
            .collect_view()
    };
    let whole_team = move |lang: Lang, m: &Team| {
        let name = team_name(lang, m.builtin.as_deref(), &m.name);
        let title = say(
            lang,
            "mbr-team-n",
            [("team", name), ("n", m.people.len().to_string())],
        );
        let rows = m
            .people
            .iter()
            .filter_map(|p| place_row(lang, p))
            .collect_view();
        view! {
            <h2 class="t-headline mbr-found">{title}</h2>
            <ListCard>{rows}</ListCard>
        }
    };
    let found = move |lang: Lang, asked: String| {
        let f = page.with(|p| find(lang, p, &asked));
        if f.nothing() {
            let none = say(lang, "mbr-none", [("asked", asked)]);
            return view! { <p class="t-body mbr-quiet" role="status">{none}</p> }.into_any();
        }
        let names = (!f.names.is_empty()).then(|| {
            let rows = f
                .names
                .iter()
                .map(|m| {
                    let under = line(lang, &m.title, m.builtin.as_deref(), m.level.as_ref());
                    row(m, under)
                })
                .collect_view();
            view! { <ListCard>{rows}</ListCard> }
        });
        let skill = f.skill.map(|(s, people)| {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("n", people.len());
            a.set("skill", s);
            let rows = people.iter().map(|m| known(lang, m)).collect_view();
            view! {
                <h2 class="t-headline mbr-found" role="status">{t(lang, "mbr-know", Some(&a))}</h2>
                <ListCard>{rows}</ListCard>
            }
        });
        let teams = f.teams.iter().map(|m| whole_team(lang, m)).collect_view();
        view! { {names} {teams} {skill} }.into_any()
    };

    let orders = move || {
        let order = move |z: bool, k: &'static str| {
            view! {
                <button type="button" class="pj-segment t-label" aria-pressed=move || (look.a_to_z.get() == z).to_string()
                    on:click=move |_| look.a_to_z.set(z)>{tr(k)}</button>
            }
        };
        view! {
            <div class="pj-segments mbr-orders" role="group" aria-label=tr("mbr-title")>
                {order(false, "mbr-teams")}
                {order(true, "mbr-a-to-z")}
            </div>
        }
    };
    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                {orders()}
                <div class="mbr-waits" role="status" aria-label=tr("clb-loading")>
                    {(0..5).map(|k| view! { <span class="sk" class:mbr-thin=k % 2 == 1></span> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "mbr-not-loaded", code, acts.retry),
            Load::Ready(None) => {
                view! { <p class="t-body mbr-quiet">{t(lang, "mbr-not-yours", None)}</p> }.into_any()
            }
            Load::Ready(Some(_)) => match (one_team.get(), asked.get()) {
                (Some(m), _) => whole_team(lang, &m).into_any(),
                (_, a) if !a.is_empty() => found(lang, a),
                _ if look.a_to_z.get() => view! { {orders()} <div>{a_to_z(lang)}</div> }.into_any(),
                _ => view! { {orders()} {teams(lang)} }.into_any(),
            },
        }
    };
    // "132 members in 9 teams": over the whole list only.
    let many = move || {
        let lang = ui.lang.get();
        let (n, in_teams) = page.with(|p| (p.people.len(), p.teams.len()));
        let whole = n > 0 && one_team.with(Option::is_none) && asked.with(String::is_empty);
        whole.then(|| {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("n", n);
            a.set("teams", in_teams);
            let key = if look.a_to_z.get() || in_teams == 0 {
                "mbr-many"
            } else {
                "mbr-many-teams"
            };
            view! { <p class="t-body mbr-quiet">{t(lang, key, Some(&a))}</p> }
        })
    };
    let old = move || {
        let lang = ui.lang.get();
        let at = loaded_at.get();
        (offline.get() || at.is_some()).then(|| {
            let text = match at.map(|at| said_when(lang, &at)).filter(|w| !w.is_empty()) {
                Some(when) => say(lang, "mbr-offline", [("when", when)]),
                None => t(lang, "offline-web", None),
            };
            view! {
                <p class="offline-message t-label-regular" role="status"><IconView icon=Icon::Offline size=18 /><span>{text}</span></p>
            }
        })
    };
    let back = Callback::new(move |_| {
        if look.team.with_untracked(Option::is_some) {
            look.team.set(None);
        } else {
            acts.back.run(());
        }
    });
    let hunt = move || {
        (one_team.with(Option::is_none)).then(|| {
            view! {
                <div class="field-box mbr-search">
                    <input class="field-input t-body" type="search" enterkeyhint="search" autocomplete="off"
                        placeholder=tr("mbr-search") aria-label=tr("mbr-search") prop:value=move || look.query.get()
                        on:input=move |ev| look.query.set(event_target_value(&ev)) />
                </div>
            }
        })
    };
    let all = move || {
        view! {
            {phone.then(|| view! {
                <nav class="cb-nav cb-nav-phone"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></nav>
            })}
            // On PC a team on its own has its way back; the whole list leaves by the sidebar.
            <header class="mbr-top">
                {move || (!phone && one_team.with(Option::is_some)).then(|| view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=back /> })}
                <h1 class=if phone { "t-large-title" } else { "t-title" }>{tr("mbr-title")}</h1>
            </header>
            {old}
            {many}
            {hunt}
            {list}
        }
    };
    if phone {
        return view! { <div class="pj-page mbr" role="region" aria-label=tr("mbr-title")>{all()}</div> }
            .into_any();
    }
    let pane = move || {
        let lang = ui.lang.get();
        match beside.get() {
            ProfileState::Loading => look.person.with(Option::is_some).then(|| view! {
                <div class="mbr-pane" role="status" aria-label=tr("clb-loading")>
                    <span class="sk mbr-sk-name"></span><span class="sk mbr-sk-line"></span><span class="sk mbr-sk-card"></span>
                </div>
            }.into_any()),
            ProfileState::NotFound => Some(view! { <div class="mbr-pane"><p class="t-body mbr-quiet">{t(lang, "pp-not-found", None)}</p></div> }.into_any()),
            ProfileState::Error(code) => Some(view! { <div class="mbr-pane">{not_loaded(lang, "pp-error", code, acts.retry_person)}</div> }.into_any()),
            ProfileState::Ready(p) => Some(person(lang, &p, me.get(), offline, acts).into_any()),
        }
    };
    view! {
        <div class="pj pc-main pj-pc">
            <section class="pj-hub mbr-list mbr" aria-label=tr("mbr-title")>{all()}</section>
            <section class="pj-content" aria-live="polite">{pane}</section>
        </div>
    }
    .into_any()
}

/// Somebody beside the list (405:95964): what they show, each under its name.
fn person(
    lang: Lang,
    p: &PublicProfile,
    me: Option<String>,
    offline: Signal<bool>,
    acts: MembersActs,
) -> impl IntoView + use<> {
    let who = StoredValue::new((p.id.clone(), p.full_name.clone()));
    let under = sentences(
        [
            p.username.as_ref().map(|u| format!("\u{2066}@{u}\u{2069}")),
            Some(titles_line(lang, p)),
            p.level.clone(),
        ]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty()),
    );
    let field = |label: String, said: String, href: Option<String>| {
        let said = match href.filter(|h| !h.is_empty()) {
            Some(h) => view! { <a class="t-body" href=h target="_blank" rel="noopener noreferrer"><bdi>{said}</bdi></a> }.into_any(),
            None => view! { <span class="t-body" dir="auto">{said}</span> }.into_any(),
        };
        view! { <div class="mbr-field"><span class="t-label-regular mbr-what">{label}</span>{said}</div> }
    };
    let answers = p
        .answers
        .iter()
        .filter(|a| a.key != "level")
        .filter_map(|a| {
            let said = answer_said(lang, a);
            (!said.is_empty()).then(|| field(a.label.get(lang.tag()).to_string(), said, None))
        });
    let given = (!p.given.is_empty()).then(|| {
        let all: Vec<String> = p
            .given
            .iter()
            .map(|g| {
                let day = g.day.as_deref().and_then(Day::parse);
                joined(
                    lang,
                    [Some(g.name.clone()), day.map(|d| d.short_month_year(lang))],
                )
            })
            .collect();
        field(t(lang, "mbr-given", None), sentences(all), None)
    });
    let contacts = p
        .contacts
        .iter()
        .map(|c| {
            let (shown, href) = contact_shown(c);
            field(t(lang, contact_key(&c.kind), None), shown, Some(href))
        })
        .collect_view();
    let since = Day::parse(&p.since)
        .map(|d| field(t(lang, "mbr-since", None), d.short_month_year(lang), None));
    let tr = move |k: &'static str| Signal::stored(t(lang, k, None));
    let mine = me.as_deref() == Some(p.id.as_str());
    let only = (!mine).then(|| {
        let first = first_name(&p.full_name).to_string();
        view! { <p class="t-label-regular mbr-quiet">{say(lang, "mbr-only", [("name", first)])}</p> }
    });
    view! {
        <div class="mbr-pane">
            <h2 class="t-title" dir="auto">{p.full_name.clone()}</h2>
            <p class="t-body mbr-quiet">{under}</p>
            <div class="list-card">{answers.collect_view()}{given}{contacts}{since}</div>
            <div class="mbr-acts">
                {(!mine).then(|| view! { <Button label=tr("mbr-ticket") kind=ButtonKind::Secondary disabled=offline on_click=Callback::new(move |()| acts.ticket.run(who.get_value())) /> })}
                <Button label=tr("mbr-profile") kind=ButtonKind::Quiet on_click=Callback::new(move |()| acts.profile.run(who.get_value())) />
            </div>
            {only}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who(name: &str, skills: &str) -> Member {
        Member {
            id: name.to_lowercase(),
            name: name.into(),
            skills: Some(skills.into()).filter(|s: &String| !s.is_empty()),
            ..Member::default()
        }
    }

    fn page() -> Page {
        Page {
            teams: vec![Team {
                id: "m".into(),
                builtin: Some("media".into()),
                name: "Media".into(),
                people: vec![],
            }],
            people: vec![
                who("Amina Belkacem", "Photography; KiCad basics"),
                who("Lina Haddad", "KiCad, soldering, STM32"),
                who("Mehdi Saadi", "kicad، Rust"),
                who("Élodie Kaci", ""),
            ],
        }
    }

    #[test]
    fn by_name_team_or_skill() {
        let p = page();
        let names = |f: &Found| f.names.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        let f = find(Lang::En, &p, "ami");
        assert_eq!((names(&f).len(), f.skill.is_none()), (1, true));
        // A word of the name, without its accent, and never the middle of one.
        assert_eq!(names(&find(Lang::En, &p, "elodie")).len(), 1);
        assert_eq!(names(&find(Lang::En, &p, "kaci")).len(), 1);
        assert!(find(Lang::En, &p, "adi").nothing());
        let f = find(Lang::En, &p, "KICAD");
        let (skill, people) = f.skill.unwrap();
        assert_eq!((skill.to_lowercase().as_str(), people.len()), ("kicad", 3));
        assert_eq!(find(Lang::En, &p, "med").teams.len(), 1);
        assert_eq!(find(Lang::Fr, &p, "méd").teams.len(), 1);
        assert!(find(Lang::En, &p, "Arduino Mega").nothing());
        assert!(find(Lang::En, &p, " ").nothing());
    }

    #[test]
    fn letters_group_without_accents() {
        assert_eq!(letter("Élodie"), "E");
        assert_eq!(letter("أمينة"), "ا");
        assert_eq!(letter("إلياس"), "ا");
    }
}
