//! P6.23 News (Figma 406:129225; PC 406:129556): a front page. The latest in full, the ones
//! before it under hairlines, each opening where it is; on PC the older ones beside them. Who
//! has the club's posts writes them here.

use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::news::{News as Page, Post};
use wameedh_supa::text::Block;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichRead, RichText, RowEnd, Select,
    SelectOption, Sheet, TextField, TextFiles, sending,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::achievement_form::chosen;
use crate::screens::contacts::not_loaded;
use crate::screens::from_media::{FromMedia, MediaPicker};
use crate::screens::media::Thumbs;
use crate::screens::task_words::say;
use crate::screens::ticket::failure;
use crate::shared::load::Load;

pub type NewsState = Load<Page>;

/// On PC, how many stand before "Older".
const RECENT: usize = 5;

#[derive(Clone, Copy)]
pub struct NewsActs {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    /// One to change, or a new one.
    pub write: Callback<Option<Post>>,
    pub delete: Callback<Post>,
}

/// "4 Dec" this year, "4 Dec 2025" before.
fn short(lang: Lang, day: &str, today: &str) -> String {
    let Some(d) = Day::parse(day) else {
        return String::new();
    };
    let whole = d.format(lang);
    match day.get(..4).filter(|y| today.starts_with(y)) {
        Some(y) => whole.trim_end_matches(y).trim_end().to_string(),
        None => whole,
    }
}

/// "Sun 7 Dec", the front one's.
fn front_day(lang: Lang, day: &str, today: &str) -> String {
    match Day::parse(day) {
        Some(d) if day.get(..4) == today.get(..4) => d.short_with_weekday(lang),
        Some(d) => d.format_with_weekday(lang),
        None => String::new(),
    }
}

/// What stands where.
#[derive(Debug, Default, PartialEq, Eq)]
struct Laid {
    front: Option<Post>,
    rows: Vec<Post>,
    older: Vec<Post>,
}

/// `listed`: one was just posted, and is the first of the list like the others (406:129485).
fn laid(posts: &[Post], open: Option<&str>, phone: bool, listed: bool) -> Laid {
    let Some((first, rest)) = posts.split_first() else {
        return Laid::default();
    };
    if phone {
        let other = open.is_some_and(|o| rest.iter().any(|p| p.id == o));
        return match (listed, other) {
            (true, _) => Laid {
                rows: posts.to_vec(),
                ..Laid::default()
            },
            // Another one is open: it has the page, and Back brings the latest again.
            (_, true) => Laid {
                rows: rest.to_vec(),
                ..Laid::default()
            },
            _ => Laid {
                front: Some(first.clone()),
                rows: rest.to_vec(),
                ..Laid::default()
            },
        };
    }
    let (recent, older) = posts.split_at(posts.len().min(RECENT));
    let old = older.iter().find(|p| open == Some(p.id.as_str()));
    Laid {
        front: Some(old.unwrap_or(first).clone()),
        rows: recent[usize::from(old.is_none())..].to_vec(),
        older: older.to_vec(),
    }
}

#[component]
pub fn News(
    #[prop(into)] state: Signal<NewsState>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    open: RwSignal<Option<String>>,
    /// Just posted: its id, and whether everyone sees it.
    posted: RwSignal<Option<(String, bool)>>,
    /// What was just deleted, with its Undo, or why it wasn't.
    note: ViewFn,
    files: TextFiles,
    /// YYYY-MM-DD.
    today: String,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    acts: NewsActs,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    let edits = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(p) if p.edits)));
    let posts = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(p) => p.posts.clone(),
            _ => Vec::new(),
        })
    });
    let shown = Memo::new(move |_| {
        let id = open.get();
        posts.with(|p| laid(p, id.as_deref(), phone, posted.with(Option::is_some)))
    });
    let back = Callback::new(move |_| {
        if phone && (open.get_untracked().is_some() || posted.with_untracked(Option::is_some)) {
            open.set(None);
            posted.set(None);
        } else {
            acts.back.run(());
        }
    });
    let changes = move |p: &Post| {
        let p = StoredValue::new(p.clone());
        edits.get().then(|| view! {
            <div class="nws-acts">
                <Button label=tr("clb-edit") kind=ButtonKind::Quiet disabled=offline on_click=Callback::new(move |()| acts.write.run(Some(p.get_value()))) />
                <Button label=tr("news-delete") kind=ButtonKind::Quiet disabled=offline on_click=Callback::new(move |()| acts.delete.run(p.get_value())) />
            </div>
        })
    };
    let whole = move |p: &Post| {
        let who = (edits.get() && p.see.as_deref() == Some("members"))
            .then(|| view! { <p class="t-caption nws-quiet">{tr("news-see-members")}</p> });
        view! {
            {(!p.body.is_empty()).then(|| view! { <RichRead blocks=p.body.clone() files=Some(files) /> })}
            {who}
            {changes(p)}
        }
    };
    let front = move |p: Post| {
        let lang = ui.lang.get();
        view! {
            <article class="nws-front">
                {p.picture.clone().map(|id| view! { <Top id=id thumbs=files.shown /> })}
                <p class="t-label-regular mono nws-day">{today.with_value(|d| front_day(lang, &p.day, d))}</p>
                <h2 class="t-large-title" dir="auto">{p.title.clone()}</h2>
                {whole(&p)}
            </article>
        }
    };
    let row = move |p: Post| {
        let lang = ui.lang.get();
        let on = open.with(|o| o.as_ref() == Some(&p.id));
        let id = p.id.clone();
        let press = move |_| {
            posted.set(None);
            open.update(|o| *o = (o.as_ref() != Some(&id)).then(|| id.clone()));
        };
        view! {
            <article class="nws-item">
                <h2>
                    <button type="button" class="nws-head" aria-expanded=on.to_string() on:click=press>
                        <span class="nws-title" class:t-button=on class:t-body=!on dir="auto">{p.title.clone()}</span>
                        <span class="t-label-regular mono nws-day">{today.with_value(|d| short(lang, &p.day, d))}</span>
                    </button>
                </h2>
                {on.then(|| view! {
                    <div class="nws-open">
                        {p.picture.clone().map(|id| view! { <Top id=id thumbs=files.shown /> })}
                        {whole(&p)}
                    </div>
                })}
            </article>
        }
    };
    let list = move || {
        let lang = ui.lang.get();
        match state.with(|s| match s {
            Load::Loading => Load::Loading,
            Load::Error(c) => Load::Error(c.clone()),
            Load::Ready(_) => Load::Ready(()),
        }) {
            Load::Loading => view! {
                <div class="nws-waits" role="status" aria-label=tr("clb-loading")>
                    {(0..6).map(|_| view! { <span class="sk"></span> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "news-not-loaded", code, acts.retry),
            Load::Ready(()) if posts.with(Vec::is_empty) => {
                view! { <p class="t-body nws-quiet">{t(lang, "news-none", None)}</p> }.into_any()
            }
            Load::Ready(()) => shown.with(|l| {
                let rows = l.rows.iter().cloned().map(row).collect_view();
                view! {
                    {l.front.clone().map(front)}
                    <div class="nws-rows">{rows}</div>
                }
                .into_any()
            }),
        }
    };
    let old = move || {
        let lang = ui.lang.get();
        let at = loaded_at.get();
        (offline.get() || at.is_some()).then(|| {
            // The day is enough: news isn't from this minute.
            let day = at.and_then(|at| Day::parse(at.split(' ').next()?));
            let text = match day {
                Some(d) => say(lang, "news-offline", [("day", d.short_with_weekday(lang))]),
                None => t(lang, "offline-web", None),
            };
            view! {
                <p class="offline-message t-label-regular" role="status"><IconView icon=Icon::Offline size=18 /><span>{text}</span></p>
            }
        })
    };
    let done = move || {
        posted.get().map(|(_, all)| {
            let said = tr(if all { "news-posted-all" } else { "news-posted" });
            view! {
                <p class="form-message form-message-success t-label-regular" role="status"><IconView icon=Icon::Check size=18 /><span>{said}</span></p>
            }
        })
    };
    let write = move || {
        edits.get().then(|| view! { <Button label=tr("news-write") disabled=offline on_click=Callback::new(move |()| acts.write.run(None)) /> })
    };
    let note = StoredValue::new(note);
    let notes = move || view! { {old} {done} {move || note.with_value(|n| n.run())} };
    if phone {
        return view! {
            <div class="pj-page nws" role="region" aria-label=tr("news-title")>
                <nav class="cb-nav cb-nav-phone"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></nav>
                <h1 class="t-large-title">{tr("news-title")}</h1>
                {notes}
                {list}
                {move || edits.get().then(|| view! { <div class="pj-foot pj-bar"><div class="pj-foot-row">{write}</div></div> })}
            </div>
        }
        .into_any();
    }
    let older = move || {
        let lang = ui.lang.get();
        let all = shown.with(|l| l.older.clone());
        (!all.is_empty()).then(|| {
            let rows = all
                .into_iter()
                .map(|p| {
                    let id = StoredValue::new(p.id.clone());
                    let on = Signal::derive(move || open.with(|o| id.with_value(|i| o.as_ref() == Some(i))));
                    view! {
                        <ListRow title=p.title caption=today.with_value(|d| short(lang, &p.day, d)) selected=on end=RowEnd::Chevron
                            on_click=Callback::new(move |()| { posted.set(None); open.set(Some(id.get_value())); }) />
                    }
                })
                .collect_view();
            view! {
                <aside class="nws-older" aria-label=tr("news-older")>
                    <h2 class="t-headline">{tr("news-older")}</h2>
                    <ListCard>{rows}</ListCard>
                </aside>
            }
        })
    };
    view! {
        <div class="pj pc-main pj-pc nws-pc">
            <section class="nws nws-main" aria-label=tr("news-title")>
                <header class="nws-top"><h1 class="t-title">{tr("news-title")}</h1>{write}</header>
                {notes}
                {list}
            </section>
            {older}
        </div>
    }
    .into_any()
}

/// The picture on top of a post.
#[component]
fn Top(id: String, thumbs: Thumbs) -> impl IntoView {
    thumbs.want.run(id.clone());
    let url = Memo::new(move |_| thumbs.urls.with(|u| u.get(&id).cloned()));
    view! {
        <span class="nws-picture">
            {move || url.get().filter(|u| !u.is_empty()).map(|u| view! { <img src=u alt="" /> })}
        </span>
    }
}

// Writing one (406:129443) -----------------------------------------------------------

#[derive(Clone, Copy)]
pub struct NewsForm {
    pub open: RwSignal<bool>,
    pub id: RwSignal<String>,
    /// It is posted already, and being changed.
    pub there: RwSignal<bool>,
    pub title: RwSignal<String>,
    pub body: RwSignal<Vec<Block>>,
    pub picture: RwSignal<Option<String>>,
    /// How much of the one on top is there, while it is sent.
    pub coming: RwSignal<Option<u8>>,
    pub picture_failed: RwSignal<Option<String>>,
    pub choosing: RwSignal<bool>,
    pub see: RwSignal<String>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    was: RwSignal<Post>,
}

impl NewsForm {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            id: RwSignal::new(String::new()),
            there: RwSignal::new(false),
            title: RwSignal::new(String::new()),
            body: RwSignal::new(Vec::new()),
            picture: RwSignal::new(None),
            coming: RwSignal::new(None),
            picture_failed: RwSignal::new(None),
            choosing: RwSignal::new(false),
            see: RwSignal::new("anyone".into()),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            was: RwSignal::new(Post::default()),
        }
    }

    /// One to change, or a new one under `id`.
    pub fn start(&self, post: Option<Post>, id: String) {
        self.there.set(post.is_some());
        let p = post.unwrap_or(Post {
            id,
            see: Some("anyone".into()),
            ..Post::default()
        });
        self.id.set(p.id.clone());
        self.title.set(p.title.clone());
        self.body.set(p.body.clone());
        self.picture.set(p.picture.clone());
        self.see
            .set(p.see.clone().unwrap_or_else(|| "anyone".into()));
        self.coming.set(None);
        self.picture_failed.set(None);
        self.choosing.set(false);
        self.saving.set(false);
        self.failed.set(None);
        self.was.set(p);
        self.open.set(true);
    }

    pub fn written(&self) -> Post {
        Post {
            id: self.id.get(),
            title: self.title.with(|v| v.trim().to_string()),
            day: self.was.with(|w| w.day.clone()),
            body: wameedh_supa::text::ready(self.body.get()),
            picture: self.picture.get(),
            see: Some(self.see.get()),
        }
    }

    /// The files it had when it opened and hasn't in `post`.
    pub fn dropped(&self, post: &Post) -> Vec<String> {
        let of = |p: &Post| {
            let text = p.body.iter().filter_map(|b| b.file());
            text.chain(p.picture.as_deref())
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let has = of(post);
        self.was
            .with_untracked(of)
            .into_iter()
            .filter(|f| !has.contains(f))
            .collect()
    }

    pub fn changed(&self) -> bool {
        self.coming.with(Option::is_some)
            || self.was.with(|w| {
                self.title.with(|v| *v != w.title)
                    || self.body.with(|v| *v != w.body)
                    || self.picture.with(|v| *v != w.picture)
                    || self
                        .see
                        .with(|v| w.see.as_ref().is_some_and(|see| see != v))
            })
    }
}

#[component]
pub fn NewsFormPage(
    form: NewsForm,
    files: TextFiles,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    on_back: Callback<()>,
    /// A picture of this device for the top.
    on_picture: Callback<web_sys::File>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let tried = RwSignal::new(false);
    let input = NodeRef::<html::Input>::new();
    let no_title = Signal::derive(move || {
        (tried.get() && form.title.with(|v| v.trim().is_empty()))
            .then(|| t(ui.lang.get(), "clb-no-title", None))
    });
    let save = Callback::new(move |()| {
        tried.set(true);
        if form.title.with_untracked(|v| !v.trim().is_empty()) {
            on_save.run(());
        }
    });
    let waits = Signal::derive(move || {
        offline.get() || files.going.get() > 0 || form.coming.with(Option::is_some)
    });
    let button = move || {
        let label = Signal::derive(move || {
            let key = match (form.there.get(), form.failed.with(Option::is_some)) {
                (true, _) => "profile-save",
                (_, true) => "news-post-again",
                _ => "news-post",
            };
            t(ui.lang.get(), key, None)
        });
        view! { <Button label=label busy=form.saving disabled=waits on_click=save /> }
    };
    let message = move || {
        let lang = ui.lang.get();
        if offline.get() {
            return Some(view! {
                <p class="offline-message t-label-regular" role="status"><IconView icon=Icon::Offline size=18 /><span>{t(lang, "ct-form-offline", None)}</span></p>
            }.into_any());
        }
        let code = form.failed.get()?;
        let key = match (form.there.get(), code.as_str()) {
            (true, _) => "prj-not-saved",
            (_, "D-503") => "news-not-posted-server",
            _ => "news-not-posted",
        };
        failure(lang, key, Some(code)).map(IntoAny::into_any)
    };
    let media = use_context::<FromMedia>();
    let bringing = RwSignal::new(None::<String>);
    let take = Callback::new(move |id: String| {
        let Some(m) = media else { return };
        bringing.set(Some(id.clone()));
        form.picture_failed.set(None);
        m.take.run((
            id.clone(),
            Callback::new(move |got: Result<web_sys::File, String>| {
                // Closed, or another one chosen, meanwhile.
                if bringing.try_get_untracked().flatten().as_ref() != Some(&id) {
                    return;
                }
                bringing.set(None);
                match got {
                    Ok(f) => {
                        form.choosing.set(false);
                        on_picture.run(f);
                    }
                    Err(code) => form.picture_failed.set(Some(code)),
                }
            }),
        ));
    });
    Effect::new(move |_| {
        if !form.choosing.get() {
            bringing.set(None);
        }
    });
    let top = move || {
        let lang = ui.lang.get();
        if let Some(p) = form.coming.get() {
            return view! { <p class="t-label-regular nws-quiet" role="status">{sending(lang, p)}</p> }.into_any();
        }
        let choose = move |()| {
            form.picture_failed.set(None);
            form.choosing.set(true);
        };
        match form.picture.get() {
            Some(id) => view! {
                <button type="button" class="nws-top-picture" on:click=move |_| choose(())>
                    <span class="nws-thumb"><Top id=id thumbs=files.shown /></span>
                    <span class="nws-top-words">
                        <span class="t-body">{tr("news-picture")}</span>
                        <span class="t-label-regular nws-quiet">{tr("news-picture-change")}</span>
                    </span>
                </button>
            }
            .into_any(),
            None => view! {
                <div><Button label=tr("news-picture-add") kind=ButtonKind::Secondary on_click=Callback::new(move |()| choose(())) /></div>
            }
            .into_any(),
        }
    };
    let options = Signal::derive(move || {
        let lang = ui.lang.get();
        [("anyone", "news-see-all"), ("members", "news-see-members")]
            .map(|(v, k)| SelectOption {
                value: v.into(),
                label: t(lang, k, None),
            })
            .to_vec()
    });
    let heading = tr(if form.there.get_untracked() {
        "news-edit"
    } else {
        "news-new"
    });
    view! {
        <div class="pj-page cb-form nws" class:cb-pane=!phone>
            <nav class="cb-nav" class:cb-nav-phone=phone>
                <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| on_back.run(())) />
                {(!phone).then(button)}
            </nav>
            <h1 class=if phone { "t-large-title" } else { "t-title" }>{heading}</h1>
            <div class="pj-fields">
                {message}
                <TextField label=tr("mee-title") value=form.title error=no_title autocomplete="off" />
                <RichText label=tr("mee-text") value=form.body disabled=form.saving files=Some(files) clips=true />
                {top}
                {move || failure(ui.lang.get(), "news-picture-not-sent", form.picture_failed.get().filter(|_| !form.choosing.get()))}
                <input type="file" hidden accept="image/*" node_ref=input
                    on:change=move |_| if let Some(f) = chosen(input).into_iter().next() { form.choosing.set(false); on_picture.run(f) } />
                <Select label=tr("news-see") options=options value=form.see disabled=form.saving />
            </div>
            {phone.then(|| view! { <div class="pj-foot pj-bar"><div class="pj-foot-row">{button()}</div></div> })}
            <Sheet open=form.choosing title=tr("news-picture")>
                <div class="nws-choose">
                    <Button label=tr("ach-upload") kind=ButtonKind::Secondary on_click=Callback::new(move |()| if let Some(i) = input.get_untracked() { i.click() }) />
                    {move || form.picture.with(Option::is_some).then(|| view! {
                        <Button label=tr("rt-remove-picture") kind=ButtonKind::Quiet on_click=Callback::new(move |()| { form.picture.set(None); form.choosing.set(false); }) />
                    })}
                </div>
                {move || failure(ui.lang.get(), "news-picture-not-sent", form.picture_failed.get())}
                {media.map(|from| view! { <MediaPicker from=from bringing=bringing on_pick=take /> })}
            </Sheet>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posts(n: usize) -> Vec<Post> {
        (0..n)
            .map(|i| Post {
                id: i.to_string(),
                ..Post::default()
            })
            .collect()
    }

    fn ids(v: &[Post]) -> String {
        v.iter().map(|p| p.id.as_str()).collect()
    }

    fn said(l: &Laid) -> (String, String, String) {
        let front = l.front.iter().cloned().collect::<Vec<_>>();
        (ids(&front), ids(&l.rows), ids(&l.older))
    }

    #[test]
    fn what_stands_where() {
        let p = posts(7);
        let at = |open, phone, listed| said(&laid(&p, open, phone, listed));
        let s = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(at(None, true, false), s("0", "123456", ""));
        assert_eq!(at(Some("2"), true, false), s("", "123456", ""));
        assert_eq!(at(None, true, true), s("", "0123456", ""));
        assert_eq!(at(None, false, false), s("0", "1234", "56"));
        assert_eq!(at(Some("2"), false, false), s("0", "1234", "56"));
        // An older one takes the front, and the latest stays in reach.
        assert_eq!(at(Some("6"), false, false), s("6", "01234", "56"));
        assert_eq!(laid(&[], None, true, false), Laid::default());
    }

    #[test]
    fn the_year_only_when_it_is_another() {
        assert_eq!(short(Lang::En, "2026-12-04", "2026-12-09"), "4 Dec");
        assert_eq!(short(Lang::En, "2025-12-04", "2026-12-09"), "4 Dec 2025");
        assert_eq!(front_day(Lang::En, "2026-12-07", "2026-12-09"), "Mon 7 Dec");
    }
}
