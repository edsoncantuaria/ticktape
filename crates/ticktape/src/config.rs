use iced::Font;

pub const FONT_MONO: Font = Font::with_name("JetBrains Mono");
pub const FONT_SANS: Font = Font::with_name("Space Grotesk");
pub const FONT_BODY: Font = Font::with_name("Inter");

pub const WINDOW_WIDTH: f32 = 460.0;
pub const WINDOW_HEIGHT: f32 = 720.0;
#[cfg(test)]
pub const WINDOW_MIN_WIDTH: f32 = 380.0;
#[cfg(test)]
pub const WINDOW_MIN_HEIGHT: f32 = 560.0;

pub fn embedded_fonts() -> Vec<std::borrow::Cow<'static, [u8]>> {
    vec![
        include_bytes!("../../../assets/fonts/Inter-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/Inter-Medium.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/JetBrainsMono-Bold.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/SpaceGrotesk-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../../assets/fonts/SpaceGrotesk-Bold.ttf")
            .as_slice()
            .into(),
    ]
}

#[cfg(test)]
pub fn iced_settings() -> iced_test::core::Settings {
    iced_test::core::Settings {
        fonts: embedded_fonts(),
        default_font: FONT_BODY,
        ..iced_test::core::Settings::default()
    }
}

#[cfg(test)]
pub fn window_size() -> iced_test::core::Size {
    iced_test::core::Size::new(WINDOW_WIDTH, WINDOW_HEIGHT)
}

#[cfg(test)]
pub fn min_window_size() -> iced_test::core::Size {
    iced_test::core::Size::new(WINDOW_MIN_WIDTH, WINDOW_MIN_HEIGHT)
}

#[cfg(test)]
pub fn test_simulator<'a, Message>(
    element: impl Into<iced::Element<'a, Message, iced::Theme, iced::Renderer>>,
) -> iced_test::Simulator<'a, Message, iced::Theme, iced::Renderer> {
    iced_test::Simulator::with_size(iced_settings(), window_size(), element)
}

#[cfg(test)]
pub fn test_simulator_min<'a, Message>(
    element: impl Into<iced::Element<'a, Message, iced::Theme, iced::Renderer>>,
) -> iced_test::Simulator<'a, Message, iced::Theme, iced::Renderer> {
    iced_test::Simulator::with_size(iced_settings(), min_window_size(), element)
}

#[cfg(test)]
mod tests {
    use super::embedded_fonts;

    /// A failed download once left HTML error pages in `assets/fonts`; fonts must be real TrueType data.
    #[test]
    fn embedded_fonts_are_truetype_files() {
        for (index, font) in embedded_fonts().iter().enumerate() {
            let magic = &font[..4];
            assert!(
                magic == [0, 1, 0, 0] || magic == b"true" || magic == b"OTTO",
                "embedded font #{index} is not a TrueType/OpenType file"
            );
        }
    }
}
