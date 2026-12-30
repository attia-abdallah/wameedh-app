//! What a check page shows under its facts (P4.07: 104:4623, 113:17699): what the workshop
//! covered and its repository, then the person's project. The same in P4.08's preview, where
//! nothing opens.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::check_pages::{CheckParts, ShownFile, check_file_url};
use wameedh_supa::session_content::Attached;
use wameedh_supa::text::is_safe_link;

use crate::app::Ui;
use crate::controls::ListCard;
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::certificate_design::said;
use crate::screens::session_files::{caption, is_github, link_name};
use crate::screens::task_words::named;

/// How a certificate is called: its person by their first name, a team by its own.
pub fn called(name: &str, team: bool) -> String {
    if team {
        name.to_string()
    } else {
        first_name(name)
    }
}

/// "Amina", for "Amina's final project".
pub fn first_name(name: &str) -> String {
    name.split_whitespace().next().unwrap_or_default().into()
}

/// A row that opens its address, or only says what it is.
fn row(name: String, line: String, hub: bool, end: Icon, href: Option<String>) -> AnyView {
    let inside = view! {
        {hub.then(|| view! { <span class="row-lead ls-hub"><IconView icon=Icon::GitHub size=20 /></span> })}
        <span class="row-text">
            <span class="row-title t-body" dir="auto">{name}</span>
            {(!line.is_empty()).then(|| view! { <span class="row-caption t-label-regular">{line}</span> })}
        </span>
        <IconView icon=end size=20 />
    };
    match href {
        Some(to) => view! {
            <a class="row row-button ls-file" href=to target="_blank" rel="noopener noreferrer">{inside}</a>
        }
        .into_any(),
        None => view! { <div class="row ls-file">{inside}</div> }.into_any(),
    }
}

fn repo_row(link: &str, line: String, opens: bool) -> AnyView {
    let href = (opens && is_safe_link(link)).then(|| link.to_string());
    row(link_name(link), line, true, Icon::Share, href)
}

/// "Their hand-in, C file, 4 KB".
pub fn file_line(lang: Lang, f: &Attached, theirs: bool) -> String {
    let what = caption(lang, f);
    if !theirs {
        return what;
    }
    said(lang, "ckp-theirs", &[("what", what)])
}

fn file_row(lang: Lang, f: &ShownFile, code: Option<&str>) -> AnyView {
    let line = file_line(lang, &f.of, f.theirs);
    if let Some(link) = &f.of.link {
        let href = (code.is_some() && is_safe_link(link)).then(|| link.clone());
        let name = f.of.name.clone().unwrap_or_else(|| link_name(link));
        return row(name, line, is_github(&f.of), Icon::Share, href);
    }
    let href = code
        .zip(f.of.file.as_deref())
        .map(|(c, id)| check_file_url(c, id));
    let name = f.of.name.clone().unwrap_or_default();
    row(name, line, false, Icon::Export, href)
}

/// `project`: what the person's part is called. `code`: the certificate's, so its files open.
#[component]
pub fn CheckPartsView(
    parts: CheckParts,
    #[prop(into)] project: String,
    #[prop(optional_no_strip)] code: Option<String>,
    /// One for no event: what it is for stands out more (126:23736).
    #[prop(optional)]
    alone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let lang = ui.lang.get();
        let opens = code.is_some();
        let covered = (!parts.covered.is_empty()).then(|| {
            let line = parts
                .covered
                .iter()
                .map(|s| s.trim().to_string())
                .collect::<Vec<_>>();
            let line = line.sentences();
            if line.ends_with(['.', '!', '?', '؟']) {
                line
            } else {
                format!("{line}.")
            }
        });
        let of_workshop = (covered.is_some() || parts.repo.is_some()).then(|| {
            let repo = parts
                .repo
                .as_ref()
                .map(|r| repo_row(r, "GitHub".into(), opens));
            view! {
                <section class="chk-part">
                    <h2 class="t-headline">{t(lang, "ckp-covered", None)}</h2>
                    {covered.map(|c| view! { <p class="chk-line t-body" dir="auto">{c}</p> })}
                    {repo.map(|r| view! { <ListCard>{r}</ListCard> })}
                </section>
            }
        });
        let theirs = parts.project.as_ref().map(|p| {
            let rows = p
                .repo
                .iter()
                .map(|r| {
                    let what = if alone {
                        "GitHub".into()
                    } else {
                        t(lang, "ckp-their-repo", None)
                    };
                    repo_row(r, what, opens)
                })
                .chain(p.files.iter().map(|f| file_row(lang, f, code.as_deref())))
                .collect_view();
            let any = p.repo.is_some() || !p.files.is_empty();
            view! {
                <section class="chk-part">
                    {(!project.is_empty()).then(|| view! { <h2 class=if alone { "t-title" } else { "t-headline" } dir="auto">{project.clone()}</h2> })}
                    {p.text.clone().map(|x| view! { <p class="chk-line t-body" dir="auto">{x}</p> })}
                    {any.then(|| view! { <ListCard>{rows}</ListCard> })}
                </section>
            }
        });
        let tasks = parts
            .tasks
            .iter()
            .map(|k| {
                let rows = k
                    .files
                    .iter()
                    .map(|f| file_row(lang, f, code.as_deref()))
                    .collect::<Vec<_>>();
                view! {
                    <section class="chk-part">
                        <h2 class="t-headline" dir="auto">{named(lang, k.n, &k.title)}</h2>
                        <ListCard>{rows}</ListCard>
                    </section>
                }
            })
            .collect_view();
        view! { {of_workshop}{theirs}{tasks} }
    }
}
