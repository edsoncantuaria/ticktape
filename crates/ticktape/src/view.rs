use super::*;
use chrono::Datelike;
use iced::widget::column;

fn mono_input<'a>(placeholder: &str, value: &'a str) -> iced::widget::TextInput<'a, Message> {
    text_input(placeholder, value).font(FONT_MONO)
}

fn sans_input<'a>(placeholder: &str, value: &'a str) -> iced::widget::TextInput<'a, Message> {
    text_input(placeholder, value).font(FONT_SANS)
}

fn txt<'a>(s: impl iced::widget::text::IntoFragment<'a>) -> iced::widget::Text<'a> {
    text(s).font(FONT_SANS)
}

fn segmented_choice<'a, T, F>(
    kind: theme::AppThemeKind,
    options: Vec<(T, String)>,
    selected: &T,
    on_pick: F,
) -> iced::widget::Row<'a, Message>
where
    T: Clone + PartialEq + 'a,
    F: Fn(T) -> Message + 'a,
{
    let mut r = row![].spacing(4).align_y(Alignment::Center);
    for (value, label) in options {
        let is_active = &value == selected;
        let msg = on_pick(value);
        let btn = button(txt(label).font(FONT_MONO).size(11))
            .on_press(msg)
            .padding([4, 10])
            .style(theme::button_segmented(kind, is_active));
        r = r.push(btn);
    }
    r
}

fn parse_hex_color(s: &str) -> Option<iced::Color> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(iced::Color::from_rgb8(r, g, b))
}

impl App {
    pub(super) fn view(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let content = column![
            self.view_top(),
            self.view_idle_banner(),
            self.view_recovery_banner(),
            self.view_error(),
            self.view_main(),
            self.view_tabs(),
        ]
        .spacing(8)
        .padding(16)
        .width(Fill)
        .height(Fill);

        container(content)
            .width(Fill)
            .height(Fill)
            .style(theme::container_root(kind))
            .into()
    }

    fn view_top(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let clock = txt(format_hms(self.today_total_secs()))
            .size(56)
            .font(FONT_MONO);
        let running = self.open_entry();
        let (punch_label, punch_msg) = if running.is_some() {
            (self.tr(Key::Stop), Message::PunchStop)
        } else {
            (self.tr(Key::PunchIn), Message::PunchIn)
        };
        let punch = button(txt(punch_label).font(FONT_MONO).size(16))
            .on_press(punch_msg)
            .padding([12, 22])
            .style(theme::button_punch(kind));

        let project_selector = self.view_project_selector();
        let note = sans_input(self.tr(Key::TaskNote), &self.note_input)
            .on_input(Message::NoteInput)
            .padding(8)
            .style(theme::text_input_style(kind));

        let status = if let Some(open) = &running {
            let pname = self.project_name(open.project_id.0);
            let elapsed = format_hms(open.duration_secs(self.now));
            txt(format!("{}: {}  {}", self.tr(Key::Running), pname, elapsed))
                .font(FONT_MONO)
                .size(13)
        } else {
            txt(self.tr(Key::TodayTotal)).font(FONT_MONO).size(13)
        };

        column![
            clock,
            status,
            row![project_selector, Space::new().width(8), punch].align_y(Alignment::Center),
            note,
        ]
        .spacing(8)
        .into()
    }

    fn view_project_selector(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let mut col = row![].spacing(4).align_y(Alignment::Center);
        col = col.push(
            txt(format!("{}:", self.tr(Key::Project)))
                .font(FONT_MONO)
                .size(11),
        );
        let mut shown = 0;
        for p in self.projects.iter().filter(|p| !p.archived) {
            if shown >= 4 {
                break;
            }
            let is_sel = Some(p.id.0) == self.selected_project;
            let label = p.name.clone();
            let btn = button(txt(label).size(11).font(FONT_SANS))
                .on_press(Message::SelectProject(p.id.0))
                .padding([4, 10])
                .style(theme::button_segmented(kind, is_sel));
            col = col.push(btn);
            shown += 1;
        }
        if shown == 0 {
            col = col.push(txt(self.tr(Key::NoProjects)).font(FONT_SANS).size(12));
        }
        col.into()
    }
}

impl App {
    fn view_idle_banner(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        if let Some(idle_secs) = self.idle_notice {
            let msg = format!(
                "{} ({}).",
                self.tr(Key::IdleDetected),
                format_hms(idle_secs)
            );
            container(
                column![
                    txt(msg).font(FONT_SANS).size(14),
                    row![
                        button(txt(self.tr(Key::IdleDiscard)).size(12))
                            .on_press(Message::IdleDiscard)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        button(txt(self.tr(Key::IdleKeep)).size(12))
                            .on_press(Message::IdleDismissKeep)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        button(txt(self.tr(Key::IdleSplit)).size(12))
                            .on_press(Message::IdleSplit)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                    ]
                    .spacing(8)
                ]
                .spacing(8),
            )
            .padding(10)
            .width(Fill)
            .style(move |_t| iced::widget::container::Style {
                background: Some(iced::Background::Color(p.panel)),
                border: iced::Border {
                    color: p.amber,
                    width: 1.0,
                    radius: iced::border::Radius::from(4.0),
                },
                text_color: Some(p.text),
                ..Default::default()
            })
            .into()
        } else if self.idle_unavailable {
            container(txt(self.tr(Key::IdleUnavailable)).size(12))
                .padding(4)
                .into()
        } else {
            iced::widget::Space::new().height(0).into()
        }
    }

    fn view_recovery_banner(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        if let Some(open) = &self.recovery_open {
            let tz = self.tz();
            let start = open
                .start_utc
                .with_timezone(&tz)
                .format("%Y-%m-%d %H:%M:%S");
            container(
                column![
                    txt(format!("{} {}.", self.tr(Key::TimerWasOpen), start))
                        .font(FONT_SANS)
                        .size(14),
                    row![
                        button(txt(self.tr(Key::KeepRunning)).font(FONT_SANS).size(12))
                            .on_press(Message::RecoveryKeep)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        button(txt(self.tr(Key::StopNow)).font(FONT_SANS).size(12))
                            .on_press(Message::RecoveryStopNow)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        mono_input(self.tr(Key::StopAt), &self.recovery_stop_at)
                            .on_input(Message::RecoveryStopAt)
                            .padding(6)
                            .style(theme::text_input_style(kind))
                            .width(120),
                        button(txt(self.tr(Key::StopAt)).font(FONT_SANS).size(12))
                            .on_press(Message::RecoveryStopAtSubmit)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                ]
                .spacing(8),
            )
            .padding(10)
            .width(Fill)
            .style(move |_t| iced::widget::container::Style {
                background: Some(iced::Background::Color(p.panel)),
                border: iced::Border {
                    color: p.amber,
                    width: 1.0,
                    radius: iced::border::Radius::from(4.0),
                },
                text_color: Some(p.text),
                ..Default::default()
            })
            .into()
        } else {
            Space::new().height(0).into()
        }
    }

    fn view_error(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        let mut col = column![].spacing(4);
        if let Some(err) = &self.error {
            col = col.push(
                container(
                    row![
                        txt(err).size(13).color(p.amber),
                        button(txt("×").font(FONT_MONO).size(11))
                            .on_press(Message::ErrorDismiss)
                            .padding([4, 8])
                            .style(theme::button_secondary(kind))
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding(8)
                .style(move |_t| iced::widget::container::Style {
                    background: Some(iced::Background::Color(p.panel)),
                    border: iced::Border {
                        color: p.amber,
                        width: 1.0,
                        radius: iced::border::Radius::from(4.0),
                    },
                    text_color: Some(p.text),
                    ..Default::default()
                }),
            );
        }
        if let Some(confirm) = &self.confirm {
            let (confirm_label, is_danger) = match confirm.action {
                super::ConfirmAction::ArchiveProject(_) => (self.tr(Key::Archive), false),
                super::ConfirmAction::DeleteEntry(_) => (self.tr(Key::Delete), true),
            };
            let accept_btn = if is_danger {
                button(txt(confirm_label).font(FONT_SANS).size(12))
                    .on_press(Message::ConfirmAccept)
                    .padding([6, 12])
                    .style(theme::button_danger(kind))
            } else {
                button(txt(confirm_label).font(FONT_SANS).size(12))
                    .on_press(Message::ConfirmAccept)
                    .padding([6, 12])
                    .style(theme::button_primary(kind))
            };
            col = col.push(
                container(
                    column![
                        txt(&confirm.message).font(FONT_SANS).size(14),
                        row![
                            button(txt(self.tr(Key::Cancel)).font(FONT_SANS).size(12))
                                .on_press(Message::ConfirmCancel)
                                .padding([6, 12])
                                .style(theme::button_secondary(kind)),
                            accept_btn,
                        ]
                        .spacing(8)
                    ]
                    .spacing(8),
                )
                .padding(10)
                .width(Fill)
                .style(theme::container_panel(kind)),
            );
        }
        if !self.status.is_empty() {
            col = col.push(txt(&self.status).size(12).color(p.secondary));
        }
        col.into()
    }

    fn view_tabs(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        let tab = |label: &'static str, screen: Screen, app: &App| -> Element<'_, Message> {
            let is_active = app.screen == screen;
            let label_txt = label.to_uppercase();
            let color = if is_active { p.text } else { p.secondary };
            let txt_el = txt(label_txt).font(FONT_MONO).size(11).color(color);
            let underline_color = if is_active {
                p.text
            } else {
                iced::Color::TRANSPARENT
            };
            let underline = container(iced::widget::Space::new().width(Fill).height(2))
                .style(move |_t| iced::widget::container::Style {
                    background: Some(iced::Background::Color(underline_color)),
                    ..Default::default()
                })
                .width(Fill)
                .height(2);
            let content = column![txt_el, underline].spacing(4).width(Length::Shrink);
            button(content)
                .on_press(Message::Navigate(screen))
                .padding([6, 4])
                .style(theme::button_tab(kind, is_active))
                .into()
        };
        row![
            tab(self.tr(Key::Today), Screen::Today, self),
            tab(self.tr(Key::Week), Screen::Week, self),
            tab(self.tr(Key::Projects), Screen::Projects, self),
            tab(self.tr(Key::ImportExport), Screen::ImportExport, self),
            tab(self.tr(Key::Settings), Screen::Settings, self),
            tab(self.tr(Key::About), Screen::About, self),
        ]
        .spacing(8)
        .into()
    }
}

impl App {
    fn view_main(&self) -> Element<'_, Message> {
        let inner: Element<'_, Message> = match self.screen {
            Screen::Today => self.view_today(),
            Screen::Week => self.view_week(),
            Screen::Projects => self.view_projects(),
            Screen::ImportExport => self.view_import_export(),
            Screen::Settings => self.view_settings(),
            Screen::About => self.view_about(),
        };
        container(inner).width(Fill).height(Fill).into()
    }

    fn view_today(&self) -> Element<'_, Message> {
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

impl App {
    fn view_week(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        let tz = self.tz();
        let today = self.now.with_timezone(&tz).date_naive();
        let projects = &self.projects;
        let entries = &self.all_entries;
        let rep = match week_report(
            today,
            self.settings.week_start,
            tz,
            projects,
            entries,
            self.settings.rounding,
            self.now,
        ) {
            Ok(r) => r,
            Err(e) => return txt(format!("error: {e}")).into(),
        };

        let mut col = column![
            txt(i18n::format_week_range(
                self.lang,
                rep.week_start,
                rep.week_end
            ))
            .font(FONT_SANS)
            .size(16)
            .color(p.text),
            txt(format!(
                "{}: {}  ({} {})",
                self.tr(Key::Total),
                format_hms(rep.total_seconds),
                self.tr(Key::PreviousWeek),
                format_hms(rep.previous_total_seconds)
            ))
            .font(FONT_MONO)
            .size(12)
            .color(p.secondary),
        ]
        .spacing(6);

        col = col.push(
            txt(self.tr(Key::HoursByDay).to_uppercase())
                .font(FONT_MONO)
                .size(11)
                .color(p.secondary),
        );

        let max_day = rep.by_day.iter().map(|d| d.seconds).max().unwrap_or(0);
        let bar_max_w: f32 = 140.0;
        let bar_h: f32 = 10.0;
        for d in &rep.by_day {
            let is_today = d.date == today;
            let wd = i18n::weekday_short(self.lang, d.date.weekday());
            let dm = i18n::format_day_month(self.lang, d.date);
            let dur = format_hms(d.seconds);
            let label_color = if is_today { p.text } else { p.secondary };
            let dur_color = if is_today || d.seconds > 0 {
                p.text
            } else {
                p.secondary
            };
            let bar_w = if max_day > 0 && d.seconds > 0 {
                ((d.seconds as f32) / (max_day as f32) * bar_max_w).max(2.0)
            } else {
                0.0
            };
            let bar_color = if is_today { p.text } else { p.secondary };
            let mut bar_row = row![].spacing(0).align_y(Alignment::Center);
            if bar_w > 0.0 {
                bar_row = bar_row.push(
                    container(
                        Space::new()
                            .width(Length::Fixed(bar_w))
                            .height(Length::Fixed(bar_h)),
                    )
                    .style(move |_t| iced::widget::container::Style {
                        background: Some(iced::Background::Color(bar_color)),
                        border: iced::Border {
                            radius: iced::border::Radius::from(2.0),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                );
            }
            col = col.push(
                row![
                    txt(wd.to_uppercase())
                        .font(FONT_MONO)
                        .size(11)
                        .color(label_color)
                        .width(Length::Fixed(38.0)),
                    txt(dm)
                        .font(FONT_MONO)
                        .size(11)
                        .color(label_color)
                        .width(Length::Fixed(62.0)),
                    txt(dur)
                        .font(FONT_MONO)
                        .size(11)
                        .color(dur_color)
                        .width(Length::Fixed(72.0)),
                    container(bar_row)
                        .width(Length::Fixed(bar_max_w))
                        .height(Length::Fixed(bar_h)),
                ]
                .spacing(6)
                .align_y(Alignment::Center)
                .height(Length::Fixed(18.0)),
            );
        }

        col = col.push(rule::horizontal(1).style(theme::rule_style(kind)));
        col = col.push(
            txt(self.tr(Key::HoursByProject).to_uppercase())
                .font(FONT_MONO)
                .size(11)
                .color(p.secondary),
        );

        let max_proj = rep.by_project.iter().map(|x| x.seconds).max().unwrap_or(0);
        for pr in &rep.by_project {
            let tag_color = parse_hex_color(&pr.color_tag).unwrap_or(p.secondary);
            let bar_w = if max_proj > 0 && pr.seconds > 0 {
                ((pr.seconds as f32) / (max_proj as f32) * bar_max_w).max(2.0)
            } else {
                0.0
            };
            let mut bar_row = row![].spacing(0).align_y(Alignment::Center);
            if bar_w > 0.0 {
                bar_row = bar_row.push(
                    container(
                        Space::new()
                            .width(Length::Fixed(bar_w))
                            .height(Length::Fixed(bar_h)),
                    )
                    .style(move |_t| iced::widget::container::Style {
                        background: Some(iced::Background::Color(tag_color)),
                        border: iced::Border {
                            radius: iced::border::Radius::from(2.0),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                );
            }
            let value = pr
                .billable_cents
                .map(|c| i18n::format_cents(self.lang, c))
                .unwrap_or_default();
            col = col.push(
                row![
                    container(Space::new().width(8).height(8)).style(move |_t| {
                        iced::widget::container::Style {
                            background: Some(iced::Background::Color(tag_color)),
                            border: iced::Border {
                                radius: iced::border::Radius::from(4.0),
                                ..Default::default()
                            },
                            ..Default::default()
                        }
                    }),
                    txt(pr.project_name.clone())
                        .font(FONT_SANS)
                        .size(12)
                        .color(p.text)
                        .width(Length::Fixed(96.0)),
                    txt(format_hms(pr.seconds))
                        .font(FONT_MONO)
                        .size(11)
                        .color(p.text)
                        .width(Length::Fixed(64.0)),
                    txt(value)
                        .font(FONT_MONO)
                        .size(11)
                        .color(p.secondary)
                        .width(Length::Fixed(62.0)),
                    container(bar_row)
                        .width(Length::Fixed(bar_max_w))
                        .height(Length::Fixed(bar_h)),
                ]
                .spacing(6)
                .align_y(Alignment::Center)
                .height(Length::Fixed(20.0)),
            );
        }

        if rep.by_project.is_empty() {
            col = col.push(txt("-").font(FONT_MONO).size(12).color(p.secondary));
        }

        scrollable(col)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }
}

impl App {
    fn view_projects(&self) -> Element<'_, Message> {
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

    fn view_import_export(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let format_options = vec![
            ("csv".to_string(), "CSV".to_string()),
            ("json".to_string(), "JSON".to_string()),
            ("ics".to_string(), "ICS".to_string()),
            (
                "invoice-json".to_string(),
                self.tr(Key::InvoiceJson).to_string(),
            ),
        ];
        let format_row = segmented_choice(
            kind,
            format_options,
            &self.export_format,
            Message::ExportFormatPick,
        );
        let mut col = column![
            txt(self.tr(Key::ImportExport)).font(FONT_SANS).size(16),
            rule::horizontal(1).style(theme::rule_style(kind)),
            txt(self.tr(Key::Export)).font(FONT_SANS).size(14),
            column![
                txt(self.tr(Key::SourceFile).to_uppercase())
                    .font(FONT_MONO)
                    .size(10)
                    .color(theme::palette(kind).secondary),
                mono_input(self.tr(Key::SourceFile), &self.export_path)
                    .on_input(Message::ExportPath)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            ]
            .spacing(4),
            column![
                txt(self.tr(Key::Format).to_uppercase())
                    .font(FONT_MONO)
                    .size(10)
                    .color(theme::palette(kind).secondary),
                format_row,
            ]
            .spacing(4),
            row![
                txt(self.tr(Key::From).to_uppercase())
                    .font(FONT_MONO)
                    .size(10)
                    .color(theme::palette(kind).secondary)
                    .width(Length::Fixed(48.0)),
                mono_input(self.tr(Key::DatePlaceholder), &self.export_from)
                    .on_input(Message::ExportFrom)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                txt(self.tr(Key::To).to_uppercase())
                    .font(FONT_MONO)
                    .size(10)
                    .color(theme::palette(kind).secondary)
                    .width(Length::Fixed(48.0)),
                mono_input(self.tr(Key::DatePlaceholder), &self.export_to)
                    .on_input(Message::ExportTo)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            button(txt(self.tr(Key::Export)).font(FONT_SANS).size(12))
                .on_press(Message::ExportRun)
                .padding([6, 12])
                .style(theme::button_primary(kind)),
            rule::horizontal(1).style(theme::rule_style(kind)),
            txt(self.tr(Key::Import)).font(FONT_SANS).size(14),
            mono_input(self.tr(Key::ImportFilePlaceholder), &self.import_path)
                .on_input(Message::ImportPath)
                .padding(6)
                .style(theme::text_input_style(kind)),
            row![
                button(txt(self.tr(Key::Preview)).font(FONT_SANS).size(12))
                    .on_press(Message::ImportPreview)
                    .padding([6, 12])
                    .style(theme::button_secondary(kind)),
                button(txt(self.tr(Key::Apply)).font(FONT_SANS).size(12))
                    .on_press(Message::ImportApply)
                    .padding([6, 12])
                    .style(theme::button_primary(kind)),
            ]
            .spacing(8),
        ]
        .spacing(8);

        if let Some(p) = &self.import_preview {
            let source_name = match p.source {
                ticktape_core::imports::ImportSource::Toggl => "Toggl",
                ticktape_core::imports::ImportSource::Clockify => "Clockify",
            };
            col = col.push(
                txt(format!(
                    "{}: {}  {}: {}  {}: {}  {}: {}",
                    self.tr(Key::SourceLabel),
                    source_name,
                    self.tr(Key::CandidatesLabel),
                    p.candidates.len(),
                    self.tr(Key::Duplicates),
                    p.duplicate_count,
                    self.tr(Key::NewProjectsLabel),
                    p.new_projects.len()
                ))
                .font(FONT_MONO)
                .size(11),
            );
            for name in &p.new_projects {
                col = col.push(txt(format!("+ {}", name)).font(FONT_SANS).size(12));
            }
        }

        scrollable(col)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }

    fn view_settings(&self) -> Element<'_, Message> {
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

    fn view_about(&self) -> Element<'_, Message> {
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
