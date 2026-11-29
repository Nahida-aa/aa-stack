//! 分隔线 —— 对应 Zed `ui::Divider`。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::rule;
use iced::Element;

/// 方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// 1px 分隔线。
pub struct Divider {
    direction: DividerDirection,
    color: Option<iced::Color>,
}

impl Divider {
    pub fn horizontal() -> Self {
        Self {
            direction: DividerDirection::Horizontal,
            color: None,
        }
    }

    pub fn vertical() -> Self {
        Self {
            direction: DividerDirection::Vertical,
            color: None,
        }
    }

    /// Zed `DividerColor::BorderFaded` 用主题 `border_variant` 近似。
    pub fn faded(mut self) -> Self {
        self.color = None;
        self
    }

    pub fn color(mut self, color: iced::Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn into_element<'a, Message: Clone + 'a>(
        self,
        theme: &'a AppTheme,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        let color = self.color.unwrap_or(colors.border_variant);
        let line = match self.direction {
            DividerDirection::Horizontal => rule::horizontal(1.0),
            DividerDirection::Vertical => rule::vertical(1.0),
        };
        line.style(move |_| rule::Style {
            color,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        })
        .into()
    }
}
