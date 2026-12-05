use super::*;
use iced::widget::column;

impl App {
    pub(super) fn view_about(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        let license_lines: &[&str] = &[
            "Ticktape: MIT License",
            "JetBrains Mono: SIL Open Font License 1.1",
            "Space Grotesk: SIL Open Font License 1.1",
            "Inter: SIL Open Font License 1.1",
        ];
        let mut content = column![
            txt(self.tr(Key::AppName)).font(FONT_SANS).size(24),
            txt(format!(
                "{}: {}",
                self.tr(Key::Version),
                env!("CARGO_PKG_VERSION")
            ))
            .font(FONT_MONO)
            .size(13),
            rule::horizontal(1).style(theme::rule_style(kind)),
            txt(self.tr(Key::LegalNotice)).font(FONT_SANS).size(16),
            txt(self.tr(Key::LegalText)).font(FONT_SANS).size(13),
            txt(self.tr(Key::LocalDataOnly)).font(FONT_SANS).size(13),
            rule::horizontal(1).style(theme::rule_style(kind)),
            txt(self.tr(Key::Licenses)).font(FONT_SANS).size(16),
        ]
        .spacing(8);
        for line in license_lines {
            content = content.push(txt(*line).font(FONT_SANS).size(12).color(p.secondary));
        }
        content = content.push(
            txt(self.tr(Key::LicenseThirdParty))
                .font(FONT_SANS)
                .size(12)
                .color(p.secondary),
        );
        content = content.push(rule::horizontal(1).style(theme::rule_style(kind)));
        content = content.push(
            txt(self.tr(Key::KeyboardHelp))
                .font(FONT_SANS)
                .size(12)
                .color(p.secondary),
        );
        scrollable(content)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }
}
