//! Debug addresses of the year recap (P8.05): Figma's Amina Belkacem, without Roboko and Hack
//! It, which come with phase 6.

use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_core::Lang;
use wameedh_supa::recap::Recap;

use crate::app::Ui;
use crate::screens::recap::{RecapPage, RecapState};
use crate::screens::recap_story::{StoryActs, StoryPictures};
use crate::shared::load::Load;

/// What the app starts a year with (`app.recap_first` in the database).
pub fn first_screens() -> Value {
    json!([
        { "id": "opening", "kind": "opening", "back": "trace", "layers": [
            { "id": "title", "kind": "text", "say": "opening", "style": "display", "colour": "ink", "anim": "rise", "starts": "trace", "delay": 0 },
            { "id": "line", "kind": "text", "say": "opening-line", "style": "body", "colour": "copy", "anim": "rise", "starts": "after", "delay": 0 }] },
        { "id": "year", "kind": "year", "back": "trace", "layers": [
            { "id": "moments", "kind": "moments", "anim": "rise", "starts": "trace", "delay": 0 }] },
        { "id": "numbers", "kind": "numbers", "back": "trace", "layers": [
            { "id": "evenings", "kind": "number", "stat": "evenings", "as": "number", "anim": "count", "starts": "trace", "delay": 0 },
            { "id": "hours", "kind": "number", "stat": "hours", "as": "number", "anim": "count", "starts": "trace", "delay": 0 },
            { "id": "tasks", "kind": "number", "stat": "tasks", "as": "number", "anim": "count", "starts": "trace", "delay": 0 }] },
        { "id": "stars", "kind": "stars", "back": "trace", "layers": [
            { "id": "stars", "kind": "number", "stat": "stars", "as": "stars", "anim": "stars", "starts": "trace", "delay": 0 }] },
        { "id": "pictures", "kind": "pictures", "back": "trace", "layers": [
            { "id": "title", "kind": "text", "say": "pictures", "style": "title", "colour": "ink", "anim": "rise", "starts": "trace", "delay": 0 },
            { "id": "sheet", "kind": "pictures", "what": "in", "count": 6, "anim": "rise", "starts": "after", "delay": 0 }] },
        { "id": "picture", "kind": "picture", "back": "trace", "layers": [
            { "id": "one", "kind": "pictures", "what": "one", "count": 1, "anim": "rise", "starts": "trace", "delay": 0 },
            { "id": "line", "kind": "text", "say": "picture", "style": "heading", "colour": "ink", "anim": "rise", "starts": "after", "delay": 0 }] },
        { "id": "took", "kind": "took", "back": "trace", "layers": [
            { "id": "title", "kind": "text", "say": "took", "style": "title", "colour": "ink", "anim": "rise", "starts": "trace", "delay": 0 },
            { "id": "sheet", "kind": "pictures", "what": "took", "count": 3, "anim": "rise", "starts": "after", "delay": 0 },
            { "id": "line", "kind": "text", "say": "took-line", "style": "body", "colour": "copy", "anim": "rise", "starts": "after", "delay": 0 }] },
        { "id": "light", "kind": "light", "back": "trace", "layers": [
            { "id": "thanks", "kind": "text", "say": "thanks", "style": "display", "colour": "ink", "anim": "rise", "starts": "after", "delay": 0 },
            { "id": "line", "kind": "text", "say": "thanks-line", "style": "heading", "colour": "copy", "anim": "rise", "starts": "after", "delay": 0 }] }
    ])
}

/// Amina's.
pub fn amina(lang: Lang) -> Recap {
    let say = |en: &str, fr: &str, ar: &str| -> String {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .into()
    };
    let open = say("Open day", "Portes ouvertes", "اليوم المفتوح");
    let es = say("Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة");
    let arduino = say(
        "Intro to Arduino",
        "Initiation à Arduino",
        "مدخل إلى أردوينو",
    );
    let rami = say("Rami", "Rami", "رامي");
    let shot = |id: &str, seconds: Option<u32>, with: bool| {
        json!({ "id": id, "kind": if seconds.is_some() { "video" } else { "picture" }, "seconds": seconds,
            "album": open, "day": "2026-12-12", "with": if with { vec![rami.clone()] } else { vec![] } })
    };
    serde_json::from_value(json!({
        "year": 2026, "person": "amina",
        "name": say("Amina Belkacem", "Amina Belkacem", "أمينة بلقاسم"),
        "screens": first_screens(),
        "facts": {
            "numbers": { "evenings": 23, "hours": 41, "tasks": 11, "stars": 4, "took": 412, "workshops": 9, "certificates": 2 },
            "moments": [
                { "kind": "first", "day": "2026-10-04", "place": arduino, "room": "A103", "ever": true },
                { "kind": "took", "day": "2026-12-12", "place": open, "n": 38 },
                { "kind": "helped", "day": "2027-01-16", "place": say("PCB design", "Conception de PCB", "تصميم PCB"), "n": 3 },
                { "kind": "certificate", "day": "2027-03-14", "place": es },
                { "kind": "last", "day": "2027-06-08", "n": 23 }],
            "first": "2026-10-04", "last": "2027-06-08", "most": es },
        "pictures": 38, "videos": 3,
        "in": [shot("1.a", None, false), shot("2.a", None, false), shot("3.a", Some(42), false),
               shot("4.a", None, false), shot("5.a", None, false), shot("6.a", None, false), shot("1.b", None, true)],
        "took": [shot("7.a", None, false), shot("8.a", None, false), shot("9.a", None, false)],
        "most_took": es
    }))
    .expect("the sample")
}

/// The design's stand-in pictures, small and large.
pub fn pictures() -> StoryPictures {
    let thumbs = crate::screens::media::debug_thumbs();
    StoryPictures {
        small: thumbs,
        large: thumbs,
        backs: thumbs,
    }
}

#[component]
pub fn RecapPreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let mut r = amina(lang);
    let steps = [
        "opening", "year", "numbers", "stars", "pictures", "picture", "took", "light", "thanks",
    ];
    let mut step = steps.iter().position(|s| *s == state).unwrap_or(0);
    match state.as_str() {
        "saved" | "notsaved" => step = 8,
        // Not on the Media team: the ones they took aren't there.
        "nomedia" => {
            r.facts.numbers.remove("took");
            r.facts.moments.retain(|m| m.kind != "took");
            r.took.clear();
            step = 6;
        }
        "noposts" => {
            r.no_posts = true;
            (r.pictures, r.videos) = (0, 0);
            r.inside.clear();
            r.took.clear();
            r.facts.numbers.remove("took");
            step = 5;
        }
        "long" => {
            r.name = match lang {
                Lang::Ar => "عبد الرحمن المصطفى بن عبد القادر",
                _ => "Abd-Errahmane-Mustapha Benabdelkader",
            }
            .into();
        }
        "waiting" => {
            r = Recap {
                year: 2026,
                waits: true,
                on: Some("2027-06-28".into()),
                ..Default::default()
            };
        }
        "later" => {
            r = Recap {
                year: 2026,
                waits: true,
                ..Default::default()
            };
        }
        _ => {}
    }
    let st = RwSignal::new(match state.as_str() {
        "loading" => RecapState::Loading,
        "none" => Load::Error("W-404".into()),
        "lost" => Load::Error("D-503".into()),
        "error" => Load::Error("D-500".into()),
        _ => Load::Ready(r),
    });
    let saved = Signal::stored(match state.as_str() {
        "saved" => Some(Ok(())),
        "notsaved" => Some(Err("F-500".to_string())),
        _ => None,
    });
    let nothing = Callback::new(|()| ());
    let acts = StoryActs {
        close: nothing,
        all: nothing,
        open: Callback::new(|_| ()),
        save: nothing,
    };
    let step = RwSignal::new(step);
    let story = pictures();
    let screen = move |phone: bool| {
        view! {
            <RecapPage state=st year=Signal::stored(2026) step=step pictures=story acts=acts saved=saved
                saving=Signal::stored(false) phone=phone on_retry=nothing />
        }
        .into_any()
    };
    super::badges::framed(screen, "me")
}

/// Figma's year of recaps (302:33222), Amina's beside it.
#[component]
pub fn RecapAdminPreview(state: String) -> impl IntoView {
    use crate::screens::recap_admin::{AdminActs, AdminLook, RecapAdminPage};
    use wameedh_supa::recap::RecapAdmin;
    let lang = expect_context::<Ui>().lang.get_untracked();
    let say = |en: &str, fr: &str, ar: &str| -> String {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .into()
    };
    let media = say("Media", "Média", "الإعلام");
    let board = say("Board", "Bureau", "المكتب");
    let mut screens = first_screens();
    let seven = screens.as_array_mut().map(|l| {
        l.pop();
        l.clone()
    });
    let mut a: RecapAdmin = serde_json::from_value(json!({
        "may": true, "year": 2026, "now": 2026, "years": [2026, 2025], "state": "draft", "people": 214,
        "send_on": "2027-06-28T10:00",
        "templates": [
            { "id": "t1", "name": say("First years 2026", "Premières années 2026", "طلبة السنة الأولى 2026"), "who": "batch", "batch": 2026, "people": 86, "screens": seven, "changed": "2027-06-22T10:40" },
            { "id": "t2", "name": say("Media team", "Équipe média", "فريق الإعلام"), "who": "title", "title": "a", "title_name": media, "people": 14, "screens": first_screens(), "changed": "2027-06-21T09:00" },
            { "id": "t3", "name": say("The board", "Le bureau", "المكتب"), "who": "title", "title": "b", "title_name": board, "people": 9, "screens": first_screens(), "changed": "2027-06-21T09:00" },
            { "id": "t4", "who": "rest", "people": 105, "screens": seven, "changed": "2027-06-20T09:00" }],
        "batches": [{ "batch": 2026, "people": 86 }, { "batch": 2025, "people": 71 }],
        "titles": [{ "id": "a", "name": media, "people": 14 }, { "id": "b", "name": board, "people": 9 }],
        "folk": [
            { "id": "amina", "name": say("Amina Belkacem", "Amina Belkacem", "أمينة بلقاسم"), "gets": true },
            { "id": "hana", "name": say("Hana Meziane", "Hana Meziane", "هناء مزيان") }]
    }))
    .expect("the sample");
    let look = AdminLook::new();
    let mut theirs = amina(lang);
    look.step.set(1);
    look.person.set("amina".into());
    match state.as_str() {
        "days" | "ready" | "sent" | "notsent" => {
            (a.from, a.until) = (Some("2027-06-28".into()), Some("2027-07-31".into()));
            a.state = match state.as_str() {
                "days" => "draft",
                "sent" => "sent",
                _ => "ready",
            }
            .into();
            (a.total, a.sent_to) = (214, Some(214));
            a.failed = state == "notsent";
        }
        "preparing" => (a.state, a.total, a.done) = ("preparing".into(), 214, 96),
        "nothing" => {
            theirs = Recap {
                name: a.folk[1].name.clone(),
                nothing: true,
                ..Default::default()
            };
            look.person.set("hana".into());
        }
        "reads" => a.may = false,
        _ => {}
    }
    look.fill(&a);
    look.templates.set(matches!(
        state.as_str(),
        "templates" | "add" | "addnone" | "remove" | "notsaved"
    ));
    if state == "add" || state == "addnone" {
        look.add(&a);
        look.tried.set(state == "addnone");
        if state == "add" {
            look.name.set(say("Batch 2025", "Promo 2025", "دفعة 2025"));
            look.batch.set("2025".into());
        }
    }
    if state == "remove" {
        look.removing.set(Some(a.templates[1].clone()));
    }
    if state == "notsaved" {
        look.failed
            .set(Some(("rca-not-saved", "D-503".to_string())));
    }
    look.theirs.set(Load::Ready(theirs));
    let st = RwSignal::new(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(a),
    });
    let nothing = Callback::new(|()| ());
    let some = Callback::new(|_: String| ());
    let acts = AdminActs {
        prepare: nothing,
        again: nothing,
        send: nothing,
        add: nothing,
        order: Callback::new(|_| ()),
        remove: some,
        template: some,
        edit: some,
        retry: nothing,
        back: nothing,
    };
    let story = pictures();
    let today = wameedh_core::date::Day::parse("2027-06-22").expect("a day");
    let screen = move |phone: bool| {
        view! { <RecapAdminPage state=st look=look acts=acts pictures=story offline=Signal::stored(false) today=today phone=phone /> }
            .into_any()
    };
    super::badges::framed(screen, "people")
}

/// Figma's First years 2026 with "Welcome from the board" (377:58594), and Amina's own
/// (330:48866).
#[component]
pub fn RecapEditorPreview(state: String) -> impl IntoView {
    use crate::screens::recap_editor::{
        EditorActs, EditorLook, RecapEditor, Removed, Sending, Whose,
    };
    use wameedh_supa::recap::{Back, Screen, Template};
    let lang = expect_context::<Ui>().lang.get_untracked();
    let say = |en: &str, fr: &str, ar: &str| -> String {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .into()
    };
    let mut r = amina(lang);
    r.files.insert(
        "1.z".into(),
        Back {
            name: "group-2026.jpg".into(),
            video: false,
        },
    );
    let mut screens: Vec<Screen> = r.screens.clone();
    let person = matches!(
        state.as_str(),
        "person"
            | "sheet"
            | "removed"
            | "choose"
            | "personadd"
            | "personadded"
            | "emptytext"
            | "saving"
            | "saved"
            | "notsaved"
            | "reset"
    );
    if !person {
        screens.retain(|s| !matches!(s.id.as_str(), "picture" | "took"));
        let own: Screen = serde_json::from_value(json!({
            "id": "own", "kind": "own", "back": "file", "file": "1.z",
            "name": say("Welcome from the board", "Bienvenue du bureau", "ترحيب المكتب"),
            "layers": [
                { "id": "hello", "kind": "text", "style": "title", "colour": "ink", "anim": "rise", "starts": "after", "delay": 2,
                  "text": say("{name}, welcome to the family.", "{name}, bienvenue dans la famille.", "{name}، مرحبًا بك في العائلة.") },
                { "id": "next", "kind": "text", "style": "body", "colour": "copy", "anim": "rise", "starts": "after", "delay": 0,
                  "text": say("Your first year at Wameedh. See you in October for the next one.", "Ta première année à Wameedh. Rendez-vous en octobre pour la suivante.", "سنتك الأولى في وميض. نلتقي في أكتوبر للسنة القادمة.") },
                { "id": "line", "kind": "trace" }]
        }))
        .expect("the sample");
        let at = screens.len() - 1;
        screens.insert(at, own);
    }
    if state == "without" {
        r.facts.numbers.remove("stars");
    }
    let look = EditorLook::new();
    let whose = if person {
        Whose::Person {
            id: "amina".into(),
            name: r.name.clone(),
            posted: Some("2027-06-28".into()),
        }
    } else {
        Whose::Template(Template {
            id: "t1".into(),
            name: Some(say(
                "First years 2026",
                "Premières années 2026",
                "طلبة السنة الأولى 2026",
            )),
            who: "batch".into(),
            batch: Some(2026),
            people: 86,
            ..Default::default()
        })
    };
    let sheet = r.inside[1].clone();
    r.edited = person;
    look.show(whose, screens);
    look.at.set(
        match state.as_str() {
            "number" | "without" => "stars",
            "sheet" | "removed" | "choose" => "pictures",
            _ if person => "picture",
            _ => "own",
        }
        .into(),
    );
    match state.as_str() {
        "text" => look.layer.set(Some("hello".into())),
        "number" => look.layer.set(Some("stars".into())),
        "unread" => look
            .sending
            .set(Sending::Failed("group-2026.heic".into(), "F-415".into())),
        "sending" => look.sending.set(Sending::Going(64)),
        "addscreen" | "personadd" => look.adding.set(true),
        "addlayer" => look.adding_layer.set(true),
        "added" | "personadded" => {
            look.added
                .set(Some(crate::i18n::t(lang, "rcp-s-picture", None)))
        }
        "removed" => look.removed.set(Some(Removed {
            screen: "pictures".into(),
            layer: "sheet".into(),
            was: None,
            shot: sheet,
        })),
        "choose" => {
            look.ticked.set(vec!["1.a".into(), "2.a".into()]);
            look.choosing.set(Some("sheet".into()));
        }
        "emptytext" => {
            look.change_screen("picture", |s| {
                s.layers[1].say = None;
                s.layers[1].text = Some(String::new());
            });
            look.tried.set(true);
        }
        "saving" => {
            look.was.set(Vec::new());
            look.saving.set(true);
        }
        "saved" => look.saved.set(true),
        "notsaved" => {
            look.was.set(Vec::new());
            look.failed.set(Some("D-500".into()));
        }
        "reset" => look.resetting.set(true),
        "play" => look.playing.set(true),
        _ => {}
    }
    look.recap.set(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(r),
    });
    let nothing = Callback::new(|()| ());
    let acts = EditorActs {
        save: nothing,
        file: Callback::new(|_| ()),
        reset: nothing,
        retry: nothing,
        back: nothing,
    };
    let story = pictures();
    let screen = move |phone: bool| {
        view! { <RecapEditor look=look acts=acts pictures=story offline=Signal::stored(false) phone=phone /> }.into_any()
    };
    super::badges::framed(screen, "people")
}
