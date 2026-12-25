use super::*;

const DARK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="842" height="595"><rect width="842" height="595" fill="#171f29"/><circle cx="700" cy="120" r="130" fill="none" stroke="#fad15c" stroke-width="10"/></svg>"##;

fn words(name: &str) -> Words {
    Words {
        name: name.into(),
        first_name: name.split(' ').next().unwrap_or_default().into(),
        workshop: "Embedded Systems".into(),
        month: "December 2026".into(),
        president: "Yacine Ouali".into(),
        code: "W-2026-0142".into(),
        link: "https://wameedh.tech/verify/W-2026-0142".into(),
        ..Default::default()
    }
}

fn own(name: &str, long: &str) -> Certificate {
    let layout = format!(
        r##"{{"zones": [
        {{"id":"a","kind":"name","x":60,"y":190,"w":440,"h":110,"weight":500,"size":48,"colour":"#F5F5F0","align":"start","long":"{long}","leading":110,"smallest":24}},
        {{"id":"b","kind":"text","x":60,"y":318,"w":440,"h":64,"weight":500,"size":24,"colour":"#CCD4E0","leading":133,"runs":[{{"text":"took part in "}},{{"text":"{{workshop}}","bold":true,"underline":true}},{{"text":", {{month}} {{x}} #\"","italic":true,"size":18,"spacing":4}}]}},
        {{"id":"c","kind":"qr","x":60,"y":456,"w":90,"h":90,"colour":"#F5F5F0"}},
        {{"id":"d","kind":"code","x":160,"y":520,"w":120,"h":24,"font":"plex_mono","size":12,"colour":"#F5F5F0"}}]}}"##
    );
    Certificate {
        page: Some(Page {
            picture: Picture {
                kind: Kind::Svg,
                bytes: DARK.as_bytes().to_vec(),
            },
            fitted: false,
            paper: None,
        }),
        layout: serde_json::from_str(&layout).unwrap(),
        words: words(name),
        fonts: vec![],
        images: vec![],
    }
}

fn standard(name: &str) -> Certificate {
    Certificate {
        page: None,
        layout: serde_json::from_str(STANDARD).unwrap(),
        words: words(name),
        fonts: vec![],
        images: vec![],
    }
}

/// `SHOW=folder cargo test -p wameedh-draw` leaves the pictures there, to look at.
fn show(name: &str, c: &Certificate) {
    let picture = c.picture(842).unwrap();
    assert!(picture.starts_with(&[0xff, 0xd8]));
    if let Ok(to) = std::env::var("SHOW") {
        std::fs::write(format!("{to}/{name}.jpg"), picture).unwrap();
        std::fs::write(format!("{to}/{name}.pdf"), c.pdf().unwrap()).unwrap();
    }
}

#[test]
fn draws_the_standard_one_and_an_uploaded_one() {
    let long = "Abderrahmane Benmohamed-Bouzid";
    show("standard", &standard("Amina Belkacem"));
    show("standard-long", &standard(long));
    show("own", &own("Sara Meziane", "both"));
    show("own-two", &own(long, "two"));
    show("own-shrink", &own(long, "shrink"));
    show(
        "own-both",
        &own("Abderrahmane Benmohamed-Bouzid El Mokrani Ait Said", "both"),
    );
    show("own-arabic", &own("عبد الرحمن بن محمد بوزيد", "both"));
    let pdf = standard("Amina Belkacem").pdf().unwrap();
    assert!(pdf.starts_with(b"%PDF"));
}

#[test]
fn a_page_says_how_large_it_is() {
    let svg = Picture {
        kind: Kind::Svg,
        bytes: DARK.as_bytes().to_vec(),
    };
    let (w, h) = size_of(&svg).unwrap();
    assert!(is_a4(w, h), "{w} x {h}");
    let pdf = Picture {
        kind: Kind::Pdf,
        bytes: standard("A").pdf().unwrap(),
    };
    assert_eq!(size_of(&pdf), Ok((3508, 2480)), "A4 at 300 to the inch");
    assert!(is_a4(3508, 2480) && is_a4(1754, 1240));
    assert!(!is_a4(2480, 3508), "not standing");
    assert!(!is_a4(1920, 1080));
}

#[test]
fn a_file_that_isnt_what_it_says_is_refused() {
    let not = |kind, bytes: &[u8]| {
        size_of(&Picture {
            kind,
            bytes: bytes.to_vec(),
        })
        .is_err()
    };
    assert!(not(Kind::Pdf, b"hello"));
    assert!(not(Kind::Png, b"%PDF-1.4"));
    assert!(not(Kind::Svg, b"<html></html>"));
    assert!(read_font(b"hello").is_err());
}

#[test]
fn a_page_that_isnt_a4_stands_on_the_colour_of_its_edge() {
    let wide = DARK.replace("height=\"595\"", "height=\"400\"");
    let picture = Picture {
        kind: Kind::Svg,
        bytes: wide.into_bytes(),
    };
    let paper = edge_colour(&picture).unwrap();
    assert_eq!(paper, "#171f29");
    let page = Page {
        picture,
        fitted: true,
        paper: Some(paper),
    };
    let img = image::load_from_memory(&page_picture(&page, 842).unwrap())
        .unwrap()
        .to_rgb8();
    let [r, g, b] = img.get_pixel(5, 5).0;
    assert!(
        r.abs_diff(0x17) < 4 && g.abs_diff(0x1f) < 4 && b.abs_diff(0x29) < 4,
        "{r} {g} {b}"
    );
}

#[test]
fn a_font_says_its_family_and_its_style() {
    let f = read_font(include_bytes!("../fonts/IBMPlexSans-SemiBoldItalic.woff2")).unwrap();
    assert_eq!(
        (f.family.as_str(), f.weight, f.italic),
        ("IBM Plex Sans", 600, true)
    );
}

#[test]
fn only_the_fields_we_know_are_filled() {
    let w = words("Sara Meziane");
    assert_eq!(
        sheet::filled("{first name} in {workshop} {x} {", &w),
        "Sara in Embedded Systems {x} {"
    );
}
