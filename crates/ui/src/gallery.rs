//! Debug builds only: every shared control in its states, laid out like the Figma
//! components page, to compare side by side (open the app with `#gallery`).
//! The sample text is Figma's own sample text, not app copy.

use leptos::prelude::*;
use wameedh_core::Lang;
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::*;
use crate::icons::Icon;
use crate::prefs::Theme;

fn s(v: &str) -> Signal<String> {
    Signal::stored(v.to_string())
}

#[component]
pub fn Gallery() -> impl IntoView {
    let ui = expect_context::<Ui>();
    // `#gallery-ar-day` and the like pick the language and theme, for screenshots.
    let hash = window().location().hash().unwrap_or_default();
    let sheet = RwSignal::new(false);
    let palette = RwSignal::new(false);
    let palette_query = RwSignal::new("kicad".to_string());
    use_ctrl_k(palette);
    for part in hash.split('-').skip(1) {
        match part {
            "day" => ui.theme.set(Theme::Frostlight),
            "night" => ui.theme.set(Theme::Night),
            "sheet" => request_animation_frame(move || sheet.set(true)),
            "palette" => request_animation_frame(move || palette.set(true)),
            tag => {
                if let Some(l) = Lang::from_tag(tag) {
                    ui.lang.set(l)
                }
            }
        }
    }
    let ar = move || ui.lang.get() == Lang::Ar;
    let pick = move |en: &'static str, ar_text: &'static str| {
        Signal::derive(move || if ar() { ar_text } else { en }.to_string())
    };

    let kinds = [
        ButtonKind::Primary,
        ButtonKind::Secondary,
        ButtonKind::Quiet,
        ButtonKind::Destructive,
    ];
    let buttons = kinds
        .into_iter()
        .map(|k| {
            view! {
                <div class="g-row">
                    <Button kind=k label=s("Apply") />
                    <Button kind=k label=s("Apply") disabled=true />
                    <Button kind=k label=s("Apply") busy=true />
                </div>
            }
        })
        .collect_view();

    let empty = RwSignal::new(String::new());
    let typing = RwSignal::new("23233".to_string());
    let filled = RwSignal::new("232331412806".to_string());
    let locked = RwSignal::new(String::new());
    Effect::new(move |_| {
        locked.set(
            if ar() {
                "أراني صديق روبوت تتبّع الخط من Roboko."
            } else {
                "A friend showed me the line follower from Roboko."
            }
            .into(),
        )
    });
    let id_label = pick("Student ID", "رقم الطالب");
    let id_help = pick(
        "Printed on your student card, 12 digits",
        "مطبوع على بطاقة الطالب، 12 رقمًا",
    );
    let id_error = Signal::derive(move || {
        Some(
            if ar() {
                "رقم الطالب من 12 رقمًا. تحقّق من بطاقتك."
            } else {
                "A student ID has 12 digits. Check your student card."
            }
            .to_string(),
        )
    });

    let code_empty = RwSignal::new(String::new());
    let code_part = RwSignal::new("482".to_string());
    let code_full = RwSignal::new("482193".to_string());
    let code_bad = RwSignal::new("482193".to_string());
    let code_help = s("Sent to your student email. It works for 10 minutes.");

    let levels = Signal::stored(
        ["L1", "L2", "L3", "M1", "M2"]
            .map(|l| SelectOption {
                value: l.into(),
                label: l.into(),
            })
            .to_vec(),
    );
    let level = RwSignal::new("L2".to_string());
    let no_level = RwSignal::new(String::new());

    let kicad = RwSignal::new("kicad".to_string());
    let (c0, c1, c2) = (
        RwSignal::new(false),
        RwSignal::new(true),
        RwSignal::new(true),
    );
    let (w0, w1) = (RwSignal::new(false), RwSignal::new(true));

    let tab = RwSignal::new(0usize);
    let tabs = vec![
        Tab {
            icon: Icon::Workshop,
            label: pick("Workshops", "الورشات"),
        },
        Tab {
            icon: Icon::Projects,
            label: pick("Projects", "المشاريع"),
        },
        Tab {
            icon: Icon::Club,
            label: pick("Club", "النادي"),
        },
        Tab {
            icon: Icon::Manage,
            label: pick("Manage", "الإدارة"),
        },
        Tab {
            icon: Icon::Me,
            label: pick("Me", "أنا"),
        },
    ];

    view! {
        <TopBar title=pick("Workshops", "الورشات") actions=Box::new(move || view! { <IconButton icon=Icon::Search label=s("Search") /> }.into_any()) />
        <div class="gallery">
            <div class="g-row">
                <Button kind=ButtonKind::Quiet label=s("Night / Frostlight") on_click=Callback::new(move |_| ui.theme.update(|t| *t = if *t == Theme::Night { Theme::Frostlight } else { Theme::Night }))/>
                <Button kind=ButtonKind::Quiet label=s("EN / FR / AR") on_click=Callback::new(move |_| ui.lang.update(|l| *l = match l { Lang::En => Lang::Fr, Lang::Fr => Lang::Ar, Lang::Ar => Lang::En }))/>
            </div>
            <h2 class="t-headline">"Button"</h2>
            {buttons}
            <h2 class="t-headline">"Icon button"</h2>
            <div class="g-row">
                <IconButton icon=Icon::Back label=s("Back") />
                <IconButton icon=Icon::Back label=s("Back") disabled=true />
                <IconButton icon=Icon::Back label=s("Back") on_photo=true />
                <IconButton icon=Icon::Back label=s("Back") on_photo=true disabled=true />
            </div>
            <h2 class="t-headline">"Status tag"</h2>
            <div class="g-row">
                <StatusTag text=pick("3 seats left", "بقيت 3 مقاعد") />
                <StatusTag tone=Tone::Error text=pick("Room changed to A103", "تغيّرت القاعة إلى A103") />
                <StatusTag tone=Tone::Success text=pick("Accepted", "مقبول") />
            </div>
            <h2 class="t-headline">"Text field"</h2>
            <div class="g-grid">
                <TextField label=id_label value=empty helper=id_help inputmode="numeric" />
                <TextField label=id_label value=typing helper=id_help inputmode="numeric" />
                <TextField label=id_label value=filled helper=id_help inputmode="numeric" />
                <TextField label=id_label value=typing error=id_error inputmode="numeric" />
                <TextField label=id_label value=filled disabled=true />
                <TextField
                    label=pick("What did you know about Wameedh?", "ماذا كنت تعرف عن وميض؟")
                    value=locked
                    locked=pick("Locked after you answered. Ask an admin to change it.", "مقفل بعد إجابتك. اطلب من المسؤول تغييره.")
                />
            </div>
            <h2 class="t-headline">"Code field"</h2>
            <div class="g-row g-top">
                <CodeField label=s("Code") value=code_empty helper=code_help />
                <CodeField label=s("Code") value=code_part helper=code_help />
                <CodeField label=s("Code") value=code_full helper=code_help />
                <CodeField label=s("Code") value=code_bad helper=code_help error=Signal::stored(Some("That code has expired. We sent a new one to your student email".to_string())) />
            </div>
            <h2 class="t-headline">"Select"</h2>
            <div class="g-grid">
                <Select label=pick("Level", "المستوى") options=levels value=level />
                <Select label=pick("Level", "المستوى") options=levels value=no_level
                    error=Signal::derive(move || Some(if ar() { "اختر مستواك للتقديم على هذه الورشة" } else { "Pick your level to apply to this workshop" }.to_string())) />
            </div>
            <h2 class="t-headline">"Search field"</h2>
            <div class="g-grid">
                <SearchField hint=pick("Search workshops", "ابحث في الورشات") value=empty clear_label=s("Clear") />
                <SearchField hint=pick("Search workshops", "ابحث في الورشات") value=kicad clear_label=s("Clear") />
            </div>
            <h2 class="t-headline">"List row"</h2>
            <div class="g-grid">
                <ListCard>
                    <ListRow title=pick("Embedded Systems", "الأنظمة المدمجة") caption=pick("Tue 8 Dec, 14:00, A103", "الثلاثاء 8 ديسمبر، 14:00، A103") end=RowEnd::Chevron />
                    <ListRow title=pick("Language", "اللغة") end=RowEnd::Value(s("العربية")) />
                    <ListRow title=pick("Workshop reminders", "تذكيرات الورشات") caption=pick("A day before and an hour before", "قبل يوم وقبل ساعة") end=RowEnd::Switch(w1) />
                    <ListRow title=pick("Delete my account", "حذف حسابي") destructive=true end=RowEnd::Nothing />
                </ListCard>
            </div>
            <h2 class="t-headline">"PC sidebar"</h2>
            <div class="g-row g-top g-side">
                {[true, false].map(|open| {
                    let nav = |id, icon, en, ar_text| NavItem { id, icon, label: pick(en, ar_text) };
                    view! {
                        <Sidebar
                            expanded=Signal::stored(open)
                            main=vec![
                                nav("workshops", Icon::Workshop, "Workshops", "الورشات"),
                                nav("projects", Icon::Projects, "Projects", "المشاريع"),
                                nav("club", Icon::Club, "Club", "النادي"),
                                nav("inbox", Icon::Inbox, "Inbox", "الوارد"),
                                nav("me", Icon::Me, "Me", "أنا"),
                            ]
                            manage=vec![
                                nav("people", Icon::Me, "People", "الأشخاص"),
                                nav("prep", Icon::Workshop, "In preparation", "قيد التحضير"),
                                nav("checkin", Icon::Qr, "Check-in", "تسجيل الحضور"),
                                nav("media", Icon::Media, "Media", "الوسائط"),
                                nav("logistics", Icon::Component, "Logistics", "اللوجستيك"),
                            ]
                            manage_label=pick("Manage", "الإدارة")
                            settings=nav("settings", Icon::Manage, "Settings", "الإعدادات")
                            selected=RwSignal::new("workshops")
                            jump_label=pick("Search or jump to", "ابحث أو انتقل إلى")
                            on_jump=Callback::new(|_| ())
                            on_home=Callback::new(|_| ()) home_label=pick("Home", "الرئيسية")
                        />
                    }
                }).collect_view()}
            </div>
            <h2 class="t-headline">"Command palette (Ctrl K)"</h2>
            <CommandPalette open=palette query=palette_query label=s("Search or jump to")
                groups=Signal::derive(move || {
                    let q = palette_query.get().to_lowercase();
                    let item = |icon, title: &str, meta: Option<&str>| PaletteItem { icon, title: title.into(), meta: meta.map(Into::into), run: Callback::new(|_| ()) };
                    let workshops: Vec<_> = [
                        item(Icon::Workshop, "PCB design in KiCad", Some("Published, 18 of 24 seats")),
                        item(Icon::Workshop, "PCB design in KiCad 2025", Some("Past")),
                    ].into_iter().filter(|i| i.title.to_lowercase().contains(&q)).collect();
                    let mut groups = vec![];
                    if !workshops.is_empty() { groups.push(PaletteGroup { heading: "Workshops".into(), items: workshops }); }
                    groups.push(PaletteGroup { heading: "Actions".into(), items: vec![
                        item(Icon::Plus, "New workshop", Some("Ctrl N")),
                        item(Icon::Export, "Export KiCad applicants to CSV", None),
                    ] });
                    groups
                }) />
            <h2 class="t-headline">"Sheet"</h2>
            <div class="g-row">
                <Button kind=ButtonKind::Secondary label=s("Open the sheet") on_click=Callback::new(move |_| sheet.set(true)) />
            </div>
            <Sheet open=sheet title=s("Log in to apply")
                body=s("An account keeps your tickets and certificates. It doesn’t make you a member and doesn’t commit you to anything.")
                actions=Box::new(move || view! {
                    <Button label=s("Log in") />
                    <Button kind=ButtonKind::Secondary label=s("Create an account") on_click=Callback::new(move |_| sheet.set(false)) />
                }.into_any()) />
            <h2 class="t-headline">"State block"</h2>
            <div class="g-row g-top">
                <div class="g-345"><StateBlock icon=Icon::Workshop title=s("No workshops this week") body=s("The next ones open on Sunday. You’ll get a note in Inbox when they do.")
                    action=Box::new(|| view! { <Button kind=ButtonKind::Secondary label=s("See past workshops") /> }.into_any()) /></div>
                <div class="g-345"><StateBlock icon=Icon::Alert title=s("The workshops didn’t load") body=s("The server answered with an error (503). Try again in a moment; if it keeps happening, write to the club.")
                    action=Box::new(|| view! { <Button kind=ButtonKind::Secondary label=s("Try again") /> }.into_any()) /></div>
                <div class="g-345"><StateBlock icon=Icon::Offline title=s("You’re offline") body=s("Your tickets and saved workshops still open. New ones show when you’re back online.") /></div>
                <div class="g-345"><StateBlock icon=Icon::Lock title=s("For IGEE students") body=s("This workshop is open to IGEE students. If you are one, add your student ID to your profile.")
                    action=Box::new(|| view! { <Button label=s("Complete your profile") /> }.into_any()) /></div>
            </div>
            <h2 class="t-headline">"Skeleton"</h2>
            <div class="g-row g-top">
                <div class="g-345"><SkeletonRow /></div>
                <div class="g-345"><SkeletonCard /></div>
            </div>
            <h2 class="t-headline">"Checkbox and switch"</h2>
            <div class="g-row">
                <Checkbox checked=c0 label=s("View") />
                <Checkbox checked=c1 label=s("Edit") />
                <Checkbox checked=c2 label=s("Edit") disabled=true />
                <Switch on=w0 label=s("Switch") />
                <Switch on=w1 label=s("Switch") />
                <Switch on=w1 label=s("Switch") disabled=true />
            </div>
        </div>
        <TabBar tabs=tabs selected=tab />
    }
}

/// P0.04 states with Figma's sample content, for side-by-side checks:
/// `#shell-<full|visitor|account|scrolled|loading|offline>[-ar|-fr][-day][-phone]`.
#[component]
pub fn ShellPreview(state: String) -> impl IntoView {
    use crate::controls::{ListCard, ListRow, RowEnd, SectionHeader, SkeletonRow};
    use crate::screens::shell::{PhoneShell, TabId, Who};
    let ui = expect_context::<Ui>();
    let who = match state.as_str() {
        "visitor" => Who::Visitor,
        "account" => Who::Account,
        _ => Who::PowerHolder,
    };
    let rows: [(&str, &str, &str, &str, &str, &str); 4] = [
        (
            "Embedded Systems",
            "Tue 8 Dec, 14:00, A103",
            "Systèmes embarqués",
            "Mar. 8 déc., 14:00, A103",
            "الأنظمة المدمجة",
            "الثلاثاء 8 ديسمبر، 14:00، A103",
        ),
        (
            "PCB design in KiCad",
            "Thu 10 Dec, 14:00, Lab B12",
            "Conception de PCB sous KiCad",
            "Jeu. 10 déc., 14:00, labo B12",
            "تصميم الدارات المطبوعة في KiCad",
            "الخميس 10 ديسمبر، 14:00، المخبر B12",
        ),
        (
            "Arduino first steps",
            "Sun 13 Dec, 10:00, A103",
            "Premiers pas avec Arduino",
            "Dim. 13 déc., 10:00, A103",
            "خطواتك الأولى مع Arduino",
            "الأحد 13 ديسمبر، 10:00، A103",
        ),
        (
            "Python for engineers",
            "Mon 14 Dec, 14:00, A103",
            "Python pour ingénieurs",
            "Lun. 14 déc., 14:00, A103",
            "Python للمهندسين",
            "الاثنين 14 ديسمبر، 14:00، A103",
        ),
    ];
    let lang = ui.lang.get_untracked();
    let pickl = move |en: &str, fr: &str, ar: &str| -> Signal<String> {
        s(match lang {
            wameedh_core::Lang::Fr => fr,
            wameedh_core::Lang::Ar => ar,
            _ => en,
        })
    };
    let loading = state == "loading";
    let content = if loading {
        view! { <div>{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }.into_any()
    } else {
        let list = rows
            .iter()
            .map(|r| view! { <ListRow title=pickl(r.0, r.2, r.4) caption=pickl(r.1, r.3, r.5) end=RowEnd::Chevron /> })
            .collect_view();
        view! {
            <SectionHeader title=Signal::derive(move || crate::i18n::t(ui.lang.get(), "this-week", None))
                action=Signal::derive(move || crate::i18n::t(ui.lang.get(), "see-all", None)) />
            <ListCard>{list}</ListCard>
        }
        .into_any()
    };
    if state == "scrolled" {
        // Scroll just far enough for the large title to pass under the bar, as in 27:990
        // (48 in English and French, 52 in Arabic).
        set_timeout(
            || {
                let h = document()
                    .query_selector(".top-bar-large")
                    .ok()
                    .flatten()
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                    .map_or(48, |e| e.offset_height());
                window().scroll_to_with_x_and_y(0.0, f64::from(h));
                let _ = window().dispatch_event(&web_sys::Event::new("scroll").unwrap());
            },
            std::time::Duration::from_millis(50),
        );
    }
    view! {
        <PhoneShell who=Signal::stored(who) selected=RwSignal::new(TabId::Workshops) inbox=3u32
            offline=state == "offline" on_inbox=Callback::new(|_| ()) on_search=Callback::new(|_| ())>
            {content}
        </PhoneShell>
    }
}

/// P0.05 states with Figma's sample content:
/// `#pcshell-<full|empty|collapsed|hover|loading|offline>[-ar|-fr][-day]`. The inspector's
/// content is a stand-in for P1.03, which comes with phase 1.
#[component]
pub fn PcShellPreview(state: String) -> impl IntoView {
    // `alone-<state>` is P0.07: nothing picked, the list alone, no inspector.
    let alone = state.starts_with("alone-");
    let state = state.trim_start_matches("alone-").to_string();
    use crate::controls::{Button, ListCard, ListRow, RowEnd, SearchField, SkeletonRow};
    use crate::icons::IconView;
    use crate::screens::shell::{Inspector, InspectorEmpty, ListPane, PcShell, Tool};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let p = move |en: &str, fr: &str, ar: &str| -> Signal<String> {
        s(match lang {
            wameedh_core::Lang::Fr => fr,
            wameedh_core::Lang::Ar => ar,
            _ => en,
        })
    };
    let tr =
        move |id: &'static str| Signal::derive(move || crate::i18n::t(ui.lang.get(), id, None));
    let rows: [(&str, &str, &str, &str, &str, &str); 4] = [
        (
            "Embedded Systems",
            "Tue 8 Dec, 14:00, A103",
            "Systèmes embarqués",
            "Mar. 8 déc., 14:00, A103",
            "الأنظمة المدمجة",
            "الثلاثاء 8 ديسمبر، 14:00، A103",
        ),
        (
            "PCB design in KiCad",
            "Thu 10 Dec, 14:00, Lab B12",
            "Conception de PCB sous KiCad",
            "Jeu. 10 déc., 14:00, labo B12",
            "تصميم الدارات المطبوعة في KiCad",
            "الخميس 10 ديسمبر، 14:00، المخبر B12",
        ),
        (
            "Arduino first steps",
            "Sun 13 Dec, 10:00, A103",
            "Premiers pas avec Arduino",
            "Dim. 13 déc., 10:00, A103",
            "خطواتك الأولى مع Arduino",
            "الأحد 13 ديسمبر، 10:00، A103",
        ),
        (
            "Python for engineers",
            "Mon 14 Dec, 14:00, A103",
            "Python pour ingénieurs",
            "Lun. 14 déc., 14:00, A103",
            "Python للمهندسين",
            "الاثنين 14 ديسمبر، 14:00، A103",
        ),
    ];
    let loading = state == "loading";
    let empty = state == "empty";
    let search = RwSignal::new(String::new());
    let list = if loading {
        let rows = (0..7).map(|_| view! { <SkeletonRow /> }).collect_view();
        if alone {
            view! { <div class="list-col">{rows}</div> }.into_any()
        } else {
            rows.into_any()
        }
    } else {
        let items = rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                view! {
                    <ListRow title=p(r.0, r.2, r.4) caption=p(r.1, r.3, r.5) end=RowEnd::Chevron
                        selected=Signal::stored(i == 0 && !empty && !alone) />
                }
            })
            .collect_view();
        view! { <ListCard>{items}</ListCard> }.into_any()
    };
    let inspector = if loading {
        (0..4)
            .map(|_| view! { <SkeletonRow /> })
            .collect_view()
            .into_any()
    } else if empty {
        view! { <InspectorEmpty icon=Icon::Workshop text=tr("pick-workshop") /> }.into_any()
    } else {
        let fact = |icon, text: Signal<String>| {
            view! {
                <p class="g-fact t-body"><IconView icon=icon size=20 />{text}</p>
            }
        };
        view! {
            <h2 class="g-inspector-title t-large-title">{p("Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة")}</h2>
            <p class="g-inspector-body t-body">{p("Program an STM32 from blinking an LED to reading sensors over I2C.", "Programmer un STM32, du clignotement d’une LED à la lecture de capteurs en I2C.", "برمج STM32 من إضاءة مصباح LED إلى قراءة المستشعرات عبر I2C.")}</p>
            <div class="g-facts">
                {fact(Icon::Calendar, p("Tue 8, Thu 10 and Sun 13 Dec, 14:00 to 16:00", "Mar. 8, jeu. 10 et dim. 13 déc., 14:00 à 16:00", "الثلاثاء 8 والخميس 10 والأحد 13 ديسمبر، من 14:00 إلى 16:00"))}
                {fact(Icon::Room, s("A103"))}
                {fact(Icon::Me, p("Mentors: Ayoub Bensalem, Lina Kaci", "Mentors : Ayoub Bensalem, Lina Kaci", "المؤطرون: أيوب بن سالم، لينا قاسي"))}
            </div>
            <Button label=p("Apply", "Candidater", "قدّم") />
        }
        .into_any()
    };
    view! {
        <PcShell expanded=RwSignal::new(state != "collapsed" && state != "hover") force_hover=state == "hover"
            tools=Tool::ALL.to_vec() selected=RwSignal::new("workshops") >
            <ListPane title=tr("tab-workshops") offline=state == "offline" alone=alone>
                <SearchField hint=tr("search-workshops") value=search clear_label=tr("clear-search") />
                {list}
            </ListPane>
            {(!alone).then(|| view! { <Inspector>{inspector}</Inspector> })}
        </PcShell>
    }
}

/// P0.06 states with Figma's sample results over the PC shell:
/// `#palette-<full|recent|none|searching|offline>[-ar|-fr][-day]`. The results are
/// Figma's; the real ones come from the search of each phase.
#[component]
pub fn PalettePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool};
    use fluent_bundle::FluentArgs;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let p = move |en: &str, fr: &str, ar: &str| -> String {
        match lang {
            Lang::Fr => fr,
            Lang::Ar => ar,
            _ => en,
        }
        .to_string()
    };
    let tr = move |id: &str| crate::i18n::t(lang, id, None);
    let item = |icon, title: String, meta: Option<String>| PaletteItem {
        icon,
        title,
        meta,
        run: Callback::new(|_| ()),
    };
    let recent = state == "recent";
    let query = RwSignal::new(match state.as_str() {
        "recent" => String::new(),
        "none" => "kikad".to_string(),
        _ => "kicad".to_string(),
    });
    let first = if recent {
        PaletteGroup {
            heading: tr("palette-recent"),
            items: vec![
                item(
                    Icon::Workshop,
                    p("Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة"),
                    Some(p("Tue 8 Dec", "Mar. 8 déc.", "الثلاثاء 8 ديسمبر")),
                ),
                item(
                    Icon::Me,
                    p("Ayoub Bensalem", "Ayoub Bensalem", "أيوب بن سالم"),
                    Some(tr("tool-people")),
                ),
            ],
        }
    } else {
        PaletteGroup {
            heading: tr("tab-workshops"),
            items: vec![
                item(
                    Icon::Workshop,
                    p(
                        "PCB design in KiCad",
                        "Conception de PCB sous KiCad",
                        "تصميم الدارات المطبوعة في KiCad",
                    ),
                    Some(p(
                        "Published, 18 of 24 seats",
                        "Publié, 18 places sur 24",
                        "منشورة، 18 من 24 مقعدًا",
                    )),
                ),
                item(
                    Icon::Workshop,
                    p(
                        "PCB design in KiCad 2025",
                        "Conception de PCB sous KiCad 2025",
                        "تصميم الدارات المطبوعة في KiCad 2025",
                    ),
                    Some(p("Past", "Passés", "السابقة")),
                ),
            ],
        }
    };
    let export = if recent {
        p(
            "Export applicants to CSV",
            "Exporter les candidats en CSV",
            "تصدير المترشحين إلى CSV",
        )
    } else {
        p(
            "Export KiCad applicants to CSV",
            "Exporter les candidats KiCad en CSV",
            "تصدير مترشحي KiCad إلى CSV",
        )
    };
    let actions = PaletteGroup {
        heading: tr("palette-actions"),
        items: vec![
            item(
                Icon::Plus,
                p("New workshop", "Nouvel atelier", "ورشة جديدة"),
                Some("Ctrl N".into()),
            ),
            item(Icon::Export, export, None),
        ],
    };
    let groups = vec![first, actions];
    let no_results = (state == "none").then(|| {
        let mut a = FluentArgs::new();
        a.set("query", "kikad");
        let line = crate::i18n::t(lang, "palette-none", Some(&a));
        let mut b = FluentArgs::new();
        b.set("suggestion", "KiCad");
        let hint = format!(
            "{} {}",
            tr("palette-none-hint"),
            crate::i18n::t(lang, "palette-did-you-mean", Some(&b))
        );
        (line, hint)
    });
    view! {
        <PcShell expanded=RwSignal::new(true) tools=Tool::ALL.to_vec() selected=RwSignal::new("workshops") >
            <span></span>
        </PcShell>
        <CommandPalette open=RwSignal::new(true) query=query groups=Signal::stored(groups)
            label=tr("jump") placeholder=tr("palette-placeholder")
            loading=state == "searching"
            offline=(state == "offline").then(|| tr("palette-offline"))
            no_results=no_results />
    }
}

/// P0.07 on iPhone, in Safari before Wameedh is on the Home Screen: Me with the Add to
/// Home Screen card, then Figma's sample rows, the tab bar above Safari's own bar:
/// `#iphone-<full|loading>[-ar|-fr][-day]`. The Me rows are stand-ins for P0.17.
#[component]
pub fn IphonePreview(state: String) -> impl IntoView {
    use crate::controls::{ListCard, ListRow, RowEnd, SkeletonRow};
    use crate::screens::shell::{HomeScreenCard, PhoneShell, TabId, Who};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let p = move |en: &str, fr: &str, ar: &str| -> Signal<String> {
        s(match lang {
            wameedh_core::Lang::Fr => fr,
            wameedh_core::Lang::Ar => ar,
            _ => en,
        })
    };
    let rows = if state == "loading" {
        view! { <div class="list-col">{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }
            .into_any()
    } else {
        view! {
            <ListCard>
                <ListRow title=p("My tickets", "Mes tickets", "تذاكري") caption=p("2 upcoming", "2 à venir", "2 قادمة") end=RowEnd::Chevron />
                <ListRow title=p("Certificates", "Certificats", "الشهادات") caption=p("1", "1", "1") end=RowEnd::Chevron />
                <ListRow title=p("Settings", "Paramètres", "الإعدادات") end=RowEnd::Chevron />
            </ListCard>
        }
        .into_any()
    };
    let title = Signal::derive(move || crate::i18n::t(ui.lang.get(), "tab-me", None));
    view! {
        <PhoneShell who=Signal::stored(Who::Account) selected=RwSignal::new(TabId::Me) inbox=0u32
            offline=false on_inbox=Callback::new(|_| ()) on_search=Callback::new(|_| ()) bare=true>
            <h1 class="me-title t-large-title">{title}</h1>
            <HomeScreenCard />
            {rows}
        </PhoneShell>
    }
}
