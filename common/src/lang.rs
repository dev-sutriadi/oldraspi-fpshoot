//! Indonesian or English, from the locale.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    Id,
    En,
}

impl Lang {
    pub fn from_env() -> Self {
        let value = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
            .unwrap_or_default();
        if value.starts_with("en") {
            Lang::En
        } else {
            Lang::Id
        }
    }

    pub fn pick(self, id: &'static str, en: &'static str) -> &'static str {
        match self {
            Lang::Id => id,
            Lang::En => en,
        }
    }
}
