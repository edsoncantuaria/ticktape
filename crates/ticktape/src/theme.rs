use iced::border::Radius;
use iced::widget::button::{Status as ButtonStatus, Style as ButtonStyle};
use iced::widget::container::Style as ContainerStyle;
use iced::widget::rule::{self, Style as RuleStyle};
use iced::widget::text_input::{Status as TextInputStatus, Style as TextInputStyle};
use iced::{Background, Border, Color, Shadow, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppThemeKind {
    Dark,
    Light,
}

pub fn kind_from_str(s: &str) -> AppThemeKind {
    match s {
        "light" => AppThemeKind::Light,
        _ => AppThemeKind::Dark,
    }
}

fn hex(c: &str) -> Color {
    let c = c.trim_start_matches('#');
    let r = u8::from_str_radix(&c[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&c[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&c[4..6], 16).unwrap_or(0);
    Color::from_rgb8(r, g, b)
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub hairline: Color,
    pub text: Color,
    pub secondary: Color,
    pub vermilion: Color,
    pub amber: Color,
    pub green: Color,
}

pub fn palette(kind: AppThemeKind) -> Palette {
    match kind {
        AppThemeKind::Dark => Palette {
            bg: hex("#111110"),
            panel: hex("#1A1A18"),
            hairline: hex("#2E2D2A"),
            text: hex("#F2EEE4"),
            secondary: hex("#9A968B"),
            vermilion: hex("#E8452A"),
            amber: hex("#E0961F"),
            green: hex("#4FB383"),
        },
        AppThemeKind::Light => Palette {
            bg: hex("#F1EDE3"),
            panel: hex("#E6E1D8"),
            hairline: hex("#C9C3B8"),
            text: hex("#181816"),
            secondary: hex("#5C574F"),
            vermilion: hex("#C42E15"),
            amber: hex("#8A5A00"),
            green: hex("#2E7D52"),
        },
    }
}

pub fn build_theme(kind: AppThemeKind) -> Theme {
    let p = palette(kind);
    let palette = iced::theme::Palette {
        background: p.bg,
        text: p.text,
        primary: p.vermilion,
        success: p.green,
        danger: p.vermilion,
        warning: p.amber,
    };
    Theme::custom("ticktape".to_string(), palette)
}

fn radius4() -> Radius {
    Radius::from(4.0)
}

/// Neutral primary action (ink-on-paper / paper-on-charcoal). NOT for punch/stop.
pub fn button_primary(kind: AppThemeKind) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(kind);
    move |_t, status| {
        let (bg, text_c) = match status {
            ButtonStatus::Active => (p.text, p.bg),
            ButtonStatus::Hovered => (p.secondary, p.bg),
            ButtonStatus::Pressed => (p.text, p.bg),
            ButtonStatus::Disabled => (p.hairline, p.secondary),
        };
        let border_color = match status {
            ButtonStatus::Hovered => p.text,
            _ => p.text,
        };
        ButtonStyle {
            background: Some(Background::Color(bg)),
            text_color: text_c,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: radius4(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Vermilion punch/stop button ONLY.
pub fn button_punch(kind: AppThemeKind) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(kind);
    move |_t, status| {
        let (bg, text_c) = match status {
            ButtonStatus::Active => (p.vermilion, Color::WHITE),
            ButtonStatus::Hovered => {
                let bg2 = Color {
                    r: (p.vermilion.r + 0.08).min(1.0),
                    g: (p.vermilion.g + 0.08).min(1.0),
                    b: (p.vermilion.b + 0.08).min(1.0),
                    a: 1.0,
                };
                (bg2, Color::WHITE)
            }
            ButtonStatus::Pressed => (p.vermilion, Color::WHITE),
            ButtonStatus::Disabled => (p.secondary, p.bg),
        };
        ButtonStyle {
            background: Some(Background::Color(bg)),
            text_color: text_c,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radius4(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Danger action (delete). Vermilion-tinted, used only with confirmation.
pub fn button_danger(kind: AppThemeKind) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(kind);
    move |_t, status| {
        let (bg, text_c, border) = match status {
            ButtonStatus::Active => (p.panel, p.vermilion, p.vermilion),
            ButtonStatus::Hovered => (p.vermilion, Color::WHITE, p.vermilion),
            ButtonStatus::Pressed => (p.vermilion, Color::WHITE, p.vermilion),
            ButtonStatus::Disabled => (p.panel, p.secondary, p.hairline),
        };
        ButtonStyle {
            background: Some(Background::Color(bg)),
            text_color: text_c,
            border: Border {
                color: border,
                width: 1.0,
                radius: radius4(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Segmented choice item. Active = inverted ink/paper, inactive = hairline.
pub fn button_segmented(
    kind: AppThemeKind,
    active: bool,
) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(kind);
    move |_t, status| {
        let (bg, text_c, border) = if active {
            match status {
                ButtonStatus::Hovered => (p.text, p.bg, p.text),
                ButtonStatus::Pressed => (p.text, p.bg, p.text),
                ButtonStatus::Disabled => (p.secondary, p.bg, p.secondary),
                ButtonStatus::Active => (p.text, p.bg, p.text),
            }
        } else {
            match status {
                ButtonStatus::Hovered => (p.hairline, p.text, p.secondary),
                ButtonStatus::Pressed => (p.hairline, p.text, p.text),
                ButtonStatus::Disabled => (p.panel, p.secondary, p.hairline),
                ButtonStatus::Active => (p.panel, p.text, p.hairline),
            }
        };
        ButtonStyle {
            background: Some(Background::Color(bg)),
            text_color: text_c,
            border: Border {
                color: border,
                width: 1.0,
                radius: radius4(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn button_secondary(kind: AppThemeKind) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(kind);
    move |_t, status| {
        let bg = match status {
            ButtonStatus::Active => Background::Color(p.panel),
            ButtonStatus::Hovered => Background::Color(p.hairline),
            ButtonStatus::Pressed => Background::Color(p.hairline),
            ButtonStatus::Disabled => Background::Color(p.panel),
        };
        let text_c = match status {
            ButtonStatus::Disabled => p.secondary,
            _ => p.text,
        };
        ButtonStyle {
            background: Some(bg),
            text_color: text_c,
            border: Border {
                color: p.hairline,
                width: 1.0,
                radius: radius4(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn text_input_style(kind: AppThemeKind) -> impl Fn(&Theme, TextInputStatus) -> TextInputStyle {
    let p = palette(kind);
    move |_t, status| {
        let border_color = match status {
            TextInputStatus::Active => p.hairline,
            TextInputStatus::Hovered => p.secondary,
            TextInputStatus::Focused { .. } => p.text,
            TextInputStatus::Disabled => p.hairline,
        };
        let border_width = match status {
            TextInputStatus::Focused { .. } => 2.0,
            _ => 1.0,
        };
        TextInputStyle {
            background: Background::Color(p.panel),
            border: Border {
                color: border_color,
                width: border_width,
                radius: radius4(),
            },
            icon: p.secondary,
            placeholder: p.secondary,
            value: p.text,
            selection: p.vermilion,
        }
    }
}

#[allow(dead_code)]
pub fn container_root_style(kind: AppThemeKind) -> impl Fn(&Theme) -> ContainerStyle {
    let p = palette(kind);
    move |_t| ContainerStyle {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn rule_style(kind: AppThemeKind) -> impl Fn(&Theme) -> RuleStyle {
    let p = palette(kind);
    move |_t| RuleStyle {
        color: p.hairline,
        radius: 0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

pub fn scrollable_style(
    kind: AppThemeKind,
) -> impl Fn(&Theme, iced::widget::scrollable::Status) -> iced::widget::scrollable::Style {
    let p = palette(kind);
    move |_t, status| {
        let scroller_color = match status {
            iced::widget::scrollable::Status::Active { .. } => p.hairline,
            iced::widget::scrollable::Status::Hovered {
                is_horizontal_scrollbar_hovered,
                is_vertical_scrollbar_hovered,
                ..
            } => {
                if is_horizontal_scrollbar_hovered || is_vertical_scrollbar_hovered {
                    p.secondary
                } else {
                    p.hairline
                }
            }
            iced::widget::scrollable::Status::Dragged { .. } => p.text,
        };
        let rail = iced::widget::scrollable::Rail {
            background: Some(Background::Color(p.panel)),
            border: Border {
                color: p.hairline,
                width: 1.0,
                radius: radius4(),
            },
            scroller: iced::widget::scrollable::Scroller {
                background: Background::Color(scroller_color),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: radius4(),
                },
            },
        };
        iced::widget::scrollable::Style {
            container: iced::widget::container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                text_color: Some(p.text),
                border: Border::default(),
                shadow: Shadow::default(),
                snap: true,
            },
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: Some(Background::Color(p.panel)),
            auto_scroll: iced::widget::scrollable::AutoScroll {
                background: Background::Color(p.panel),
                border: Border {
                    color: p.hairline,
                    width: 1.0,
                    radius: radius4(),
                },
                shadow: Shadow::default(),
                icon: p.text,
            },
        }
    }
}

pub fn container_panel(kind: AppThemeKind) -> impl Fn(&Theme) -> ContainerStyle {
    let p = palette(kind);
    move |_t| ContainerStyle {
        background: Some(Background::Color(p.panel)),
        text_color: Some(p.text),
        border: Border {
            color: p.hairline,
            width: 1.0,
            radius: radius4(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn container_root(kind: AppThemeKind) -> impl Fn(&Theme) -> ContainerStyle {
    let p = palette(kind);
    move |_t| ContainerStyle {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn button_tab(
    kind: AppThemeKind,
    active: bool,
) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
    let p = palette(kind);
    move |_t, status| {
        let text_c = if active { p.text } else { p.secondary };
        let bg = match status {
            ButtonStatus::Hovered => Background::Color(p.panel),
            ButtonStatus::Pressed => Background::Color(p.hairline),
            _ => Background::Color(Color::TRANSPARENT),
        };
        ButtonStyle {
            background: Some(bg),
            text_color: match status {
                ButtonStatus::Hovered => p.text,
                _ => text_c,
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radius4(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn srgb_to_linear(c: f32) -> f64 {
        let c = c as f64;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    fn luminance(c: Color) -> f64 {
        0.2126 * srgb_to_linear(c.r) + 0.7152 * srgb_to_linear(c.g) + 0.0722 * srgb_to_linear(c.b)
    }

    fn contrast_ratio(a: Color, b: Color) -> f64 {
        let la = luminance(a);
        let lb = luminance(b);
        let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    fn assert_aa(name: &str, fg: Color, bg: Color, min: f64) {
        let ratio = contrast_ratio(fg, bg);
        assert!(ratio >= min, "{name} contrast {ratio:.2} < {min}");
    }

    #[test]
    fn dark_theme_contrast_from_palette() {
        let p = palette(AppThemeKind::Dark);
        assert_aa("dark: text on bg", p.text, p.bg, 4.5);
        assert_aa("dark: text on panel", p.text, p.panel, 4.5);
        assert_aa("dark: secondary on bg", p.secondary, p.bg, 4.5);
        assert_aa("dark: secondary on panel", p.secondary, p.panel, 4.5);
        assert_aa("dark: vermilion on bg", p.vermilion, p.bg, 3.0);
        assert_aa("dark: amber on bg", p.amber, p.bg, 3.0);
        assert_aa("dark: green on bg", p.green, p.bg, 3.0);
    }

    #[test]
    fn light_theme_contrast_from_palette() {
        let p = palette(AppThemeKind::Light);
        assert_aa("light: text on bg", p.text, p.bg, 4.5);
        assert_aa("light: text on panel", p.text, p.panel, 4.5);
        assert_aa("light: secondary on bg", p.secondary, p.bg, 4.5);
        assert_aa("light: secondary on panel", p.secondary, p.panel, 4.5);
        assert_aa("light: vermilion on bg", p.vermilion, p.bg, 3.0);
        assert_aa("light: amber on bg", p.amber, p.bg, 3.0);
        assert_aa("light: green on bg", p.green, p.bg, 3.0);
    }
}
