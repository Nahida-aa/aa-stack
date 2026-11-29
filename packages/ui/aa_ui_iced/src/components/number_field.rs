//! 数字输入 —— 对应 Zed `NumberField`（`settings_ui/src/components/number_field.rs`）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::text_input;
use iced::Element;

pub struct NumberField<'a, Message> {
    value: String,
    on_input: Box<dyn Fn(String) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> NumberField<'a, Message> {
    /// `on_input` 收到原始文本，由宿主决定怎么解析。
    pub fn new(
        value: impl Into<String>,
        on_input: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            value: value.into(),
            on_input: Box::new(on_input),
        }
    }

    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        text_input("", &self.value)
            .on_input(move |text| (self.on_input)(text))
            .width(120.0)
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
