use serde::{Deserialize, Serialize};

mod en;
mod es;
mod format;
mod key;
mod pt_br;

pub use format::{
    format_cents, format_day_month, format_number, format_week_range, format_weekday_day_month,
    month_short, weekday_short,
};
pub use key::{ALL_KEYS, Key};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lang {
    En,
    PtBr,
    Es,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-BR",
            Self::Es => "es",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "en" | "en-US" => Some(Self::En),
            "pt-BR" | "pt" => Some(Self::PtBr),
            "es" | "es-ES" => Some(Self::Es),
            _ => None,
        }
    }

    pub fn all() -> [Self; 3] {
        [Self::En, Self::PtBr, Self::Es]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::PtBr => "Português (Brasil)",
            Self::Es => "Español",
        }
    }
}

pub fn t(lang: Lang, key: Key) -> &'static str {
    match lang {
        Lang::En => en::text(key),
        Lang::PtBr => pt_br::text(key),
        Lang::Es => es::text(key),
    }
}
