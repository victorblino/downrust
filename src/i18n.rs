//! Interface language: the current `Lang` and every user-facing text in en, es and pt-BR.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

mod table;
pub use table::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "pt-BR")]
    PtBr,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Self::En, Self::Es, Self::PtBr];

    /// Always in its own language, so anyone can find theirs.
    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
            Self::PtBr => "Português (Brasil)",
        }
    }

    /// The language for a BCP 47 / POSIX locale such as "pt-BR", "es_MX.UTF-8" or "en-US"; English when unsupported.
    pub fn from_locale(locale: &str) -> Lang {
        match locale.get(..2).map(str::to_ascii_lowercase).as_deref() {
            Some("pt") => Self::PtBr,
            Some("es") => Self::Es,
            _ => Self::En,
        }
    }

    pub fn system() -> Lang {
        sys_locale::get_locale().map_or(Self::En, |l| Self::from_locale(&l))
    }
}

// Starts as pt-BR, the language the texts were written in; the app sets the real one on start.
static CURRENT: AtomicU8 = AtomicU8::new(Lang::PtBr as u8);

pub fn lang() -> Lang {
    Lang::ALL[CURRENT.load(Ordering::Relaxed) as usize]
}

pub fn set(l: Lang) {
    CURRENT.store(l as u8, Ordering::Relaxed);
}

fn pick(t: [&'static str; 3]) -> &'static str {
    t[lang() as usize]
}

/// `name => "en", "es", "pt-BR";` becomes `fn name() -> &'static str`.
macro_rules! texts {
    ($($name:ident => $en:literal, $es:literal, $pt:literal;)*) => {
        $(pub fn $name() -> &'static str { super::pick([$en, $es, $pt]) })*
        #[cfg(test)]
        pub const TEXTS: &[[&str; 3]] = &[$([$en, $es, $pt]),*];
    };
}

/// `name(arg: Type) => "en {arg}", ...;` becomes `fn name(arg: Type) -> String`.
macro_rules! formats {
    ($($name:ident($($arg:ident: $ty:ty),*) => $en:literal, $es:literal, $pt:literal;)*) => {
        $(pub fn $name($($arg: $ty),*) -> String {
            match super::lang() {
                super::Lang::En => format!($en),
                super::Lang::Es => format!($es),
                super::Lang::PtBr => format!($pt),
            }
        })*
        #[cfg(test)]
        pub const FORMATS: &[[&str; 3]] = &[$([$en, $es, $pt]),*];
    };
}
use {formats, texts};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_locales() {
        for (locale, l) in [
            ("pt-BR", Lang::PtBr),
            ("pt_PT", Lang::PtBr),
            ("es-MX", Lang::Es),
            ("es", Lang::Es),
            ("en-US", Lang::En),
            ("de-DE", Lang::En),
            ("", Lang::En),
        ] {
            assert_eq!(Lang::from_locale(locale), l, "{locale}");
        }
    }

    #[test]
    fn every_text_is_translated() {
        for t in TEXTS.iter().chain(FORMATS) {
            assert!(t.iter().all(|s| !s.is_empty()), "{t:?}");
        }
    }

    #[test]
    fn translations_keep_their_arguments() {
        let args = |s: &str| {
            let mut v: Vec<String> = s.split('{').skip(1).filter_map(|p| p.split_once('}')).map(|(a, _)| a.to_string()).collect();
            v.sort();
            v
        };
        for t in FORMATS {
            assert!(t.iter().all(|s| args(s) == args(t[0])), "{t:?}");
        }
    }

    #[test]
    fn lang_round_trips_in_settings_json() {
        assert_eq!(serde_json::to_string(&Lang::PtBr).unwrap(), "\"pt-BR\"");
        assert_eq!(serde_json::from_str::<Lang>("\"es\"").unwrap(), Lang::Es);
    }
}
