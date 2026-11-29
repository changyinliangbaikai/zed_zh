use crate::{self as settings, RegisterSetting, Settings, SettingsContent, UiLanguageContent};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, RegisterSetting)]
pub struct UiLanguage(UiLanguageContent);

impl UiLanguage {
    pub fn locale_str(self) -> &'static str {
        match self.0 {
            UiLanguageContent::Chinese => "zh-CN",
            UiLanguageContent::English => "en",
        }
    }
}

impl Settings for UiLanguage {
    fn from_settings(content: &SettingsContent) -> Self {
        Self(content.ui_language.unwrap_or_default())
    }
}
