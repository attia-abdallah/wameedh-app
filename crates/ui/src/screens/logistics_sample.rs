//! What the debug pages of Logistics show: Figma's sample items (P9.01, P9.02) and the design's
//! stand-in photos, inside the shell.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::logistics::{Category, Event, Field, Happened, Holder, Inventory, Item};

use crate::screens::media::Thumbs;
use crate::screens::shell::{PcShell, PhoneShell, TabId, Tool, Who, use_pc};

pub fn inventory(lang: Lang, state: &str) -> Inventory {
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let category = |code: &str, name: String| Category {
        id: code.into(),
        code: code.into(),
        name,
    };
    let categories = vec![
        category(
            "MCU",
            say("Microcontrollers", "Microcontrôleurs", "المتحكمات الدقيقة"),
        ),
        category("MOT", say("Motors", "Moteurs", "المحركات")),
        category(
            "DSP",
            say("Output and display", "Affichage", "الإخراج والعرض"),
        ),
        category("PWR", say("Power", "Alimentation", "التغذية")),
        category("SEN", say("Sensors", "Capteurs", "الحساسات")),
    ];
    let board = say(
        "ATmega328P board, 5 V. Comes with its USB cable.",
        "Carte ATmega328P, 5 V. Fournie avec son câble USB.",
        "لوحة ATmega328P، \u{200f}5 V. تأتي مع كابل USB.",
    );
    // Code, name, in the cabinet, lent, its photo's number.
    let nano = 1;
    let mut rows: Vec<(&str, String, u32, u32, &str)> = vec![
        ("MCU-001", "Arduino Uno".into(), 12, 3, "4"),
        ("MCU-002", "ESP32".into(), 4, 2, "1"),
        ("MCU-003", "Blue Pill STM32F103C8T6".into(), 5, 0, "20"),
        ("MCU-004", "Arduino Nano".into(), 0, nano, ""),
        (
            "SEN-001",
            say("Ultrasonic sensor", "Capteur à ultrasons", "حساس فوق صوتي"),
            11,
            4,
            "3",
        ),
        (
            "SEN-002",
            say(
                "IR line tracking",
                "Suivi de ligne IR",
                "تتبّع الخط بالأشعة تحت الحمراء",
            ),
            20,
            6,
            "14",
        ),
        (
            "SEN-003",
            say(
                "DHT22 temperature and humidity",
                "DHT22 température et humidité",
                "DHT22 للحرارة والرطوبة",
            ),
            7,
            0,
            "3",
        ),
        (
            "SEN-004",
            say("LDR sensor", "Capteur LDR", "حساس LDR"),
            40,
            0,
            "",
        ),
        (
            "MOT-001",
            say("Mini servo motor", "Mini servomoteur", "محرك سيرفو صغير"),
            11,
            2,
            "15",
        ),
        (
            "MOT-002",
            say(
                "Servo motor MG996R",
                "Servomoteur MG996R",
                "محرك سيرفو MG996R",
            ),
            4,
            0,
            "",
        ),
        (
            "MOT-003",
            say("Motors with wheels", "Moteurs avec roues", "محركات بعجلات"),
            8,
            4,
            "15",
        ),
        (
            "MOT-004",
            say("Motor driver", "Pilote de moteurs", "مشغّل محركات"),
            9,
            2,
            "20",
        ),
    ];
    // Fifteen more ESP32 were just added.
    if state == "added" {
        rows[1].2 += 15;
    }
    if state == "low" {
        rows.extend([
            (
                "PWR-011",
                say(
                    "4-channel 5 V relay module",
                    "Module relais 5 V à 4 canaux",
                    "وحدة مرحّلات 5 V بأربع قنوات",
                ),
                1,
                0,
                "",
            ),
            (
                "PWR-012",
                say(
                    "DC-DC step-down (buck) regulator",
                    "Régulateur abaisseur DC-DC (buck)",
                    "منظّم خافض للجهد DC-DC (buck)",
                ),
                1,
                0,
                "",
            ),
        ]);
    }
    if state == "long" {
        rows[0].1 = "Development board for embedded systems with an ATmega2560, 54 digital inputs and outputs and a USB-B socket".into();
    }
    let holder = |name: String, n: u32, purpose: Option<String>, since: &str| Holder {
        loan: "l".into(),
        name,
        n,
        purpose,
        since: since.into(),
    };
    let items: Vec<Item> = rows
        .into_iter()
        .map(|(code, name, here, lent, photo)| Item {
            id: code.into(),
            code: code.into(),
            name,
            category: Some(code[..3].into()),
            description: match code {
                "MCU-001" => Some(board.clone()),
                "MOT-001" => Some(say(
                    "SG90, 9 g. Comes with its horns and screws.",
                    "SG90, 9 g. Livré avec ses palonniers et ses vis.",
                    "SG90، \u{200f}9 g. يأتي مع أذرعه وبراغيه.",
                )),
                "MCU-003" => Some(say(
                    "STM32F103C8T6, 72 MHz. Program it with an ST-Link.",
                    "STM32F103C8T6, 72 MHz. Se programme avec un ST-Link.",
                    "STM32F103C8T6، \u{200f}72 MHz. يُبرمج بواسطة ST-Link.",
                )),
                _ => None,
            },
            total: here + lent,
            lent,
            photo: (!photo.is_empty()).then(|| photo.to_string()),
            photo_name: (!photo.is_empty()).then(|| format!("{code}.jpg")),
            who: match code {
                "MCU-001" => vec![
                    holder(
                        say("Team Volt", "Équipe Volt", "فريق Volt"),
                        2,
                        Some("Hack It 2027".into()),
                        "2026-12-07",
                    ),
                    holder(
                        say("Rami Ziani", "Rami Ziani", "رامي زياني"),
                        1,
                        Some(say(
                            "Embedded systems project",
                            "Projet de systèmes embarqués",
                            "مشروع الأنظمة المدمجة",
                        )),
                        "2026-12-01",
                    ),
                ],
                "MOT-001" => vec![holder(
                    say("Lina Saadi", "Lina Saadi", "لينا سعدي"),
                    2,
                    None,
                    "2026-12-02",
                )],
                "MCU-004" => vec![holder(
                    say("Lina Saadi", "Lina Saadi", "لينا سعدي"),
                    1,
                    None,
                    "2026-12-02",
                )],
                _ => vec![],
            },
            fields: vec![],
        })
        .collect();
    Inventory {
        edits: state != "view",
        out: if state == "none" { 0 } else { 14 },
        categories,
        items: match state {
            "none" => vec![],
            "gone" => items.into_iter().filter(|i| i.id != "MCU-001").collect(),
            _ => items,
        },
    }
}

fn say(lang: Lang, en: &str, fr: &str, ar: &str) -> String {
    match lang {
        Lang::En => en,
        Lang::Fr => fr,
        Lang::Ar => ar,
    }
    .to_string()
}

/// The Arduino Uno with a row of its own (339:41288).
pub fn with_fields(lang: Lang, inv: &mut Inventory) {
    if let Some(i) = inv.items.iter_mut().find(|i| i.id == "MCU-001") {
        i.fields = vec![Field {
            name: say(lang, "Datasheet", "Fiche technique", "ورقة بيانات"),
            value: "ww1.microchip.com/downloads/ATmega328P.pdf".into(),
        }];
    }
}

/// What happened to each sample item (335:32497, 335:32981, 335:33439).
pub fn history(lang: Lang, id: &str) -> Vec<Event> {
    let ayoub = say(lang, "Ayoub Bensalem", "Ayoub Bensalem", "أيوب بن سالم");
    let e = |kind, n, who: Option<String>, note: Option<String>, on: &str| Event {
        kind,
        n,
        was: None,
        who,
        note,
        by: (kind != Happened::Added).then(|| ayoub.clone()),
        on: on.into(),
    };
    let file = || Some("stock-2026.xlsx".to_string());
    match id {
        "MCU-001" => vec![
            e(
                Happened::WrittenOff,
                1,
                None,
                Some(burnt(lang)),
                "2026-12-12",
            ),
            e(
                Happened::Lent,
                2,
                Some(say(lang, "Team Volt", "l’équipe Volt", "فريق Volt")),
                Some("Hack It 2027".into()),
                "2026-12-07",
            ),
            e(
                Happened::Lent,
                1,
                Some(say(lang, "Rami Ziani", "Rami Ziani", "رامي زياني")),
                Some(say(
                    lang,
                    "Embedded systems project",
                    "Projet de systèmes embarqués",
                    "مشروع الأنظمة المدمجة",
                )),
                "2026-12-01",
            ),
            e(
                Happened::Back,
                1,
                Some(say(lang, "Karim Bouzid", "Karim Bouzid", "كريم بوزيد")),
                Some(say(
                    lang,
                    "One header pin bent",
                    "Une broche tordue",
                    "دبّوس منحنٍ",
                )),
                "2026-11-29",
            ),
            e(Happened::Added, 15, None, file(), "2026-10-08"),
        ],
        "MCU-004" => vec![
            e(
                Happened::Lent,
                1,
                Some(say(lang, "Lina Saadi", "Lina Saadi", "لينا سعدي")),
                Some(say(lang, "Line follower", "Suiveur de ligne", "متتبّع الخط")),
                "2026-12-02",
            ),
            e(Happened::Added, 1, None, file(), "2026-10-08"),
        ],
        _ => vec![e(Happened::Added, 5, None, file(), "2026-10-08")],
    }
}

/// Figma's categories (339:43930), each with as many items as it says.
pub fn categories(lang: Lang) -> Inventory {
    let all = [
        ("SEN", 19, "Sensors", "Capteurs", "الحساسات"),
        ("PWR", 13, "Power", "Alimentation", "التغذية"),
        ("OTH", 11, "Others", "Autres", "أخرى"),
        ("MOT", 9, "Motors", "Moteurs", "المحركات"),
        (
            "MCU",
            7,
            "Microcontrollers",
            "Microcontrôleurs",
            "المتحكمات الدقيقة",
        ),
        (
            "RC",
            7,
            "Resistors and capacitors",
            "Résistances et condensateurs",
            "المقاومات والمكثفات",
        ),
        ("COM", 6, "Communication", "Communication", "الاتصال"),
        (
            "DSP",
            5,
            "Output and display",
            "Sortie et affichage",
            "الإخراج والعرض",
        ),
        (
            "INP",
            3,
            "Input and control",
            "Entrée et commande",
            "الإدخال والتحكم",
        ),
        (
            "CNV",
            2,
            "Converters and interfaces",
            "Convertisseurs et interfaces",
            "المحوّلات والواجهات",
        ),
        (
            "TLS",
            1,
            "Tools and supplies",
            "Outils et fournitures",
            "أدوات ولوازم",
        ),
    ];
    Inventory {
        edits: true,
        out: 14,
        categories: all
            .iter()
            .map(|(code, _, en, fr, ar)| Category {
                id: (*code).into(),
                code: (*code).into(),
                name: say(lang, en, fr, ar),
            })
            .collect(),
        items: all
            .iter()
            .flat_map(|(code, n, ..)| {
                (1..=*n).map(move |i| Item {
                    id: format!("{code}-{i:03}"),
                    code: format!("{code}-{i:03}"),
                    category: Some((*code).into()),
                    ..Default::default()
                })
            })
            .collect(),
    }
}

pub fn burnt(lang: Lang) -> String {
    say(
        lang,
        "Burnt at the open day",
        "Grillé aux portes ouvertes",
        "احترق في يوم الأبواب المفتوحة",
    )
}

pub fn printing(lang: Lang) -> String {
    say(lang, "3D printing", "Impression 3D", "الطباعة ثلاثية الأبعاد")
}

/// The address of a stand-in photo, by its number.
pub fn photo_url(n: &str) -> String {
    let from = crate::screens::media::debug_thumbs();
    from.want.run(n.to_string());
    from.urls
        .with_untracked(|u| u.get(n).cloned())
        .unwrap_or_default()
}

/// A page that takes the whole phone, without the tabs; in the shell on PC.
pub fn full(screen: impl Fn(bool) -> AnyView + Copy + Send + Sync + 'static) -> impl IntoView {
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            {shell(screen)}
        </Show>
    }
}

/// The stand-in photo each sample names by its number.
pub fn thumbs() -> Thumbs {
    let from = crate::screens::media::debug_thumbs();
    let urls = RwSignal::new(std::collections::HashMap::new());
    Thumbs {
        urls,
        want: Callback::new(move |key: String| {
            let n = key
                .rsplit_once('/')
                .map(|(_, n)| n.to_string())
                .unwrap_or_default();
            from.want.run(n.clone());
            let u = from
                .urls
                .with_untracked(|u| u.get(&n).cloned())
                .unwrap_or_default();
            urls.update(|m| {
                m.insert(key, u);
            });
        }),
    }
}

/// The page inside the shell, as someone in logistics sees it.
pub fn shell(screen: impl Fn(bool) -> AnyView + Copy + Send + Sync + 'static) -> impl IntoView {
    let nothing = Callback::new(|_: ()| ());
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! {
            <PhoneShell who=Signal::stored(Who::PowerHolder) selected=RwSignal::new(TabId::Manage) bare=true
                inbox=0u32 offline=false on_inbox=nothing on_search=nothing>{screen(true)}</PhoneShell>
        }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("logistics")>{screen(false)}</PcShell>
        </Show>
    }
}
