//! A ZIP put together on the device (P5.10), a file at a time. Pictures and videos are
//! already compressed, so they are stored as they are.

use wameedh_core::date::Day;

/// The checksum a ZIP keeps of each file, over parts that arrive one after the other.
pub struct Crc(u32);

const fn table() -> [u32; 256] {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 == 1 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
}
static TABLE: [u32; 256] = table();

impl Crc {
    pub fn new() -> Self {
        Self(!0)
    }
    pub fn add(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = TABLE[((self.0 ^ u32::from(*b)) & 0xFF) as usize] ^ (self.0 >> 8);
        }
    }
    pub fn end(self) -> u32 {
        !self.0
    }
}

struct Entry {
    name: String,
    crc: u32,
    size: u32,
    at: u32,
    day: u16,
}

#[derive(Default)]
pub struct Zip {
    entries: Vec<Entry>,
    at: u64,
}

impl Zip {
    /// How big it is so far.
    pub fn size(&self) -> u64 {
        self.at
    }

    /// What goes just before a file's own bytes. None when a ZIP of this kind can't hold it
    /// (4 GB in all).
    pub fn file(&mut self, name: &str, crc: u32, size: u64, day: Option<Day>) -> Option<Vec<u8>> {
        let at = u32::try_from(self.at).ok()?;
        let size32 = u32::try_from(size).ok()?;
        // Its day, as MS-DOS wrote it.
        let day = day.map_or(33, |d| {
            let year = (d.year.clamp(1980, 2107) - 1980) as u16;
            (year << 9) | (u16::from(d.month) << 5) | u16::from(d.day)
        });
        let e = Entry {
            name: name.to_string(),
            crc,
            size: size32,
            at,
            day,
        };
        let mut out = vec![0x50, 0x4B, 3, 4];
        e.common(&mut out);
        out.extend(0u16.to_le_bytes());
        out.extend(e.name.as_bytes());
        self.at += out.len() as u64 + size;
        self.entries.push(e);
        Some(out)
    }

    /// The list of files that ends the ZIP.
    pub fn end(self) -> Option<Vec<u8>> {
        let at = u32::try_from(self.at).ok()?;
        let mut out = Vec::new();
        for e in &self.entries {
            out.extend([0x50, 0x4B, 1, 2]);
            out.extend(20u16.to_le_bytes());
            e.common(&mut out);
            // No extra, no comment, one disk, no attributes.
            out.extend([0; 12]);
            out.extend(e.at.to_le_bytes());
            out.extend(e.name.as_bytes());
        }
        let size = out.len() as u32;
        let n = u16::try_from(self.entries.len()).ok()?;
        out.extend([0x50, 0x4B, 5, 6, 0, 0, 0, 0]);
        out.extend(n.to_le_bytes());
        out.extend(n.to_le_bytes());
        out.extend(size.to_le_bytes());
        out.extend(at.to_le_bytes());
        out.extend([0, 0]);
        Some(out)
    }
}

impl Entry {
    /// The part both places say the same way: version, UTF-8 names, stored, its day, its
    /// checksum, its size twice, and the length of its name.
    fn common(&self, out: &mut Vec<u8>) {
        out.extend(20u16.to_le_bytes());
        out.extend(0x0800u16.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out.extend(self.day.to_le_bytes());
        out.extend(self.crc.to_le_bytes());
        out.extend(self.size.to_le_bytes());
        out.extend(self.size.to_le_bytes());
        out.extend((self.name.len() as u16).to_le_bytes());
    }
}

/// A name for a file on any computer.
pub fn clean(name: &str) -> String {
    let s: String = name
        .chars()
        .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
        .map(|c| {
            if c.is_control() || r#"\/:*?"<>|"#.contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect();
    let s = s.trim().trim_matches('.');
    if s.is_empty() {
        "Wameedh".into()
    } else {
        s.to_string()
    }
}

/// `name`, or "name (2)" when the folder has one already. Computers don't tell capitals apart.
pub fn unlike(taken: &mut std::collections::HashSet<String>, folder: &str, name: &str) -> String {
    let (stem, ending) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (name, String::new()),
    };
    let mut path = format!("{folder}{name}");
    let mut n = 2;
    while !taken.insert(path.to_lowercase()) {
        path = format!("{folder}{stem} ({n}){ending}");
        n += 1;
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checksum_is_the_known_one() {
        let mut c = Crc::new();
        c.add(b"1234");
        c.add(b"56789");
        assert_eq!(c.end(), 0xCBF4_3926);
    }

    #[test]
    fn each_file_is_where_the_list_says() {
        let mut z = Zip::default();
        let mut out = Vec::new();
        for (name, bytes) in [("Session 1/a.jpg", &b"abc"[..]), ("صورة.jpg", b"de")] {
            let mut c = Crc::new();
            c.add(bytes);
            let day = Day::parse("2026-12-06");
            out.extend(z.file(name, c.end(), bytes.len() as u64, day).unwrap());
            out.extend(bytes);
            assert_eq!(z.size(), out.len() as u64);
        }
        let list = out.len() as u32;
        out.extend(z.end().unwrap());
        let u32_at = |i: usize| u32::from_le_bytes(out[i..i + 4].try_into().unwrap());
        let end = out.len() - 22;
        assert_eq!(&out[end..end + 4], b"PK\x05\x06");
        assert_eq!(u32_at(end + 16), list);
        let first = list as usize;
        assert_eq!(&out[first..first + 4], b"PK\x01\x02");
        assert_eq!(u32_at(first + 42), 0);
        let second = first + 46 + "Session 1/a.jpg".len();
        let at = u32_at(second + 42) as usize;
        assert_eq!(&out[at..at + 4], b"PK\x03\x04");
        assert_eq!(
            &out[at + 30..at + 30 + "صورة.jpg".len()],
            "صورة.jpg".as_bytes()
        );
        // Python's own reader, when asked: WAMEEDH_ZIP=path cargo test.
        if let Ok(p) = std::env::var("WAMEEDH_ZIP") {
            std::fs::write(p, &out).unwrap();
        }
    }

    #[test]
    fn names_are_safe_and_never_twice_the_same() {
        assert_eq!(clean("\u{2068}Git: why?\u{2069}"), "Git- why-");
        assert_eq!(clean(".."), "Wameedh");
        let mut taken = std::collections::HashSet::new();
        assert_eq!(unlike(&mut taken, "S/", "a.jpg"), "S/a.jpg");
        assert_eq!(unlike(&mut taken, "S/", "A.jpg"), "S/A (2).jpg");
        assert_eq!(unlike(&mut taken, "T/", "a.jpg"), "T/a.jpg");
    }
}
