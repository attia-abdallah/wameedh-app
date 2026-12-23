//! Settings' own pages: Fonts (P0.44) and Upload limits (P5.14).

use super::{Nav, Screen};
use crate::screens::fonts::{Fonts, FontsState, upload_font};
use crate::screens::upload_limits::{LimitsNote, LimitsState, UploadLimitsScreen};
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub fonts_open: RwSignal<bool>,
    pub fonts_screen: Screen,
    pub md_limits: RwSignal<bool>,
    pub open_fonts: Callback<()>,
    pub open_md_limits: Callback<()>,
    pub open_ul: Callback<()>,
    pub ul_open: RwSignal<bool>,
    pub ul_screen: Callback<(bool, bool), AnyView>,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        pc,
        pc_section,
        ..
    } = nav;
    let fonts_open = RwSignal::new(false);
    let fonts_settings = RwSignal::new(wameedh_supa::fonts::FontSettings::default());
    let fonts_state = RwSignal::new(FontsState::Idle);
    let load_fonts = move || {
        leptos::task::spawn_local(async move {
            if let Some(supa) = crate::session::supa()
                && let Ok(f) = supa.font_settings().await
            {
                fonts_settings.set(f);
            }
        });
    };
    let fonts_upload = Callback::new(
        move |(file, scripts, kinds): (web_sys::File, Vec<String>, Vec<String>)| {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                fonts_state.set(FontsState::UploadFailed(file.name(), "D-503".into()));
                return;
            };
            upload_font(
                supa,
                s,
                file,
                (scripts, kinds),
                fonts_state,
                Callback::new(move |_| load_fonts()),
            );
        },
    );
    let fonts_save = move |reset: bool, choices: Vec<wameedh_supa::fonts::FontChoice>| {
        fonts_state.set(FontsState::Applying);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                fonts_state.set(FontsState::ApplyFailed("D-503".into()));
                return;
            };
            let done = if reset {
                supa.reset_fonts(&s).await
            } else {
                supa.save_fonts(&s, &choices).await
            };
            match done {
                Ok(()) => {
                    fonts_state.set(FontsState::Applied);
                    load_fonts();
                }
                Err(code) => fonts_state.set(FontsState::ApplyFailed(code.as_str().into())),
            }
        });
    };
    let fonts_apply = Callback::new(move |choices| fonts_save(false, choices));
    let fonts_reset = Callback::new(move |_| fonts_save(true, Vec::new()));
    // Upload limits, opened from the same menu.
    let md_limits = RwSignal::new(false);
    let ul_open = RwSignal::new(false);
    let ul_state = RwSignal::new(LimitsState::Loading);
    let ul_space = RwSignal::new(None::<wameedh_supa::limits::DriveSpace>);
    let ul_note = RwSignal::new(None::<LimitsNote>);
    let ul_busy = RwSignal::new(false);
    let load_ul = move || {
        ul_state.set(LimitsState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                ul_state.set(LimitsState::Error("D-503".into()));
                return;
            };
            match supa.upload_limits(&s).await {
                Ok(l) => ul_state.set(LimitsState::Ready(l)),
                Err(code) => ul_state.set(LimitsState::Error(code.as_str().into())),
            }
            // The limits work without it: the line just isn't there.
            if let Ok(d) = supa.drive_space(&s).await {
                ul_space.set(Some(d));
            }
        });
    };
    // Leaving Settings closes it, as it does Fonts.
    Effect::new(move |prev: Option<&'static str>| {
        let now = pc_section.get();
        if prev.is_some_and(|p| p == "settings" && now != "settings") {
            ul_open.set(false);
        }
        now
    });
    let ul_save = Callback::new(move |l: wameedh_supa::limits::UploadLimits| {
        ul_busy.set(true);
        ul_note.set(None);
        leptos::task::spawn_local(async move {
            let done = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.save_upload_limits(&s, &l).await,
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            ul_note.set(Some(match done {
                Ok(()) => LimitsNote::Saved,
                Err(code) => LimitsNote::Failed(code.as_str().into()),
            }));
            ul_busy.set(false);
        });
    });
    let open_md_limits = Callback::new(move |_: ()| {
        ul_note.set(None);
        md_limits.set(true);
        load_ul();
    });
    let ul_screen = move |phone: bool, from_media: bool| {
        let edits = account
            .powers
            .with_untracked(|p| p.get("media_settings").edit);
        view! {
            <UploadLimitsScreen state=ul_state space=ul_space note=ul_note busy=ul_busy can_edit=edits phone=phone from_media=from_media
                on_save=ul_save on_retry=Callback::new(move |_| load_ul())
                on_back=Callback::new(move |_| if from_media { md_limits.set(false) } else { ul_open.set(false) }) />
        }
    };
    let open_fonts = Callback::new(move |_: ()| {
        if pc.get_untracked() {
            pc_section.set("settings");
        }
        fonts_state.set(FontsState::Idle);
        ul_open.set(false);
        fonts_open.set(true);
        load_fonts();
    });
    let open_ul = Callback::new(move |_: ()| {
        if pc.get_untracked() {
            pc_section.set("settings");
        }
        fonts_open.set(false);
        ul_note.set(None);
        ul_open.set(true);
        load_ul();
    });
    let fonts_screen = move |phone: bool| {
        view! {
            <Fonts settings=fonts_settings.into() state=fonts_state phone=phone
                                    on_upload=fonts_upload on_apply=fonts_apply on_reset=fonts_reset
                                    on_back=Callback::new(move |_| fonts_open.set(false)) />
        }
    };
    Section {
        fonts_open,
        fonts_screen: Callback::new(move |phone| fonts_screen(phone).into_any()),
        md_limits,
        open_fonts,
        open_md_limits,
        open_ul,
        ul_open,
        ul_screen: Callback::new(move |(phone, from_media)| {
            ul_screen(phone, from_media).into_any()
        }),
    }
}
