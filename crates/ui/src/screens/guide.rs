//! P6.17 The first-year guide (Figma 239:77907; PC 239:78561): four parts, each a page of the
//! club's words, the last one its videos. On PC the part shows beside the list.

use leptos::prelude::*;
use wameedh_supa::club::{Guide as GuidePage, PARTS};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichRead, RowEnd, SkeletonRow,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::club_text::words;
use crate::screens::contacts::{not_loaded, offline_line};
use crate::shared::direction::dir_of;
use crate::shared::load::Load;

#[derive(Clone, Copy)]
pub struct GuideActs {
    /// From a part to the list, from the list to Club.
    pub back: Callback<()>,
    pub open: Callback<&'static str>,
    pub edit: Callback<&'static str>,
    pub retry: Callback<()>,
}

fn caption(part: &str) -> &'static str {
    match part {
        "what" => "clb-what-line",
        "why" => "clb-why-line",
        "when" => "clb-when-line",
        _ => "clb-videos-line",
    }
}

#[component]
pub fn Guide(
    #[prop(into)] state: Signal<Load<GuidePage>>,
    #[prop(into)] part: Signal<Option<&'static str>>,
    acts: GuideActs,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    // On PC something always shows beside the list.
    let shown = Memo::new(move |_| part.get().or((!phone).then_some(PARTS[0])));
    let edits = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(g) if g.edits)));
    let edit = move || {
        let p = shown.get()?;
        edits.get().then(|| view! {
            <Button label=tr("clb-edit") kind=ButtonKind::Quiet on_click=Callback::new(move |_| acts.edit.run(p)) />
        })
    };
    let old = move || {
        let at = loaded_at.get();
        (state.with(|s| matches!(s, Load::Ready(_))) && (offline.get() || at.is_some()))
            .then(|| offline_line(ui.lang.get(), at))
    };
    let waits = move || {
        view! {
            <div role="status" aria-label=tr("clb-loading")>{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
        }
    };
    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => waits().into_any(),
            Load::Error(code) => not_loaded(lang, "clb-guide-not-loaded", code, acts.retry),
            Load::Ready(g) => {
                let rows = PARTS
                    .iter()
                    .map(|p| (*p, words(lang, g.parts.get(*p), p)))
                    // No video yet: only who can add one sees the part.
                    .filter(|(p, w)| *p != "videos" || g.edits || !w.body.is_empty())
                    .map(|(p, w)| view! {
                        <ListRow title=w.title.unwrap_or_default() caption=tr(caption(p)) end=RowEnd::Chevron
                            selected=Signal::derive(move || !phone && shown.get() == Some(p))
                            on_click=Callback::new(move |()| acts.open.run(p)) />
                    })
                    .collect_view();
                view! { <ListCard>{rows}</ListCard> }.into_any()
            }
        }
    };
    let one = move || {
        let p = shown.get()?;
        let lang = ui.lang.get();
        Some(match state.get() {
            Load::Loading => waits().into_any(),
            Load::Error(_) if !phone => ().into_any(),
            Load::Error(code) => not_loaded(lang, "clb-guide-not-loaded", code, acts.retry),
            Load::Ready(g) => {
                let w = words(lang, g.parts.get(p), p);
                let title = w.title.unwrap_or_default();
                let none = w.body.is_empty();
                view! {
                    <header class="gd-head">
                        <h1 class="t-large-title" dir=dir_of(&title)>{title.clone()}</h1>
                        {(!phone).then(|| view! { <span class="ab-edit">{edit}</span> })}
                    </header>
                    {none.then(|| view! { <p class="t-body pj-quiet">{t(lang, "clb-no-videos", None)}</p> })}
                    <RichRead blocks=w.body files=None />
                }
                .into_any()
            }
        })
    };
    if phone {
        let whole = move || match part.get() {
            Some(_) => view! { {old}{one} }.into_any(),
            None => view! {
                <h1 class="t-large-title">{tr("clb-guide")}</h1>
                <p class="t-body pj-quiet">{tr("clb-guide-who")}</p>
                {old}
                {list}
            }
            .into_any(),
        };
        return view! {
            <div class="pj-page gd">
                <nav class="cb-nav cb-nav-phone">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| acts.back.run(())) />
                    {move || part.with(Option::is_some).then(|| view! { {edit} })}
                </nav>
                {whole}
            </div>
        }
        .into_any();
    }
    view! {
        <div class="cb-pane gd gd-pc">
            <div class="gd-parts">
                <h1 class="t-title">{tr("clb-guide")}</h1>
                {old}
                {list}
            </div>
            <article class="gd-part">{one}</article>
        </div>
    }
    .into_any()
}
