//! Choices kept between two runs, in the configuration folder of the user.

use std::path::PathBuf;

use crate::i18n::Lang;

#[derive(Default)]
pub struct Settings {
    /// `None` in check runs: nothing is read or written.
    file: Option<PathBuf>,
}

impl Settings {
    pub fn of_user() -> Self {
        Self::at(config_dir().map(|dir| dir.join("foldout").join("viewer.json")))
    }

    pub fn at(file: Option<PathBuf>) -> Self {
        Self { file }
    }

    pub fn lang(&self) -> Option<Lang> {
        let text = std::fs::read_to_string(self.file.as_ref()?).ok()?;
        let json: serde_json::Value = serde_json::from_str(&text).ok()?;
        Lang::from_tag(json.get("lang")?.as_str()?)
    }

    /// Failure is ignored: the choice is lost, the reading goes on.
    pub fn save_lang(&self, lang: Lang) {
        let Some(file) = &self.file else { return };
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let json = serde_json::json!({ "lang": lang.code() });
        let _ = std::fs::write(file, format!("{json}\n"));
    }
}

fn config_dir() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    if cfg!(windows) {
        var("APPDATA").map(PathBuf::from)
    } else {
        var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| Some(PathBuf::from(var("HOME")?).join(".config")))
    }
}

/// Flag, then saved choice, then display language of the system, then English.
pub fn choose_lang(flag: Option<&str>, saved: Option<Lang>, system: &[String]) -> Lang {
    flag.and_then(Lang::from_tag)
        .or(saved)
        .or_else(|| system.iter().find_map(|tag| Lang::from_tag(tag)))
        .unwrap_or(Lang::REFERENCE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_of_the_language_choice() {
        let fr = Lang::from_tag("fr").unwrap();
        let en = Lang::REFERENCE;
        let windows = ["fr-FR".to_owned()];
        assert_eq!(choose_lang(None, None, &windows), fr);
        assert_eq!(choose_lang(None, Some(en), &windows), en);
        assert_eq!(choose_lang(Some("fr"), Some(en), &[]), fr);
        assert_eq!(choose_lang(Some("xx"), None, &windows), fr);
        assert_eq!(
            choose_lang(None, None, &["de-DE".into(), "fr-BE".into()]),
            fr
        );
        assert_eq!(choose_lang(None, None, &[]), en);
    }

    #[test]
    fn the_choice_is_kept() {
        let dir = std::env::temp_dir().join(format!("foldout-settings-{}", std::process::id()));
        let settings = Settings::at(Some(dir.join("sub").join("viewer.json")));
        assert_eq!(settings.lang(), None);
        let fr = Lang::from_tag("fr").unwrap();
        settings.save_lang(fr);
        assert_eq!(settings.lang(), Some(fr));
        std::fs::write(dir.join("sub").join("viewer.json"), "{broken").unwrap();
        assert_eq!(settings.lang(), None);
        std::fs::remove_dir_all(&dir).unwrap();
        // Check runs hold no file.
        let none = Settings::default();
        none.save_lang(fr);
        assert_eq!(none.lang(), None);
    }
}
