use super::*;
use iced::widget::column;

impl App {
    pub(super) fn view_today(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        let mut col = column![
            txt(self.tr(Key::Entries).to_uppercase())
                .font(FONT_MONO)
                .size(12)
                .color(p.secondary)
        ]
        .spacing(6);

        if self.entries_today.is_empty() {
            col = col.push(
                container(
                    column![
                        txt("— — —").font(FONT_MONO).size(20).color(p.secondary),
                        txt(self.tr(Key::NoEntriesToday))
                            .font(FONT_SANS)
                            .size(14)
                            .color(p.secondary),
                    ]
                    .spacing(6)
                    .align_x(Alignment::Center),
                )
                .width(Fill)
                .padding([24, 12])
                .style(move |_t| iced::widget::container::Style {
                    background: Some(iced::Background::Color(p.panel)),
                    border: iced::Border {
                        color: p.hairline,
                        width: 1.0,
                        radius: iced::border::Radius::from(4.0),
                    },
                    text_color: Some(p.secondary),
                    ..Default::default()
                }),
            );
        } else {
            let tz = self.tz();
            // header row
            col = col.push(
                row![
                    Space::new().width(14),
                    txt(self.tr(Key::Start).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(76),
                    txt(self.tr(Key::End).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(76),
                    txt(self.tr(Key::Duration).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(72),
                    txt(self.tr(Key::Project).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(Length::FillPortion(2)),
                    txt(self.tr(Key::TaskNote).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(Length::FillPortion(3)),
                    Space::new().width(56),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            );
            col = col.push(rule::horizontal(1).style(theme::rule_style(kind)));

            for e in &self.entries_today {
                let start = e
                    .start_utc
                    .with_timezone(&tz)
                    .format("%H:%M:%S")
                    .to_string();
                let (end, is_running) = match e.end_utc {
                    Some(d) => (d.with_timezone(&tz).format("%H:%M:%S").to_string(), false),
                    None => ("--:--:--".into(), true),
                };
                let dur = format_hms(e.effective_secs(self.now));
                let proj = self.project_name(e.project_id.0).to_uppercase();
                let note = e.note.trim().to_string();
                let dot_color = if is_running {
                    p.vermilion
                } else if e.idle_marked {
                    p.amber
                } else {
                    p.secondary
                };
                let dot = container(Space::new().width(8).height(8)).style(move |_t| {
                    iced::widget::container::Style {
                        background: Some(iced::Background::Color(dot_color)),
                        border: iced::Border {
                            radius: iced::border::Radius::from(4.0),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                });

                let end_color = if is_running { p.vermilion } else { p.text };
                col = col.push(
                    row![
                        container(dot).width(14).center_y(Length::Shrink),
                        txt(start).font(FONT_MONO).size(12).color(p.text).width(76),
                        txt(end).font(FONT_MONO).size(12).color(end_color).width(76),
                        txt(dur).font(FONT_MONO).size(12).color(p.text).width(72),
                        txt(proj)
                            .font(FONT_MONO)
                            .size(11)
                            .color(p.secondary)
                            .width(Length::FillPortion(2)),
                        txt(note)
                            .font(FONT_SANS)
                            .size(12)
                            .color(p.text)
                            .width(Length::FillPortion(3)),
                        button(
                            txt(self.tr(Key::Edit).to_uppercase())
                                .font(FONT_MONO)
                                .size(10)
                        )
                        .on_press(Message::EntryEdit(e.id.0))
                        .padding([4, 8])
                        .style(theme::button_secondary(kind)),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                );
                col = col.push(rule::horizontal(1).style(theme::rule_style(kind)));
            }
        }

        if let Some(edit) = &self.entry_edit {
            col = col.push(Space::new().height(8));
            col = col.push(
                txt(self.tr(Key::Edit).to_uppercase())
                    .font(FONT_MONO)
                    .size(12)
                    .color(p.secondary),
            );

            let mut proj_opts: Vec<(i64, String)> = Vec::new();
            for pr in self
                .projects
                .iter()
                .filter(|pr| !pr.archived || pr.id.0 == edit.project_id)
            {
                proj_opts.push((pr.id.0, pr.name.clone()));
            }
            let proj_row =
                segmented_choice(kind, proj_opts, &edit.project_id, Message::EntryProject);
            col = col.push(
                column![
                    txt(self.tr(Key::Project).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary),
                    proj_row,
                ]
                .spacing(4),
            );

            col = col.push(
                column![
                    txt(self.tr(Key::TaskNote).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary),
                    sans_input(self.tr(Key::TaskNote), &edit.note)
                        .on_input(Message::EntryNote)
                        .padding(6)
                        .style(theme::text_input_style(kind)),
                ]
                .spacing(4),
            );
            col = col.push(
                column![
                    txt(self.tr(Key::Start).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary),
                    mono_input(self.tr(Key::DateTimePlaceholder), &edit.start)
                        .on_input(Message::EntryStart)
                        .padding(6)
                        .style(theme::text_input_style(kind)),
                ]
                .spacing(4),
            );
            col = col.push(
                column![
                    txt(self.tr(Key::End).to_uppercase())
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary),
                    mono_input(self.tr(Key::DateTimePlaceholder), &edit.end)
                        .on_input(Message::EntryEnd)
                        .padding(6)
                        .style(theme::text_input_style(kind)),
                ]
                .spacing(4),
            );
            if let Some(err) = &edit.error {
                col = col.push(txt(err.as_str()).font(FONT_SANS).size(12).color(p.amber));
            }
            col = col.push(
                row![
                    button(txt(self.tr(Key::Save)).font(FONT_SANS).size(12))
                        .on_press(Message::EntrySave)
                        .padding([6, 12])
                        .style(theme::button_primary(kind)),
                    button(txt(self.tr(Key::Cancel)).font(FONT_SANS).size(12))
                        .on_press(Message::EntryCancel)
                        .padding([6, 12])
                        .style(theme::button_secondary(kind)),
                    button(txt(self.tr(Key::Delete)).font(FONT_SANS).size(12))
                        .on_press(Message::EntryDeleteConfirm(edit.id))
                        .padding([6, 12])
                        .style(theme::button_danger(kind)),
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
