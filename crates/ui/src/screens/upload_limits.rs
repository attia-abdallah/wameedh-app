//! P5.14 Upload limits (phone 381:33505 to 381:33713, PC 381:33745; R130), from
//! Media's ⋯ menu, beside the albums on PC (24 Dec). One limit for pictures and one for videos, each off or a size in
//! MB or GB; the line and the bar above say how full the club Drive is, to size them. A limit only
//! applies to new uploads. For the media settings power; its view part reads only.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::limits::{DriveSpace, Limit, UploadLimits};

use crate::app::Ui;
use crate::controls::{Button, ListCard, Select, SelectOption, SkeletonRow, Switch, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::PaneHead;
use crate::shared::load::{Load, load_error};

pub type LimitsState = Load<UploadLimits>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitsNote {
    Saved,
    Failed(String),
}

/// A size as typed: "25", "1.5" or "1,5". Nothing for zero, words or an empty box.
pub fn size_typed(s: &str) -> Option<f64> {
    let n: f64 = s.trim().replace(',', ".").parse().ok()?;
    (n.is_finite() && (0.01..=99_999.0).contains(&n)).then_some((n * 100.0).round() / 100.0)
}

/// Bytes as GB with one decimal at most: "38.4", "100"; a comma in French.
fn gb(lang: Lang, bytes: u64) -> String {
    let n = (bytes as f64 / 1024f64.powi(3) * 10.0).round() / 10.0;
    let s = n.to_string();
    if lang == Lang::Fr {
        s.replace('.', ",")
    } else {
        s
    }
}

/// "Club Drive: 38.4 of 100 GB used".
pub fn drive_line(lang: Lang, d: DriveSpace) -> String {
    let mut a = FluentArgs::new();
    a.set("used", gb(lang, d.used));
    match d.total {
        Some(total) => {
            a.set("total", gb(lang, total));
            t(lang, "ul-drive", Some(&a))
        }
        None => t(lang, "ul-drive-used", Some(&a)),
    }
}

/// How full the Drive is, in percent; nothing when Google gives no total.
fn percent(d: DriveSpace) -> Option<f64> {
    let total = d.total.filter(|t| *t > 0)?;
    Some((d.used as f64 / total as f64 * 1000.0).round().min(1000.0) / 10.0)
}

/// One kind's switch, size and unit while they are edited.
#[derive(Clone, Copy)]
struct Edit {
    on: RwSignal<bool>,
    size: RwSignal<String>,
    unit: RwSignal<String>,
}

impl Edit {
    fn new(l: &Limit) -> Self {
        Self {
            on: RwSignal::new(l.limited),
            size: RwSignal::new(l.size.map(|n| n.to_string()).unwrap_or_default()),
            unit: RwSignal::new(l.unit.clone()),
        }
    }
    fn wrong(self) -> bool {
        self.on.get() && self.size.with(|s| size_typed(s).is_none())
    }
    fn limit(self) -> Limit {
        Limit {
            limited: self.on.get_untracked(),
            size: self.size.with_untracked(|s| size_typed(s)),
            unit: self.unit.get_untracked(),
        }
    }
}

#[component]
fn LimitPart(
    title: &'static str,
    edit: Edit,
    tried: RwSignal<bool>,
    can_edit: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let units = Signal::derive(move || {
        ["MB", "GB"]
            .map(|u| SelectOption {
                value: u.to_string(),
                label: t(
                    ui.lang.get(),
                    if u == "MB" { "ul-mb" } else { "ul-gb" },
                    None,
                ),
            })
            .to_vec()
    });
    let error = Signal::derive(move || {
        (tried.get() && edit.wrong()).then(|| t(ui.lang.get(), "ul-no-size", None))
    });
    view! {
        <div class="ul-part">
            <div class="ul-switch">
                <span class="t-body">{tr(title)}</span>
                <Switch on=edit.on label=tr(title) disabled=Signal::stored(!can_edit) />
            </div>
            <Show when=move || edit.on.get()>
                <fieldset class="ul-size" disabled=!can_edit>
                    <TextField label=tr("ul-largest") value=edit.size error=error inputmode="decimal" autocomplete="off" />
                    <Select label=tr("ul-unit") options=units value=edit.unit />
                </fieldset>
            </Show>
        </div>
    }
}

#[component]
pub fn UploadLimitsScreen(
    #[prop(into)] state: Signal<LimitsState>,
    #[prop(into)] space: Signal<Option<DriveSpace>>,
    note: RwSignal<Option<LimitsNote>>,
    #[prop(into)] busy: Signal<bool>,
    can_edit: bool,
    phone: bool,
    on_save: Callback<UploadLimits>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// Save was already pressed (debug page only): the empty size shows its error.
    #[prop(optional)]
    pressed: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let tried = RwSignal::new(pressed);

    let form = move |l: UploadLimits| {
        let (pictures, videos) = (Edit::new(&l.pictures), Edit::new(&l.videos));
        let save = Callback::new(move |_| {
            tried.set(true);
            if untrack(|| pictures.wrong() || videos.wrong()) {
                return;
            }
            on_save.run(UploadLimits {
                pictures: pictures.limit(),
                videos: videos.limit(),
            });
        });
        view! {
            <ListCard>
                <LimitPart title="ul-pictures" edit=pictures tried=tried can_edit=can_edit />
                <LimitPart title="ul-videos" edit=videos tried=tried can_edit=can_edit />
            </ListCard>
            {can_edit.then(|| view! {
                <div class:ul-bar=phone><Button label=tr("np-save") busy=busy on_click=save /></div>
            })}
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            LimitsState::Loading => view! {
                <ListCard>{(0..2).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard>
            }
            .into_any(),
            LimitsState::Error(code) => load_error(lang, "ul-error", code, on_retry),
            LimitsState::Ready(l) => untrack(|| form(l)).into_any(),
        }
    };
    let banner = move || {
        let lang = ui.lang.get();
        note.get().map(|n| match n {
            LimitsNote::Saved => view! {
                <p class="form-message form-message-success ul-note t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{t(lang, "ul-saved", None)}</span>
                </p>
            }
            .into_any(),
            LimitsNote::Failed(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{t(lang, "np-failed", Some(&a))}</span>
                    </p>
                }
                .into_any()
            }
        })
    };
    view! {
        <section class=if phone { "ul ul-phone" } else { "ul md-album md-album-pc" }>
            <PaneHead title=tr("ul-title") phone=phone on_back=on_back />
            {banner}
            {move || space.get().map(|d| view! {
                <p class="t-body ul-drive">{drive_line(ui.lang.get(), d)}</p>
                {percent(d).map(|p| view! {
                    <div class="ul-used" aria-hidden="true"><span style=format!("inline-size:{p}%")></span></div>
                })}
            })}
            {body}
        </section>
    }
}

/// Debug page `#ul-{full,both,nosize,saved,none,loading,error,failed}`: Figma's 38.4 of 100 GB.
#[cfg(debug_assertions)]
#[component]
pub fn UploadLimitsPreview(state: String) -> impl IntoView {
    let both = matches!(state.as_str(), "both" | "nosize");
    let limits = UploadLimits {
        pictures: Limit {
            limited: both,
            size: (state != "nosize").then_some(25.0),
            unit: "MB".into(),
        },
        videos: Limit {
            limited: state != "none",
            size: Some(1.0),
            unit: "GB".into(),
        },
    };
    let st = StoredValue::new(match state.as_str() {
        "loading" => LimitsState::Loading,
        "error" => LimitsState::Error("D-500".into()),
        _ => LimitsState::Ready(limits),
    });
    let note = StoredValue::new(match state.as_str() {
        "saved" => Some(LimitsNote::Saved),
        "failed" => Some(LimitsNote::Failed("D-500".into())),
        _ => None,
    });
    let pressed = state == "nosize";
    let gib = 1024f64.powi(3);
    let space = DriveSpace {
        used: (38.4 * gib) as u64,
        total: Some((100.0 * gib) as u64),
    };
    let screen = move |phone: bool| {
        view! {
            <UploadLimitsScreen state=st.get_value() space=Some(space) note=RwSignal::new(note.get_value())
                busy=false can_edit=true phone=phone pressed=pressed on_save=Callback::new(|_| ())
                on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
        }
    };
    view! {
        <crate::screens::media::MediaPreview state="full".into() album=false
            pane=Some(Callback::new(move |phone| screen(phone).into_any())) />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_a_number_over_zero() {
        assert_eq!(size_typed("25"), Some(25.0));
        assert_eq!(size_typed(" 1,5 "), Some(1.5));
        for s in ["", "0", "-3", "big", "inf"] {
            assert_eq!(size_typed(s), None, "{s}");
        }
    }

    #[test]
    fn the_drive_line_reads_in_gb() {
        let g = 1024u64.pow(3);
        let d = DriveSpace {
            used: g * 384 / 10,
            total: Some(100 * g),
        };
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(
            plain(drive_line(Lang::En, d)),
            "Club Drive: 38.4 of 100 GB used"
        );
        assert_eq!(percent(d), Some(38.4));
        assert_eq!(percent(DriveSpace { total: None, ..d }), None);
        assert_eq!(
            plain(drive_line(Lang::Fr, d)),
            "Drive du club\u{a0}: 38,4 sur 100 Go utilisés"
        );
    }
}
