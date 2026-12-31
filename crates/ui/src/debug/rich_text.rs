//! `#rt-*`: formatted text on its own, as Figma draws it on Patterns (406:34859): the board
//! meeting's programme, and the session's text as its readers see it (1238:65035).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::session_content::Limits;
use wameedh_supa::text::{Block, Piece};

use crate::app::Ui;
use crate::controls::{IconButton, RichRead, RichText, TextFiles};
use crate::icons::Icon;
use crate::screens::media::Thumbs;
use crate::screens::video::Originals;

fn p(t: &str) -> Piece {
    Piece {
        t: t.into(),
        ..Piece::default()
    }
}

/// Pictures from the debug album, by their file's name.
pub fn files() -> TextFiles {
    let urls = RwSignal::new(std::collections::HashMap::new());
    let want = Callback::new(move |id: String| {
        let bytes: &[u8] = match id.as_str() {
            "podium" => include_bytes!("../../assets/debug-media/01.jpg"),
            _ => include_bytes!("../../assets/debug-media/circuit.jpg"),
        };
        let u = crate::screens::public_profile::bytes_url(bytes).unwrap_or_default();
        urls.update(|m| {
            m.insert(id, u);
        });
    });
    TextFiles {
        shown: Thumbs { urls, want },
        originals: Originals {
            url: Callback::new(|_| ()),
        },
        send: Callback::new(|_| ()),
        from_link: Callback::new(|_| ()),
        limits: Signal::stored(Limits::default()),
        going: RwSignal::new(0),
        failed: RwSignal::new(None),
    }
}

/// Figma's session 3: how the TMP102 is read. `strong`: its first step in bold.
pub fn i2c(lang: Lang, strong: bool) -> Vec<Block> {
    let ar = lang == Lang::Ar;
    let pick = |en: &'static str, a: &'static str| p(if ar { a } else { en });
    let first = Piece {
        b: strong,
        ..pick("Read register 0", "اقرأ السجل 0")
    };
    let link = Piece {
        href: Some("https://www.ti.com/lit/ds/symlink/tmp102.pdf".into()),
        ..pick("the datasheet", "ورقة البيانات")
    };
    vec![
        Block::P {
            c: vec![pick(
                "The TMP102 answers at 0x48. Three steps:",
                "يجيب TMP102 على العنوان 0x48. ثلاث خطوات:",
            )],
        },
        Block::Ol {
            items: vec![
                vec![first],
                vec![pick(
                    "Multiply by 0.0625 to get °C",
                    "اضرب في 0.0625 لتحصل على °C",
                )],
                vec![pick("Print it on UART", "اطبعه على UART")],
            ],
        },
        Block::Code {
            t: "uint8_t reg = 0x00;\nHAL_I2C_Master_Transmit(&hi2c1,\n  0x48 << 1, &reg, 1, 100);"
                .into(),
        },
        Block::P {
            c: vec![pick("All registers are in ", "كل السجلات في "), link, p(".")],
        },
    ]
}

fn programme(lang: Lang, state: &str) -> Vec<Block> {
    let ar = lang == Lang::Ar;
    let pick = |en: &'static str, a: &'static str| vec![p(if ar { a } else { en })];
    let about = Block::P {
        c: pick("What we talk about:", "ما سنتحدث عنه:"),
    };
    let who = Block::P {
        c: pick("Who brings what:", "من يُحضر ماذا:"),
    };
    let list = |n: usize| Block::Ol {
        items: [
            pick("Embedded Systems results", "نتائج الأنظمة المدمجة"),
            pick("Roboko trip budget", "ميزانية رحلة Roboko"),
            pick("3D printer rules", "قواعد الطابعة ثلاثية الأبعاد"),
        ]
        .into_iter()
        .take(n)
        .collect(),
    };
    let table = |last: Vec<Piece>| Block::Table {
        rows: vec![
            vec![pick("Who", "من"), pick("Brings", "يُحضر")],
            vec![pick("Yanis", "يانيس"), pick("Bus prices", "أسعار الحافلة")],
            vec![pick("Bilal", "بلال"), last],
        ],
    };
    match state {
        "gif" => vec![
            Block::P {
                c: pick("How the line follower turns:", "كيف ينعطف روبوت تتبّع الخط:"),
            },
            Block::Picture {
                file: "circuit".into(),
                name: None,
                gif: true,
            },
            Block::P {
                c: pick("It slows down before each turn.", "يبطئ قبل كل منعطف."),
            },
        ],
        "addpicture" => vec![about, list(2)],
        "addtable" => vec![who],
        "table" => vec![who, table(Vec::new())],
        "link" => {
            let link = Piece {
                href: Some("https://wameedh.tech/guides/printer".into()),
                ..p(if ar {
                    "دليل الطابعة"
                } else {
                    "printer guide"
                })
            };
            let (a, b) = if ar {
                ("القواعد في ", "؛ اقرأه قبل الطباعة.")
            } else {
                ("Rules are in the ", "; read it before printing.")
            };
            vec![Block::P {
                c: vec![p(a), link, p(b)],
            }]
        }
        "notread" => vec![about],
        _ => vec![
            about,
            list(3),
            table(pick("Printer log", "سجل الطابعة")),
            Block::Picture {
                file: "podium".into(),
                name: Some(
                    if ar {
                        "منصة العام الماضي، لخطة الرحلة"
                    } else {
                        "Last year\u{2019}s podium, for the trip plan"
                    }
                    .into(),
                ),
                gif: false,
            },
        ],
    }
}

#[component]
pub fn RichTextPreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let start = match state.as_str() {
        "table" => Some("table"),
        "link" => Some("link"),
        "addpicture" => Some("add-picture"),
        s if s.starts_with("media") => Some("from-media"),
        "addtable" => Some("add-table"),
        "notread" => Some("not-read"),
        _ => None,
    };
    provide_context(crate::screens::from_media::sample(&state));
    let (title, label) = if lang == Lang::Ar {
        ("اجتماع المكتب، 14 ديسمبر", "البرنامج")
    } else {
        ("Board meeting, 14 Dec", "Programme")
    };
    let body = if state == "read" || state == "readall" {
        let mut blocks = i2c(lang, false);
        if state == "readall" {
            blocks.extend(programme(lang, "lists"));
            blocks.extend(programme(lang, "gif"));
            blocks.push(Block::Video {
                file: "v".into(),
                name: Some("turn.mp4".into()),
            });
            blocks.push(Block::Unknown);
        }
        view! { <RichRead blocks=blocks files=Some(files()) /> }.into_any()
    } else {
        let value = RwSignal::new(programme(lang, &state));
        view! {
            <RichText label=label value=value files=Some(files()) start=start />
            // What would be saved, for tools/editor.mjs.
            <output id="blocks" hidden>{move || serde_json::to_string(&value.get()).unwrap_or_default()}</output>
        }
        .into_any()
    };
    view! {
        <div class="wb wb-phone ws">
            <nav class="auth-nav give-nav">
                <IconButton icon=Icon::Back label="Back" on_click=Callback::new(|_| ()) />
            </nav>
            <h2 class="t-large-title wb-title">{title}</h2>
            {body}
        </div>
    }
}
