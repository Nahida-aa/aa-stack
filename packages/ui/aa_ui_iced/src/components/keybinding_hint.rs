//! 快捷键提示 —— 对应 Zed `ui::KeybindingHint`（导航底部那一条）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::text;
use iced::Element;

pub struct KeybindingHint {
    label: String,
}

impl KeybindingHint {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into() }
    }

    pub fn into_element<'a, Message: Clone + 'a>(
        self,
        theme: &'a AppTheme,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        text(self.label).size(12.).color(colors.text_muted).into()
    }
}
