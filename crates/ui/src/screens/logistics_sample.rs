//! What the debug pages of Logistics show: Figma's sample items (P9.01, P9.02) and the design's
//! stand-in photos, inside the shell.

use super::logistics_group::{GroupForm, Mate};
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::loans::{
    Borrower, Closed, Count, Found, Loan, Loans, Member, Move, Moved, MyLoans, Out,
};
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
        borrower: "b".into(),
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
            ..Field::default()
        }];
    }
}

/// Its second row, for their order (1067:498686).
pub fn with_voltage(lang: Lang, inv: &mut Inventory) {
    if let Some(i) = inv.items.iter_mut().find(|i| i.id == "MCU-001") {
        i.fields.push(Field {
            name: voltage(lang),
            value: say(lang, "5 V", "5 V", "5 فولت"),
            ..Field::default()
        });
    }
}

fn voltage(lang: Lang) -> String {
    say(lang, "Voltage", "Tension", "الجهد")
}

/// A second row that takes several lines (1067:493106).
pub fn with_long_field(lang: Lang, inv: &mut Inventory) {
    if let Some(i) = inv.items.iter_mut().find(|i| i.id == "MCU-001") {
        i.fields.push(Field {
            name: say(lang, "Power", "Alimentation", "التغذية"),
            value: say(
                lang,
                "7 to 12 V on the round plug, or 5 V on USB. Not both with a motor shield on it: the shield sends its own supply back into the board.",
                "7 à 12 V sur la prise ronde, ou 5 V en USB. Pas les deux avec un shield moteur : il renvoie sa propre alimentation dans la carte.",
                "من 7 إلى 12 فولت على المقبس الدائري، أو 5 فولت على USB. ليس الاثنان معًا مع درع المحركات: فهو يعيد تغذيته إلى اللوحة.",
            ),
            ..Field::default()
        });
    }
}

/// The names the other items give their rows (1067:498407).
pub fn with_names(lang: Lang, inv: &mut Inventory) {
    let names = [
        say(lang, "Datasheet", "Fiche technique", "ورقة بيانات"),
        voltage(lang),
        say(lang, "Bought from", "Acheté chez", "اشتُري من"),
    ];
    for (n, i) in inv
        .items
        .iter_mut()
        .filter(|i| i.id != "MCU-001")
        .take(3)
        .enumerate()
    {
        i.fields = names[..3 - n]
            .iter()
            .map(|n| Field {
                name: n.clone(),
                value: "x".into(),
                ..Field::default()
            })
            .collect();
    }
}

/// The category made in the item's form (1067:497849).
pub fn soldering(lang: Lang) -> String {
    say(lang, "Soldering", "Soudure", "اللحام")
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
        file: (kind == Happened::Added).then(|| "f".into()),
        of: None,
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

/// Names, purposes and items of the loans' frames, in the language's words.
fn w(lang: Lang, key: &str) -> String {
    let (en, fr, ar) = match key {
        "volt" => ("Team Volt", "Équipe Volt", "فريق Volt"),
        "karim" => ("Karim Bouzid", "Karim Bouzid", "كريم بوزيد"),
        "rami" => ("Rami Ziani", "Rami Ziani", "رامي زياني"),
        "lina" => ("Lina Saadi", "Lina Saadi", "لينا سعدي"),
        "sofiane" => ("Sofiane Amrani", "Sofiane Amrani", "سفيان عمراني"),
        "yasmine" => ("Yasmine Kaci", "Yasmine Kaci", "ياسمين قاسي"),
        "amina" => ("Amina Belkacem", "Amina Belkacem", "أمينة بلقاسم"),
        "ilyes" => ("Ilyes Hamdi", "Ilyes Hamdi", "إلياس حمدي"),
        "nassim" => ("Nassim", "Nassim", "نسيم"),
        "ayoub" => ("Ayoub", "Ayoub", "أيوب"),
        "embedded" => (
            "Embedded systems project",
            "Projet de systèmes embarqués",
            "مشروع الأنظمة المدمجة",
        ),
        "line" => ("Line follower", "Suiveur de ligne", "متتبّع الخط"),
        "robotics" => (
            "Robotics workshop",
            "Atelier de robotique",
            "ورشة الروبوتات",
        ),
        "final" => (
            "Final year project",
            "Projet de fin d’études",
            "مشروع التخرج",
        ),
        "sonar" => ("Ultrasonic sensor", "Capteur à ultrasons", "حساس فوق صوتي"),
        "ir" => (
            "IR line tracking",
            "Suivi de ligne IR",
            "تتبّع الخط بالأشعة تحت الحمراء",
        ),
        "ldr" => ("LDR sensor", "Capteur LDR", "حساس LDR"),
        "wheels" => ("Motors with wheels", "Moteurs avec roues", "محركات بعجلات"),
        "servo" => ("Mini servo motor", "Mini servomoteur", "محرك سيرفو صغير"),
        "driver" => ("Motor driver", "Pilote de moteurs", "مشغّل محركات"),
        "oled" => ("OLED display", "Écran OLED", "شاشة OLED"),
        "boost" => (
            "Step-up (boost) converter",
            "Convertisseur élévateur (boost)",
            "محوّل رافع (boost)",
        ),
        "lcd" => ("LCD 16×2 display", "Écran LCD 16×2", "شاشة LCD 16×2"),
        "cracked" => ("cracked", "fissuré", "مكسورة"),
        "pin" => ("One header pin bent", "Une broche tordue", "دبّوس منحنٍ"),
        "uno" => ("Arduino Uno", "Arduino Uno", "Arduino Uno"),
        "nano" => ("Arduino Nano", "Arduino Nano", "Arduino Nano"),
        "esp" => ("ESP32", "ESP32", "ESP32"),
        "hack" => ("Hack It 2027", "Hack It 2027", "Hack It 2027"),
        _ => unreachable!("{key}"),
    };
    say(lang, en, fr, ar)
}

fn out(lang: Lang, key: &str, n: u32) -> Out {
    let (item, photo) = match key {
        "uno" => ("MCU-001", "4"),
        "esp" => ("MCU-002", "1"),
        "sonar" => ("SEN-001", "3"),
        "ir" => ("SEN-002", "14"),
        "ldr" => ("SEN-004", "14"),
        "servo" => ("MOT-001", "15"),
        "wheels" => ("MOT-003", "15"),
        "driver" => ("MOT-004", "20"),
        "nano" => ("MCU-004", ""),
        "oled" => ("DSP-002", ""),
        _ => ("PWR-004", ""),
    };
    Out {
        item: item.into(),
        code: item.into(),
        name: w(lang, key),
        photo: (!photo.is_empty()).then(|| photo.into()),
        n,
    }
}

type Row<'a> = (
    &'a str,
    &'a [(&'a str, u32)],
    Option<&'a str>,
    &'a str,
    Option<&'a str>,
    &'a str,
);

fn loan(lang: Lang, (who, items, purpose, since, back, by): Row) -> Loan {
    Loan {
        id: who.into(),
        borrower: who.into(),
        name: w(lang, who),
        purpose: purpose.map(|p| w(lang, p)),
        note: None,
        back_by: back.map(Into::into),
        since: since.into(),
        lent_by: Some(w(lang, by)),
        items: items.iter().map(|(k, n)| out(lang, k, *n)).collect(),
        team: None,
    }
}

const VOLT: Row = (
    "volt",
    &[("uno", 2), ("wheels", 4), ("ir", 6)],
    Some("hack"),
    "2026-12-07",
    Some("2027-01-23"),
    "ayoub",
);
const KARIM: Row = (
    "karim",
    &[("sonar", 2), ("uno", 1)],
    Some("embedded"),
    "2026-11-15",
    Some("2026-11-30"),
    "ayoub",
);

pub fn volt_loan(lang: Lang) -> Loan {
    loan(lang, VOLT)
}

/// The same with 14 of one item, so its number is typed (1070:131681).
pub fn many_loan(lang: Lang) -> Loan {
    const LDR: &str = "ldr";
    let mut l = volt_loan(lang);
    l.items[2] = out(lang, LDR, 14);
    l
}

/// What is out (336:36467); the frame counts 14 and draws six.
pub fn loans(lang: Lang) -> Loans {
    let rows: [Row; 6] = [
        KARIM,
        VOLT,
        (
            "rami",
            &[("uno", 1)],
            Some("embedded"),
            "2026-12-01",
            Some("2026-12-22"),
            "ayoub",
        ),
        (
            "lina",
            &[("esp", 2), ("oled", 1), ("nano", 1)],
            Some("line"),
            "2026-12-02",
            None,
            "ayoub",
        ),
        (
            "sofiane",
            &[("boost", 1)],
            None,
            "2026-12-03",
            None,
            "ayoub",
        ),
        (
            "yasmine",
            &[("servo", 2), ("driver", 2)],
            Some("robotics"),
            "2026-12-04",
            None,
            "nassim",
        ),
    ];
    Loans {
        edits: true,
        pardons: true,
        loans: rows.into_iter().map(|r| loan(lang, r)).collect(),
    }
}

fn did(
    lang: Lang,
    kind: Move,
    on: &str,
    items: &[(&str, u32)],
    who: Option<&str>,
    note: Option<&str>,
    by: &str,
) -> Moved {
    let count = |(k, n): &(&str, u32)| {
        let i = out(lang, k, *n);
        Count {
            item: i.item,
            name: i.name,
            n: i.n,
            now: (kind == Move::Back).then_some(i.n),
            can: (kind == Move::Back).then_some(i.n),
            removed: false,
        }
    };
    Moved {
        kind,
        on: on.into(),
        items: items.iter().map(count).collect(),
        borrower: who.map(Into::into),
        who: who.map(|k| w(lang, k)),
        note: note.map(|k| w(lang, k)),
        by: Some(w(lang, by)),
        loan: (kind == Move::Back).then(|| "l".into()),
        mv: (kind == Move::Back).then(|| on.into()),
        of: None,
    }
}

/// The same with Amina's take back corrected: 2 were marked and 1 came back (1200).
pub fn moves_corrected(lang: Lang) -> Vec<Moved> {
    let mut all = moves(lang);
    all[1].items[0].n = 2;
    all.insert(
        0,
        Moved {
            of: Some("2026-12-06".into()),
            ..did(
                lang,
                Move::Corrected,
                "2026-12-09",
                &[("sonar", 1)],
                Some("amina"),
                None,
                "ayoub",
            )
        },
    );
    all
}

/// What happened (336:37165).
pub fn moves(lang: Lang) -> Vec<Moved> {
    use Move::{Back, Lent, WrittenOff};
    vec![
        did(
            lang,
            Lent,
            "2026-12-07",
            VOLT.1,
            Some("volt"),
            None,
            "ayoub",
        ),
        did(
            lang,
            Back,
            "2026-12-06",
            &[("sonar", 1)],
            Some("amina"),
            None,
            "ayoub",
        ),
        did(
            lang,
            WrittenOff,
            "2026-12-05",
            &[("lcd", 1)],
            None,
            Some("cracked"),
            "nassim",
        ),
        did(
            lang,
            Lent,
            "2026-12-04",
            &[("servo", 2), ("driver", 2)],
            Some("yasmine"),
            None,
            "nassim",
        ),
        did(
            lang,
            Lent,
            "2026-12-03",
            &[("boost", 1)],
            Some("sofiane"),
            None,
            "ayoub",
        ),
        did(
            lang,
            Lent,
            "2026-12-02",
            &[("esp", 2), ("oled", 1), ("nano", 1)],
            Some("lina"),
            None,
            "ayoub",
        ),
        did(
            lang,
            Lent,
            "2026-12-01",
            &[("uno", 1)],
            Some("rami"),
            None,
            "ayoub",
        ),
        did(
            lang,
            Back,
            "2026-11-29",
            &[("uno", 1)],
            Some("karim"),
            Some("pin"),
            "ayoub",
        ),
    ]
}

fn members(lang: Lang) -> Vec<Member> {
    ["yasmine", "karim", "rami", "lina", "sofiane"]
        .map(|k| Member {
            person: Some(k.into()),
            name: w(lang, k),
            phone: None,
            lead: k == "yasmine",
        })
        .to_vec()
}

fn samir(lang: Lang) -> String {
    say(lang, "Samir Hadj", "Samir Hadj", "سمير حاج")
}

fn follower(lang: Lang) -> String {
    say(
        lang,
        "Line follower project",
        "Projet suiveur de ligne",
        "مشروع متتبع الخط",
    )
}

/// The group being written (P9.04 New group).
pub fn fill_group(lang: Lang, form: GroupForm) {
    let found = |k: &str| Found {
        person: Some(k.into()),
        name: w(lang, k),
        username: Some(format!("{k}.s")),
        level: Some("L2".into()),
        ..Default::default()
    };
    let without = Found {
        name: samir(lang),
        ..Default::default()
    };
    form.start(follower(lang));
    form.lead_words.set(w(lang, "rami"));
    form.lead.set(Some(rami(lang)));
    let mates = [found("lina"), without].map(|who| Mate {
        line: super::logistics_words::found_line(lang, &who),
        who,
    });
    form.mates.set(mates.to_vec());
}

/// Its lead has no account: Samir, with his number.
pub fn lead_alone(lang: Lang, form: GroupForm) {
    let who = Found {
        name: samir(lang),
        ..Default::default()
    };
    form.lead_words.set(who.name.clone());
    form.lead.set(Some(who));
    form.lead_phone.set("0555 12 34 56".into());
    form.mates.update(|l| l.truncate(1));
}

pub fn sam(lang: Lang) -> String {
    say(lang, "Sam", "Sam", "سام")
}

pub fn sams(lang: Lang) -> Vec<Found> {
    vec![Found {
        person: Some("samia".into()),
        name: say(lang, "Samia Rahal", "Samia Rahal", "سامية رحال"),
        username: Some("samia.r".into()),
        level: Some("L3".into()),
        ..Default::default()
    }]
}

/// "team", "person" or "noaccount" (337:38675).
pub fn borrower(lang: Lang, which: &str) -> Borrower {
    let back = |on: &str, items: &[(&str, u32)], note, of: &str| Moved {
        loan: Some(of.into()),
        ..did(lang, Move::Back, on, items, None, note, "ayoub")
    };
    let closed = |id: &str, purpose: Option<String>, since: &str| Closed {
        id: id.into(),
        purpose,
        since: since.into(),
    };
    match which {
        "team" => Borrower {
            id: "volt".into(),
            name: w(lang, "volt"),
            grouped: true,
            fixed: true,
            members: members(lang),
            loans: vec![volt_loan(lang)],
            closed: vec![closed(
                "old",
                Some(format!(
                    "{}, {}",
                    w(lang, "line"),
                    w(lang, "robotics").to_lowercase()
                )),
                "2026-11-21",
            )],
            back: vec![back(
                "2026-11-28",
                &[("sonar", 2), ("driver", 1)],
                None,
                "old",
            )],
            ..Default::default()
        },
        "group" => Borrower {
            id: "follower".into(),
            name: follower(lang),
            fixed: false,
            members: [("rami", true), ("lina", false), ("samir", false)]
                .map(|(k, lead)| Member {
                    person: (k != "samir").then(|| k.into()),
                    name: if k == "samir" {
                        samir(lang)
                    } else {
                        w(lang, k)
                    },
                    phone: None,
                    lead,
                })
                .to_vec(),
            ..borrower(lang, "team")
        },
        "groupphone" => Borrower {
            members: vec![
                Member {
                    name: samir(lang),
                    phone: Some("0555 12 34 56".into()),
                    lead: true,
                    ..Default::default()
                },
                Member {
                    person: Some("lina".into()),
                    name: w(lang, "lina"),
                    ..Default::default()
                },
            ],
            ..borrower(lang, "group")
        },
        "person" => Borrower {
            id: "karim".into(),
            name: w(lang, "karim"),
            account: true,
            level: Some("L3".into()),
            group: Some("1".into()),
            teams: vec![w(lang, "volt")],
            loans: vec![loan(lang, KARIM)],
            back: vec![back("2026-11-29", &[("uno", 1)], Some("pin"), "karim")],
            ..Default::default()
        },
        _ => Borrower {
            id: "ilyes".into(),
            name: w(lang, "ilyes"),
            phone: Some("0555 12 34 56".into()),
            loans: vec![loan(
                lang,
                (
                    "ilyes",
                    &[("esp", 1)],
                    Some("final"),
                    "2026-12-08",
                    None,
                    "nassim",
                ),
            )],
            ..Default::default()
        },
    }
}

pub fn mine(lang: Lang) -> MyLoans {
    let mut team = volt_loan(lang);
    team.team = Some(w(lang, "volt"));
    let mut own = loan(lang, KARIM);
    own.id = "mine".into();
    MyLoans {
        held: true,
        loans: vec![own, team],
    }
}

pub fn volt(lang: Lang) -> Found {
    Found {
        borrower: Some("volt".into()),
        name: w(lang, "volt"),
        members: Some(members(lang)),
        event: Some(w(lang, "hack")),
        ..Default::default()
    }
}

pub fn rami(lang: Lang) -> Found {
    Found {
        person: Some("rami".into()),
        name: w(lang, "rami"),
        ..Default::default()
    }
}

pub fn ilyes(lang: Lang) -> String {
    w(lang, "ilyes")
}

/// Who "Ily" finds (336:35265).
pub fn found(lang: Lang) -> Vec<Found> {
    vec![
        Found {
            person: Some("ilyes".into()),
            name: w(lang, "ilyes"),
            username: Some("ilyes.h".into()),
            level: Some("L2".into()),
            ..Default::default()
        },
        Found {
            borrower: Some("team".into()),
            name: say(
                lang,
                "Team Ilyes and co",
                "Équipe Ilyes et cie",
                "فريق Ilyes and co",
            ),
            members: Some(members(lang)[..4].to_vec()),
            event: Some(w(lang, "hack")),
            ..Default::default()
        },
    ]
}

pub fn burned(lang: Lang) -> String {
    say(
        lang,
        "Burned during the final run",
        "Grillé pendant la finale",
        "احترق أثناء الجولة النهائية",
    )
}

/// Presses what `of` finds, once it is there.
pub fn press_soon(of: &'static str) {
    set_timeout(
        move || {
            use wasm_bindgen::JsCast;
            let found = document().query_selector(of).ok().flatten();
            if let Some(b) = found.and_then(|b| b.dyn_into::<web_sys::HtmlElement>().ok()) {
                b.click();
            }
        },
        std::time::Duration::from_millis(300),
    );
}

/// Like `full`, with another choice picked in the sidebar.
pub fn full_in(
    selected: &'static str,
    screen: impl Fn(bool) -> AnyView + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true) tools=Signal::stored(vec![Tool::People, Tool::Logistics])
                selected=RwSignal::new(selected)>{screen(false)}</PcShell>
        </Show>
    }
}

/// The inventory after Team Volt gave some back and one was pardoned (429:48182).
pub fn pardon(inv: &mut Inventory) {
    for i in &mut inv.items {
        match i.id.as_str() {
            "MCU-001" => {
                (i.total, i.lent) = (14, 1);
                i.who.remove(0);
            }
            "SEN-002" => (i.total, i.lent) = (24, 0),
            "MOT-003" => i.lent = 0,
            _ => {}
        }
    }
}

pub fn told(item: String) -> Option<String> {
    use super::logistics_back::{Told, told};
    let lang = expect_context::<crate::app::Ui>().lang.get();
    let of = |pardoned: bool, why: String| Told {
        mv: String::new(),
        loan: "volt".into(),
        who: w(lang, "volt"),
        pardoned,
        lines: vec![("MCU-001".into(), 1)],
        why,
        on: "2026-12-09".into(),
    };
    told(
        lang,
        &[of(false, String::new()), of(true, burned(lang))],
        &item,
    )
}

/// "Flame sensor".
pub fn flame(lang: Lang) -> String {
    say(lang, "Flame sensor", "Capteur de flamme", "حساس لهب")
}

/// The inventory Figma's sheet is added to (356:69566): the batteries too.
pub fn inventory_for_sheet(lang: Lang) -> Inventory {
    let mut inv = inventory(lang, "full");
    inv.categories.push(Category {
        id: "OTH".into(),
        code: "OTH".into(),
        name: say(lang, "Others", "Autres", "أخرى"),
    });
    inv.items.push(Item {
        id: "PWR-001".into(),
        code: "PWR-001".into(),
        name: say(lang, "Batteries", "Batteries", "بطاريات"),
        category: Some("PWR".into()),
        total: 8,
        photo: Some("20".into()),
        ..Default::default()
    });
    // Only the batteries have an empty description to fill.
    for i in &mut inv.items {
        if i.id != "PWR-001" && i.description.is_none() {
            i.description = Some("5 V".into());
        }
    }
    inv
}

/// Figma's stock-2026.xlsx, and its photos with the stand-in each shows; `whole` with all of
/// its 45 rows.
pub fn sheet(
    lang: Lang,
    whole: bool,
) -> (
    crate::shared::sheet::Table,
    Vec<(&'static str, &'static str)>,
) {
    use super::logistics_check::COLUMNS;
    let s = |en, fr, ar| say(lang, en, fr, ar);
    let sensors = s("Sensors", "Capteurs", "الحساسات");
    let print = printing(lang);
    let none = String::new;
    let row = |c: &str, name: String, cat: String, n: &str, about: &str, photo: &str| {
        vec![c.into(), name, cat, n.into(), about.into(), photo.into()]
    };
    let mcu = s("Microcontrollers", "Microcontrôleurs", "المتحكمات الدقيقة");
    let mut rows: Vec<Vec<String>> = vec![
        COLUMNS.map(|k| crate::i18n::t(lang, k, None)).to_vec(),
        row("", "Raspberry Pi Pico".into(), mcu, "6", "", ""),
        row(
            "",
            s(
                "Soil moisture sensor",
                "Capteur d’humidité du sol",
                "حساس رطوبة التربة",
            ),
            sensors.clone(),
            "10",
            "",
            "soil.jpg",
        ),
        row(
            "",
            s(
                "PLA filament 1 kg",
                "Filament PLA 1 kg",
                "خيط PLA بوزن 1 كغ",
            ),
            print.clone(),
            "4",
            "",
            "",
        ),
        row(
            "",
            s("Nozzle 0.4 mm", "Buse 0,4 mm", "فوهة 0.4 مم"),
            print,
            "20",
            "",
            "",
        ),
        row(
            "",
            s(
                "Stepper motor NEMA 17",
                "Moteur pas à pas NEMA 17",
                "محرك خطوي NEMA 17",
            ),
            s("Motors", "Moteurs", "المحركات"),
            "3",
            "",
            "nema17.jpg",
        ),
        row("SEN-006", flame(lang), sensors, "8", "", ""),
        row(
            "SEN-001",
            s(
                "HC-SR04 ultrasonic",
                "Ultrasons HC-SR04",
                "HC-SR04 ultrasonic",
            ),
            none(),
            "10",
            "",
            "",
        ),
        row("MCU-001", "arduino UNO R3".into(), none(), "5", "", ""),
        row(
            "MOT-004",
            s("L298N driver", "Pilote L298N", "L298N driver"),
            none(),
            "4",
            "",
            "",
        ),
        row(
            "PWR-001",
            "Batteries 18650".into(),
            none(),
            "12",
            "3.7 V",
            "",
        ),
        row("", "Arduino nano".into(), none(), "2", "", ""),
        row(
            "",
            s("Jumper wires", "Fils de liaison", "أسلاك توصيل"),
            s("Others", "Autres", "أخرى"),
            "",
            "",
            "",
        ),
        row(
            "PWR-009",
            none(),
            s("Power", "Alimentation", "التغذية"),
            "2",
            "",
            "",
        ),
    ];
    if whole {
        for n in 1..=6 {
            let c = format!("SEN-{:03}", 20 + n);
            rows.push(row(&c, format!("{} {n}", flame(lang)), none(), "1", "", ""));
        }
        rows.extend((0..26).map(|n| {
            row(
                &format!("SEN-{:03}", n % 4 + 1),
                none(),
                none(),
                "1",
                "",
                "",
            )
        }));
    }
    // The number of each row in the sheet, as Figma says it.
    let at = |i: usize| match i {
        12 => 18,
        13 => 33,
        i if i > 13 => i as u32 + 40,
        i => i as u32 + 1,
    };
    let table = rows.into_iter().enumerate().map(|(i, r)| (at(i), r));
    (
        table.collect(),
        vec![("soil.jpg", "20"), ("SEN-006.jpg", "3")],
    )
}
