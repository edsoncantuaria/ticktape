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

pub fn button_primary(kind: AppThemeKind) -> impl Fn(&Theme, ButtonStatus) -> ButtonStyle {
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

#[allow(dead_code)]
pub fn rule_style(kind: AppThemeKind) -> impl Fn(&Theme) -> RuleStyle {
    let p = palette(kind);
    move |_t| RuleStyle {
        color: p.hairline,
        radius: 0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}
