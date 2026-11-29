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

#[cfg(test)]
mod tests {
    use gpui::{App, UpdateGlobal};

    use crate::{Settings, SettingsStore, UiLanguage};

    #[gpui::test]
    fn test_ui_language_preference(cx: &mut App) {
        crate::init_local_editor(cx);
        assert_eq!(UiLanguage::get_global(cx).locale_str(), "zh-CN");

        SettingsStore::update_global(cx, |store, cx| {
            store.set_user_settings(r#"{"ui_language":"en"}"#, cx).unwrap();
        });
        assert_eq!(UiLanguage::get_global(cx).locale_str(), "en");

        SettingsStore::update_global(cx, |store, cx| {
            store.set_user_settings("{}", cx).unwrap();
        });
        assert_eq!(UiLanguage::get_global(cx).locale_str(), "zh-CN");
    }
}
