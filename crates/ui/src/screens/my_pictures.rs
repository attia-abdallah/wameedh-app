//! P8.10 Your pictures and videos (phone 375:60514, PC 375:60698; R127): everything someone
//! is tagged in and may see, by album, newest first; all of it, or only the pictures or the
//! videos. From Me, whose row doesn't show while there is nothing.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::media::{MyAlbum, Tile};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::deleting::{Choosing, SelectBar, left};
use crate::screens::media::{MediaTile, Thumbs, how_many, kind_name};
use crate::shared::load::Load;

pub type MyPicturesState = Load<Vec<MyAlbum>>;

/// "38 pictures and 3 videos"; none while nothing is there.
pub fn my_count(lang: Lang, all: &[MyAlbum]) -> Option<String> {
    let of = |kind: &str| {
        let items = all.iter().flat_map(|a| &a.items);
        items.filter(|x| x.kind == kind).count() as u32
    };
    how_many(lang, of("picture"), of("video"))
}

/// "Sat 12 Dec", "15 to 17 Jan", "28 Dec to 3 Jan"; the year only when it isn't this one.
fn days(lang: Lang, first: Day, last: Day, today: &str) -> String {
    let this_year = |d: Day| today.get(..4) == Some(d.year.to_string().as_str());
    if first == last {
        return if this_year(last) {
            last.short_with_weekday(lang)
        } else {
            last.format_with_weekday(lang)
        };
    }
    let short = |d: Day| {
        let full = d.format(lang);
        full.strip_suffix(&format!(" {}", d.year))
            .unwrap_or(&full)
            .to_string()
    };
    let from = match (first.year == last.year, first.month == last.month) {
        (true, true) => first.day.to_string(),
        (true, false) => short(first),
        _ => first.format(lang),
    };
    let to = if this_year(last) && first.year == last.year {
        short(last)
    } else {
        last.format(lang)
    };
    let mut a = FluentArgs::new();
    a.set("from", from);
    a.set("to", to);
    t(lang, "mp-days", Some(&a))
}

/// "Workshop, session 3, Tue 2 Mar"; a folder has no day of its own.
fn album_line(lang: Lang, a: &MyAlbum, today: &str) -> String {
    let kind = kind_name(lang, &a.kind);
    if a.kind == "folder" {
        return kind;
    }
    let kind = match a.n {
        Some(n) => {
            let mut args = FluentArgs::new();
            args.set("name", kind);
            args.set("n", n);
            t(lang, "mu-place", Some(&args))
        }
        None => kind,
    };
    match (Day::parse(&a.first), Day::parse(&a.last)) {
        (Some(first), Some(last)) => {
            format!(
                "{kind}{}{}",
                t(lang, "rv-comma", None),
                days(lang, first, last, today)
            )
        }
        _ => kind,
    }
}

/// What shows: everything, or one kind.
const SHOWS: [(&str, &str); 3] = [
    ("", "md-all-media"),
    ("picture", "mf-pictures"),
    ("video", "mf-videos"),
];

#[component]
pub fn MyPictures(
    #[prop(into)] state: Signal<MyPicturesState>,
    phone: bool,
    /// Kept while a picture is looked at.
    shows: RwSignal<&'static str>,
    #[prop(into)] today: String,
    thumbs: Thumbs,
    /// A picture, and all those shown with it.
    on_open: Callback<(String, Vec<String>)>,
    /// The picture just looked at: the page opens where it is.
    #[prop(optional_no_strip)]
    last: Option<String>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    let all = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(v) => v
                .iter()
                .cloned()
                .map(|mut a| {
                    a.items = left(a.items);
                    a
                })
                .filter(|a| !a.items.is_empty())
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        })
    });
    // Nothing to choose between when there is only one kind.
    let both = Memo::new(move |_| {
        all.with(|v| {
            let has = |kind: &str| v.iter().flat_map(|a| &a.items).any(|x| x.kind == kind);
            has("picture") && has("video")
        })
    });
    let shown = Memo::new(move |_| {
        let kind = shows.get();
        let mut v = all.get();
        if both.get() && !kind.is_empty() {
            for a in &mut v {
                a.items.retain(|x| x.kind == kind);
            }
            v.retain(|a| !a.items.is_empty());
        }
        v
    });
    let ids = Signal::derive(move || {
        shown.with(|v| {
            v.iter()
                .flat_map(|a| a.items.iter().map(|x| x.id.clone()))
                .collect::<Vec<_>>()
        })
    });
    if let Some(id) = last {
        request_animation_frame(move || {
            if let Ok(Some(e)) =
                document().query_selector(&format!(".mp-wall [data-item=\"{id}\"]"))
            {
                e.scroll_into_view_with_bool(false);
            }
        });
    }
    let tile = move |x: Tile| {
        let (id, item) = (x.id.clone(), x.id.clone());
        view! {
            <button type="button" class="md-open" data-item=item
                on:click=move |_| on_open.run((id.clone(), ids.get_untracked()))>
                <MediaTile tile=x thumbs=thumbs />
            </button>
        }
    };
    let bar = move || {
        let count = shown.with(|v| my_count(ui.lang.get(), v))?;
        Some(view! {
            <div class="mp-bar">
                <p class="t-body" role="status">{count}</p>
                {both.get().then(|| view! {
                    <div class="views" role="group" aria-label=tr("mp-title")>
                        {SHOWS.map(|(kind, key)| view! {
                            <button type="button" class="view t-label"
                                aria-pressed=move || if shows.get() == kind { "true" } else { "false" }
                                on:click=move |_| shows.set(kind)>{tr(key)}</button>
                        }).collect_view()}
                    </div>
                })}
            </div>
        })
    };
    let body = move || {
        match state.get() {
        Load::Loading => view! {
            <div class="mp-loading" role="status" aria-label=tr("md-loading")>
                {(0..3).map(|_| view! {
                    <div class="mp-wall">{(0..3).map(|_| view! { <span class="mp-square"></span> }).collect_view()}</div>
                }).collect_view()}
            </div>
        }
        .into_any(),
        Load::Error(code) => {
            let lang = ui.lang.get();
            // Without a connection it says to check it.
            let key = if code == "D-503" { "mp-error-offline" } else { "mp-error" };
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(lang, key, Some(&a))}</span>
                </p>
                <div><Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry /></div>
            }
            .into_any()
        }
        // Reached by its address only: Me has no row for it.
        Load::Ready(_) if all.with(Vec::is_empty) => view! {
            <StateBlock icon=Icon::Workshop title=tr("mp-none") body="" />
        }
        .into_any(),
        Load::Ready(_) => {
            let lang = ui.lang.get();
            shown.get().into_iter().map(|a| {
                let line = today.with_value(|d| album_line(lang, &a, d));
                view! {
                    <section class="mp-album">
                        <div class="mp-head">
                            <h2 class="t-headline">{a.name}</h2>
                            <p class="t-caption">{line}</p>
                        </div>
                        <div class="mp-wall">{a.items.into_iter().map(tile).collect_view()}</div>
                    </section>
                }
            }).collect_view().into_any()
        }
    }
    };
    let choosing = Choosing {
        on: RwSignal::new(false),
        picked: RwSignal::new(Vec::new()),
    };
    let back =
        move || view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /> };
    view! {
        <section class="mp" class:mp-pc=!phone>
            {if phone {
                view! {
                    <nav class="auth-nav">{back()}</nav>
                    <h1 class="t-large-title mp-title">{tr("mp-title")}</h1>
                }.into_any()
            } else {
                view! {
                    <div class="mp-title-row">{back()}<h1 class="t-large-title mp-title">{tr("mp-title")}</h1></div>
                }.into_any()
            }}
            {bar}
            {body}
            // One opened from here and deleted: Undo.
            <SelectBar choosing=choosing phone=phone edits=false />
        </section>
    }
}

/// Debug pages: Figma's three albums, at `#my-pictures-{full,videos,loading,error,none}`.
#[cfg(debug_assertions)]
pub(crate) fn debug_mine() -> Vec<MyAlbum> {
    let album =
        |kind: &str, name: &str, n: Option<u32>, first: &str, last: &str, items: &[(&str, u32)]| {
            MyAlbum {
                album: name.into(),
                kind: kind.into(),
                name: name.into(),
                n,
                first: first.into(),
                last: last.into(),
                items: items
                    .iter()
                    .map(|(id, s)| Tile {
                        id: (*id).into(),
                        kind: if *s > 0 { "video" } else { "picture" }.into(),
                        seconds: (*s > 0).then_some(*s),
                        ..Default::default()
                    })
                    .collect(),
            }
        };
    let day = "2027-03-02";
    vec![
        album(
            "workshop",
            "Embedded Systems",
            Some(3),
            day,
            day,
            &[("4.m0", 0), ("7.m1", 128), ("12.m2", 0)],
        ),
        album(
            "event",
            "Hack It 2027",
            None,
            "2027-01-15",
            "2027-01-17",
            &[
                ("15.m3", 0),
                ("16.m4", 42),
                ("3.m5", 0),
                ("18.m6", 0),
                ("20.m7", 0),
            ],
        ),
        album(
            "competition",
            "Roboko 2026",
            None,
            "2026-12-12",
            "2026-12-12",
            &[("1.m8", 0), ("2.m9", 75), ("6.m10", 0), ("9.m11", 0)],
        ),
    ]
}

#[cfg(debug_assertions)]
#[component]
pub fn MyPicturesPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let pc = use_pc();
    crate::screens::deleting::debug_deleting(None);
    let thumbs = crate::screens::media::debug_thumbs();
    let none = Callback::new(|_| ());
    let of = match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        "none" => Load::Ready(Vec::new()),
        _ => Load::Ready(debug_mine()),
    };
    let shows = RwSignal::new(if state == "videos" { "video" } else { "" });
    let of = StoredValue::new(of);
    let one = move |phone: bool| {
        view! {
            <MyPictures state=Signal::derive(move || of.get_value()) phone=phone shows=shows today="2027-03-10"
                thumbs=thumbs on_open=Callback::new(|_| ()) on_retry=none on_back=none />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || one(true)>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("me")>{one(false)}</PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_say_only_what_they_need() {
        let d = |s: &str| Day::parse(s).unwrap();
        let en = |a: &str, b: &str| days(Lang::En, d(a), d(b), "2027-03-10");
        assert_eq!(en("2027-03-02", "2027-03-02"), "Tue 2 Mar");
        assert_eq!(en("2026-12-12", "2026-12-12"), "Sat 12 Dec 2026");
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(plain(en("2027-01-15", "2027-01-17")), "15 to 17 Jan");
        assert_eq!(plain(en("2027-01-30", "2027-02-02")), "30 Jan to 2 Feb");
        assert_eq!(
            plain(en("2026-12-30", "2027-01-02")),
            "30 Dec 2026 to 2 Jan 2027"
        );
        assert_eq!(plain(en("2026-10-04", "2026-10-06")), "4 to 6 Oct 2026");
    }
}
