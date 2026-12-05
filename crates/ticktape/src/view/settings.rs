use super::*;
use iced::widget::column;

impl App {
    pub(super) fn view_settings(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        let section_title = |label: &'static str| {
            txt(label.to_uppercase())
                .font(FONT_MONO)
                .size(11)
                .color(p.secondary)
        };

        let lang_row = segmented_choice(
            kind,
            vec![
                ("en".to_string(), "EN".to_string()),
                ("pt-BR".to_string(), "PT-BR".to_string()),
                ("es".to_string(), "ES".to_string()),
            ],
            &self.settings.language,
            Message::SetLanguage,
        );

        let theme_row = segmented_choice(
            kind,
            vec![
                ("dark".to_string(), self.tr(Key::Dark).to_string()),
                ("light".to_string(), self.tr(Key::Light).to_string()),
            ],
            &self.settings.theme,
            Message::SetTheme,
        );

        let week_row = segmented_choice(
            kind,
            vec![
                ("sunday".to_string(), self.tr(Key::Sunday).to_string()),
                ("monday".to_string(), self.tr(Key::Monday).to_string()),
            ],
            &self.settings.week_start.as_str().to_string(),
            Message::SetWeekStart,
        );

        let rounding_minutes_row = segmented_choice(
            kind,
            vec![
                ("0".to_string(), "0".to_string()),
                ("1".to_string(), "1".to_string()),
                ("5".to_string(), "5".to_string()),
                ("6".to_string(), "6".to_string()),
                ("15".to_string(), "15".to_string()),
            ],
            &self.settings.rounding.minutes.to_string(),
            Message::SetRoundingMinutes,
        );

        let rounding_mode_row = segmented_choice(
            kind,
            vec![
                ("none".to_string(), self.tr(Key::RoundingNone).to_string()),
                ("up".to_string(), self.tr(Key::RoundingUp).to_string()),
                (
                    "nearest".to_string(),
                    self.tr(Key::RoundingNearest).to_string(),
                ),
            ],
            &self.settings.rounding.mode.as_str().to_string(),
            Message::SetRoundingMode,
        );

        let scale_row = segmented_choice(
            kind,
            vec![
                ("100".to_string(), "100%".to_string()),
                ("125".to_string(), "125%".to_string()),
                ("150".to_string(), "150%".to_string()),
            ],
            &self.settings.font_scale_percent.to_string(),
            Message::SetFontScale,
        );

        let git_path = self.settings.git_repo_path.as_deref().unwrap_or("");
        let content = column![
            txt(self.tr(Key::Settings)).font(FONT_SANS).size(16),
            rule::horizontal(1).style(theme::rule_style(kind)),
            section_title(self.tr(Key::Language)),
            lang_row,
            section_title(self.tr(Key::Theme)),
            theme_row,
            section_title(self.tr(Key::Timezone)),
            mono_input(self.tr(Key::TimezonePlaceholder), &self.settings.timezone)
                .on_input(Message::SetTimezone)
                .padding(6)
                .style(theme::text_input_style(kind)),
            section_title(self.tr(Key::WeekStartsOn)),
            week_row,
            section_title(self.tr(Key::IdleLimit)),
            row![
                mono_input("5", &self.idle_limit_text)
                    .on_input(Message::SetIdleLimit)
                    .padding(6)
                    .style(theme::text_input_style(kind))
                    .width(80),
                txt(self.tr(Key::Minutes))
                    .font(FONT_SANS)
                    .size(12)
                    .color(p.secondary),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            rule::horizontal(1).style(theme::rule_style(kind)),
            section_title(self.tr(Key::Rounding)),
            rounding_minutes_row,
            rounding_mode_row,
            section_title(self.tr(Key::FontScale)),
            scale_row,
            section_title(self.tr(Key::GitRepoPath)),
            mono_input(self.tr(Key::GitPathPlaceholder), git_path)
                .on_input(Message::SetGitPath)
                .padding(6)
                .style(theme::text_input_style(kind)),
            rule::horizontal(1).style(theme::rule_style(kind)),
            button(txt(self.tr(Key::Save)).font(FONT_SANS).size(12))
                .on_press(Message::SaveSettings)
                .padding([6, 12])
                .style(theme::button_primary(kind)),
        ]
        .spacing(10);

        scrollable(content)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }
}
