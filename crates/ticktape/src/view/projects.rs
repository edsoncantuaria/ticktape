use super::*;
use iced::widget::column;

impl App {
    pub(super) fn view_projects(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let pcol = theme::palette(kind);
        let mut col = column![
            row![
                txt(self.tr(Key::Projects).to_uppercase())
                    .font(FONT_MONO)
                    .size(12)
                    .color(pcol.secondary),
                Space::new().width(8),
                button(txt(self.tr(Key::NewProject)).size(12))
                    .on_press(Message::ProjectNew)
                    .padding([6, 10])
                    .style(theme::button_secondary(kind)),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        ]
        .spacing(8);

        for p in &self.projects {
            let name = if p.archived {
                format!("{} ({})", p.name, self.tr(Key::Archived))
            } else {
                p.name.clone()
            };
            let detail = format!(
                "{}  {}  {}",
                p.client.clone().unwrap_or_default(),
                p.hourly_rate_cents
                    .map(|c| i18n::format_cents(self.lang, c))
                    .unwrap_or_default(),
                p.color_tag
            );
            col = col.push(
                row![
                    column![txt(name).font(FONT_SANS).size(14), txt(detail).size(11)].width(Fill),
                    button(
                        txt(self.tr(Key::Edit).to_uppercase())
                            .font(FONT_MONO)
                            .size(10)
                    )
                    .on_press(Message::ProjectEdit(p.id.0))
                    .padding([4, 8])
                    .style(theme::button_secondary(kind)),
                    button(
                        txt(if p.archived {
                            self.tr(Key::Unarchive).to_uppercase()
                        } else {
                            self.tr(Key::Archive).to_uppercase()
                        })
                        .font(FONT_MONO)
                        .size(10)
                    )
                    .on_press(Message::ProjectArchiveToggle(p.id.0))
                    .padding([4, 8])
                    .style(theme::button_secondary(kind)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
            col = col.push(rule::horizontal(1).style(theme::rule_style(kind)));
        }

        if let Some(edit) = &self.project_edit {
            col = col.push(rule::horizontal(1).style(theme::rule_style(kind)));
            col = col.push(
                txt(if edit.id.is_some() {
                    self.tr(Key::EditProject)
                } else {
                    self.tr(Key::NewProject)
                })
                .font(FONT_SANS)
                .size(15),
            );
            let name_label = self.tr(Key::ProjectName);
            col = col.push(
                column![
                    txt(name_label.to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(pcol.secondary),
                    sans_input(name_label, &edit.name)
                        .on_input(Message::ProjectName)
                        .padding(6)
                        .style(theme::text_input_style(kind)),
                ]
                .spacing(4),
            );
            let client_label = self.tr(Key::Client);
            col = col.push(
                column![
                    txt(client_label.to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(pcol.secondary),
                    sans_input(client_label, &edit.client)
                        .on_input(Message::ProjectClient)
                        .padding(6)
                        .style(theme::text_input_style(kind)),
                ]
                .spacing(4),
            );
            let rate_label = self.tr(Key::HourlyRate);
            col = col.push(
                column![
                    txt(rate_label.to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(pcol.secondary),
                    mono_input(rate_label, &edit.rate)
                        .on_input(Message::ProjectRate)
                        .padding(6)
                        .style(theme::text_input_style(kind)),
                ]
                .spacing(4),
            );
            let color_label = self.tr(Key::ColorTag);
            col = col.push(
                column![
                    txt(color_label.to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(pcol.secondary),
                    mono_input(color_label, &edit.color)
                        .on_input(Message::ProjectColor)
                        .padding(6)
                        .style(theme::text_input_style(kind)),
                ]
                .spacing(4),
            );
            col = col.push(
                row![
                    button(txt(self.tr(Key::Save)).font(FONT_SANS).size(12))
                        .on_press(Message::ProjectSave)
                        .padding([6, 12])
                        .style(theme::button_primary(kind)),
                    button(txt(self.tr(Key::Cancel)).font(FONT_SANS).size(12))
                        .on_press(Message::ProjectCancel)
                        .padding([6, 12])
                        .style(theme::button_secondary(kind)),
                ]
                .spacing(8),
            );
        }

        scrollable(col)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }
}
