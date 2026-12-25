//! The app's own error codes (decision R4, 7 Dec 2026): a letter for the area and
//! three digits, shown on the one standard error page. People read the code to the
//! board; the meaning lives in `docs/error-codes.md`. A test keeps this list and that
//! file identical, so a code can never exist in one place only.

use serde::{Deserialize, Serialize};

macro_rules! codes {
    ($($variant:ident => $code:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, thiserror::Error)]
        pub enum ErrorCode {
            $(#[error($code)] #[serde(rename = $code)] $variant,)+
        }

        impl ErrorCode {
            pub const ALL: &'static [ErrorCode] = &[$(ErrorCode::$variant),+];

            /// The code as people see it, for example `D-503`.
            pub fn as_str(self) -> &'static str {
                match self { $(ErrorCode::$variant => $code,)+ }
            }

            pub fn parse(s: &str) -> Option<ErrorCode> {
                match s { $($code => Some(ErrorCode::$variant),)+ _ => None }
            }
        }
    };
}

codes! {
    W404 => "W-404",
    A401 => "A-401",
    A429 => "A-429",
    A403 => "A-403",
    A410 => "A-410",
    G409 => "G-409",
    G502 => "G-502",
    T403 => "T-403",
    D500 => "D-500",
    D409 => "D-409",
    D503 => "D-503",
    F413 => "F-413",
    F415 => "F-415",
    F400 => "F-400",
    F404 => "F-404",
    F422 => "F-422",
    F406 => "F-406",
    F500 => "F-500",
    F502 => "F-502",
    C404 => "C-404",
    N500 => "N-500",
    Q400 => "Q-400",
    Q503 => "Q-503",
    Q401 => "Q-401",
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Every code in docs/error-codes.md exists here, and nothing extra.
    #[test]
    fn matches_the_doc() {
        let doc = include_str!("../../../docs/error-codes.md");
        let in_doc: BTreeSet<&str> = doc
            .lines()
            .filter_map(|l| l.strip_prefix("| "))
            .filter_map(|l| l.split(' ').next())
            .filter(|c| c.len() == 5 && c.as_bytes()[1] == b'-')
            .collect();
        let in_code: BTreeSet<&str> = ErrorCode::ALL.iter().map(|c| c.as_str()).collect();
        assert_eq!(in_doc, in_code, "docs/error-codes.md and ErrorCode differ");
    }

    #[test]
    fn parse_round_trips() {
        for c in ErrorCode::ALL {
            assert_eq!(ErrorCode::parse(c.as_str()), Some(*c));
        }
    }
}
