//! A picture for a text, out of Media (Formatted text, "from Media": phone 1397:57921, none
//! yet 1397:57996). The text gets a copy of its own: what happens to the picture in Media
//! later, hidden or deleted, changes nothing in the text.

use leptos::prelude::*;
use wameedh_supa::media::Tile;

use crate::app::Ui;
use crate::i18n::t;
use crate::screens::media::{MediaTile, NearEnd, Thumbs};
use crate::shared::load::{Load, load_error};

/// The file of a picture, or why it couldn't be had.
pub type Taken = Callback<Result<web_sys::File, String>>;

/// Media's pictures, for whoever writes a text. Provided by Media; without it the sheet has
/// no "From Media".
#[derive(Clone, Copy)]
pub struct FromMedia {
    pub state: RwSignal<Load<Vec<Tile>>>,
    /// Reads them again.
    pub load: Callback<()>,
    pub thumbs: Thumbs,
    pub take: Callback<(String, Taken)>,
}

/// The picture as a file, its kind read from its first bytes.
pub fn picture_file(bytes: &[u8]) -> Option<web_sys::File> {
    let (kind, name) = kind_of(bytes)?;
    let options = web_sys::FilePropertyBag::new();
    options.set_type(kind);
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    web_sys::File::new_with_u8_array_sequence_and_options(&parts, name, &options).ok()
}

fn kind_of(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    match bytes {
        [0xff, 0xd8, 0xff, ..] => Some(("image/jpeg", "picture.jpg")),
        [0x89, b'P', b'N', b'G', ..] => Some(("image/png", "picture.png")),
        [b'G', b'I', b'F', b'8', ..] => Some(("image/gif", "picture.gif")),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some(("image/webp", "picture.webp")),
        _ => None,
    }
}

/// How many are drawn at first, and again each time the end comes near.
const MORE: usize = 60;

#[component]
pub fn MediaPicker(
    from: FromMedia,
    /// The one being brought.
    #[prop(into)]
    bringing: Signal<Option<String>>,
    on_pick: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let shown = RwSignal::new(MORE);
    from.load.run(());
    let pictures = Memo::new(move |_| {
        from.state.with(|s| match s {
            Load::Ready(v) => v
                .iter()
                .filter(|x| x.kind == "picture" && !x.hidden)
                .cloned()
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        })
    });
    let tile = move |x: Tile| {
        let id = StoredValue::new(x.id.clone());
        let on = Memo::new(move |_| bringing.with(|b| id.with_value(|id| b.as_ref() == Some(id))));
        view! {
            <button type="button" class="fm-pick" aria-busy=move || on.get().then_some("true")
                disabled=move || bringing.with(Option::is_some)
                on:click=move |_| on_pick.run(id.get_value())>
                <MediaTile tile=x thumbs=from.thumbs />
            </button>
        }
    };
    move || {
        let lang = ui.lang.get();
        match from.state.with(|s| match s {
            Load::Loading => Load::Loading,
            Load::Error(code) => Load::Error(code.clone()),
            Load::Ready(_) => Load::Ready(()),
        }) {
            Load::Loading => view! {
                <div class="mp-wall fm-wall" aria-busy="true">
                    {(0..9).map(|_| view! { <span class="mp-square"></span> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) => load_error(lang, "fm-not-loaded", code, from.load),
            Load::Ready(()) if pictures.with(Vec::is_empty) => view! {
                <p class="t-body fm-none">{t(lang, "fm-none", None)}</p>
            }
            .into_any(),
            Load::Ready(()) => view! {
                <div class="mp-wall fm-wall">
                    <For each=move || pictures.with(|v| v.iter().take(shown.get()).cloned().collect::<Vec<_>>())
                        key=|x| x.id.clone() children=tile />
                    {move || (shown.get() < pictures.with(Vec::len)).then(|| {
                        let more = Callback::new(move |()| {
                            shown.try_update(|n| *n += MORE);
                        });
                        view! { <NearEnd on_near=more /> }
                    })}
                </div>
            }
            .into_any(),
        }
    }
}

/// The debug album's pictures.
#[cfg(debug_assertions)]
pub fn sample(state: &str) -> FromMedia {
    use crate::screens::media::debug_thumbs;
    let tiles = (1..=9).map(|n| Tile {
        id: format!("{n}.fm{n}"),
        kind: "picture".into(),
        seconds: None,
        session: None,
        album: None,
        size: None,
        by: None,
        rating: None,
        hidden: false,
        people: Vec::new(),
    });
    FromMedia {
        state: RwSignal::new(match state {
            "medialoading" => Load::Loading,
            "mediaerror" => Load::Error("D-503".into()),
            "medianone" => Load::Ready(Vec::new()),
            _ => Load::Ready(tiles.collect()),
        }),
        load: Callback::new(|()| ()),
        thumbs: debug_thumbs(),
        take: Callback::new(|(_, done): (String, Taken)| done.run(Err("F-500".into()))),
    }
}

#[cfg(test)]
mod tests {
    use super::kind_of;

    #[test]
    fn a_picture_says_what_it_is() {
        assert_eq!(kind_of(&[0xff, 0xd8, 0xff, 0xe0]).unwrap().0, "image/jpeg");
        assert_eq!(kind_of(b"\x89PNG\r\n").unwrap().0, "image/png");
        assert_eq!(kind_of(b"RIFF0000WEBPVP8 ").unwrap().0, "image/webp");
        assert_eq!(kind_of(b"RIFF0000WAVEfmt "), None);
        assert_eq!(kind_of(b"{\"code\":\"M-404\"}"), None);
    }
}
