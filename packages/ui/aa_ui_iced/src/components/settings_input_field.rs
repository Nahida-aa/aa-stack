//! 设置文本输入 —— 对应 Zed `SettingsInputField`（`settings_ui/src/components/input_field.rs`）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::text_input;
use iced::Element;

pub struct SettingsInputField<'a, Message> {
    value: String,
    placeholder: String,
    on_input: Box<dyn Fn(String) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> SettingsInputField<'a, Message> {
    pub fn new(
        value: impl Into<String>,
        placeholder: impl Into<String>,
        on_input: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            value: value.into(),
            placeholder: placeholder.into(),
            on_input: Box::new(on_input),
        }
    }

    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        text_input(&self.placeholder, &self.value)
            .on_input(move |text| (self.on_input)(text))
            .width(320.0)
            .padding([6, 8])
            .style(move |_, _| text_input::Style {
                background: iced::Background::Color(colors.element_background),
                border: iced::Border {
                    color: colors.border,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                icon: colors.text_muted,
                placeholder: colors.text_placeholder,
                value: colors.text,
                selection: colors.text_accent,
            })
            .into()
    }
}
