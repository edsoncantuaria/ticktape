use super::*;
use iced::widget::column;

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
        let clock = text(format_hms(self.today_total_secs()))
            .size(56)
            .font(FONT_MONO);
        let running = self.open_entry();
        let (punch_label, punch_msg) = if running.is_some() {
            (self.tr(Key::Stop), Message::PunchStop)
        } else {
            (self.tr(Key::PunchIn), Message::PunchIn)
        };
        let punch = button(text(punch_label).font(FONT_MONO).size(16))
            .on_press(punch_msg)
            .padding([12, 22])
            .style(theme::button_primary(kind));

        let project_selector = self.view_project_selector();
        let note = text_input(self.tr(Key::TaskNote), &self.note_input)
            .on_input(Message::NoteInput)
            .padding(8)
            .style(theme::text_input_style(kind));

        let status = if let Some(open) = &running {
            let pname = self.project_name(open.project_id.0);
            let elapsed = format_hms(open.duration_secs(self.now));
            text(format!("{}: {}  {}", self.tr(Key::Running), pname, elapsed))
                .font(FONT_MONO)
                .size(13)
        } else {
            text(self.tr(Key::TodayTotal)).font(FONT_MONO).size(13)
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
            text(format!("{}:", self.tr(Key::Project)))
                .font(FONT_SANS)
                .size(13),
        );
        let mut shown = 0;
        for p in self.projects.iter().filter(|p| !p.archived) {
            if shown >= 4 {
                break;
            }
            let _is_sel = Some(p.id.0) == self.selected_project;
            let label = p.name.clone();
            let btn = button(text(label).size(12).font(FONT_SANS))
                .on_press(Message::SelectProject(p.id.0))
                .padding([4, 8])
                .style(theme::button_secondary(kind));
            col = col.push(btn);
            shown += 1;
        }
        if shown == 0 {
            col = col.push(text(self.tr(Key::NoProjects)).size(12));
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
                    text(msg).font(FONT_SANS).size(14),
                    row![
                        button(text(self.tr(Key::IdleDiscard)).size(12))
                            .on_press(Message::IdleDiscard)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        button(text(self.tr(Key::IdleKeep)).size(12))
                            .on_press(Message::IdleDismissKeep)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        button(text(self.tr(Key::IdleSplit)).size(12))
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
            container(text(self.tr(Key::IdleUnavailable)).size(12))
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
                    text(format!("{} {}.", self.tr(Key::TimerWasOpen), start))
                        .font(FONT_SANS)
                        .size(14),
                    row![
                        button(text(self.tr(Key::KeepRunning)).size(12))
                            .on_press(Message::RecoveryKeep)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        button(text(self.tr(Key::StopNow)).size(12))
                            .on_press(Message::RecoveryStopNow)
                            .padding([6, 10])
                            .style(theme::button_secondary(kind)),
                        text_input(self.tr(Key::StopAt), &self.recovery_stop_at)
                            .on_input(Message::RecoveryStopAt)
                            .padding(6)
                            .style(theme::text_input_style(kind))
                            .width(120),
                        button(text(self.tr(Key::StopAt)).size(12))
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
                        text(err).size(13).color(p.amber),
                        button(text("X").font(FONT_MONO).size(11))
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
            col = col.push(
                container(
                    column![
                        text(&confirm.message).size(14),
                        row![
                            button(text(self.tr(Key::Cancel)).size(12))
                                .on_press(Message::ConfirmCancel)
                                .padding([6, 10])
                                .style(theme::button_secondary(kind)),
                            button(text(self.tr(Key::Delete)).size(12))
                                .on_press(Message::ConfirmAccept)
                                .padding([6, 10])
                                .style(theme::button_secondary(kind)),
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
            col = col.push(text(&self.status).size(12).color(p.secondary));
        }
        col.into()
    }

    fn view_tabs(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let p = theme::palette(kind);
        let tab = |label: &'static str, screen: Screen, app: &App| -> Element<'_, Message> {
            let is_active = app.screen == screen;
            let txt = label.to_uppercase();
            let color = if is_active { p.text } else { p.secondary };
            let txt_el = text(txt).font(FONT_MONO).size(11).color(color);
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
            text(self.tr(Key::Entries).to_uppercase())
                .font(FONT_MONO)
                .size(12)
                .color(p.secondary)
        ]
        .spacing(6);

        if self.entries_today.is_empty() {
            col = col.push(
                container(
                    column![
                        text("— — —").font(FONT_MONO).size(20).color(p.secondary),
                        text(self.tr(Key::NoEntriesToday))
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
                    text("START")
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(76),
                    text("END")
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(76),
                    text("DUR")
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(72),
                    text("PROJECT")
                        .font(FONT_MONO)
                        .size(10)
                        .color(p.secondary)
                        .width(Length::FillPortion(2)),
                    text("NOTE")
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
                        text(start).font(FONT_MONO).size(12).color(p.text).width(76),
                        text(end)
                            .font(FONT_MONO)
                            .size(12)
                            .color(end_color)
                            .width(76),
                        text(dur).font(FONT_MONO).size(12).color(p.text).width(72),
                        text(proj)
                            .font(FONT_MONO)
                            .size(11)
                            .color(p.secondary)
                            .width(Length::FillPortion(2)),
                        text(note)
                            .font(FONT_SANS)
                            .size(12)
                            .color(p.text)
                            .width(Length::FillPortion(3)),
                        button(
                            text(self.tr(Key::Edit).to_uppercase())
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
                text(self.tr(Key::Edit).to_uppercase())
                    .font(FONT_MONO)
                    .size(12)
                    .color(p.secondary),
            );
            let mut prow = row![
                text(format!("{}:", self.tr(Key::Project)))
                    .size(12)
                    .color(p.secondary)
            ]
            .spacing(4);
            for pr in self
                .projects
                .iter()
                .filter(|pr| !pr.archived || pr.id.0 == edit.project_id)
            {
                let label = if pr.id.0 == edit.project_id {
                    format!("[{}]", pr.name)
                } else {
                    pr.name.clone()
                };
                prow = prow.push(
                    button(text(label).size(11))
                        .on_press(Message::EntryProject(pr.id.0))
                        .padding([3, 6])
                        .style(theme::button_secondary(kind)),
                );
            }
            col = col.push(prow);
            col = col.push(
                text_input(self.tr(Key::TaskNote), &edit.note)
                    .on_input(Message::EntryNote)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            );
            col = col.push(
                text_input("YYYY-MM-DD HH:MM:SS start", &edit.start)
                    .on_input(Message::EntryStart)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            );
            col = col.push(
                text_input("YYYY-MM-DD HH:MM:SS end (empty=open)", &edit.end)
                    .on_input(Message::EntryEnd)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            );
            col = col.push(
                row![
                    button(text(self.tr(Key::Save)).size(12))
                        .on_press(Message::EntrySave)
                        .padding([6, 10])
                        .style(theme::button_primary(kind)),
                    button(text(self.tr(Key::Cancel)).size(12))
                        .on_press(Message::EntryCancel)
                        .padding([6, 10])
                        .style(theme::button_secondary(kind)),
                    button(text(self.tr(Key::Delete)).size(12))
                        .on_press(Message::EntryDeleteConfirm(edit.id))
                        .padding([6, 10])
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

impl App {
    fn view_week(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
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
            Err(e) => return text(format!("error: {e}")).into(),
        };

        let mut col = column![
            text(format!(
                "{}: {} .. {}",
                self.tr(Key::Week),
                rep.week_start,
                rep.week_end
            ))
            .font(FONT_SANS)
            .size(16),
            text(format!(
                "{}: {}  ({} {})",
                self.tr(Key::Total),
                format_hms(rep.total_seconds),
                self.tr(Key::PreviousWeek),
                format_hms(rep.previous_total_seconds)
            ))
            .font(FONT_MONO)
            .size(13),
        ]
        .spacing(8);

        col = col.push(text(self.tr(Key::HoursByDay)).font(FONT_SANS).size(14));
        // canvas chart
        let chart = WeekChart {
            days: rep
                .by_day
                .iter()
                .map(|d| (d.date.format("%a %d").to_string(), d.seconds))
                .collect(),
        };
        col = col.push(
            iced::widget::canvas(chart)
                .width(Fill)
                .height(Length::Fixed(140.0)),
        );

        // table equivalent
        for d in &rep.by_day {
            let label = format!(
                "{}  {}  {}",
                d.date.format("%Y-%m-%d"),
                d.date.format("%a"),
                format_hms(d.seconds)
            );
            let bar_width = ((d.seconds as f32 / 8.0 / 3600.0) * 200.0).clamp(2.0, 300.0);
            let bar_color = theme::palette(theme::kind_from_str(&self.settings.theme)).vermilion;
            col = col.push(
                row![
                    text(label)
                        .font(FONT_MONO)
                        .size(12)
                        .width(Length::Fixed(260.0)),
                    container(
                        Space::new()
                            .width(Length::Fixed(bar_width))
                            .height(Length::Fixed(10.0))
                    )
                    .style(move |_t| iced::widget::container::Style {
                        background: Some(iced::Background::Color(bar_color)),
                        border: iced::Border {
                            radius: iced::border::Radius::from(2.0),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
        }

        col = col.push(rule::horizontal(1).style(theme::rule_style(kind)));
        col = col.push(text(self.tr(Key::HoursByProject)).font(FONT_SANS).size(14));
        for p in &rep.by_project {
            let line = format!(
                "{}  {}  {}",
                p.project_name,
                format_hms(p.seconds),
                p.billable_cents
                    .map(|c| i18n::format_cents(self.lang, c))
                    .unwrap_or_else(|| "-".into())
            );
            col = col.push(text(line).font(FONT_MONO).size(12));
        }

        scrollable(col)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }
}

#[derive(Debug)]
struct WeekChart {
    days: Vec<(String, i64)>,
}

impl<Message> iced::widget::canvas::Program<Message> for WeekChart {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        let mut frame = iced::widget::canvas::Frame::new(renderer, bounds.size());
        let max = self.days.iter().map(|d| d.1).max().unwrap_or(1).max(1) as f32;
        let n = self.days.len().max(1) as f32;
        let row_h = (bounds.height / n).min(22.0);
        for (i, (_label, secs)) in self.days.iter().enumerate() {
            let y = i as f32 * row_h;
            let w = ((*secs as f32) / max) * (bounds.width - 10.0);
            let bar = iced::widget::canvas::Path::rectangle(
                iced::Point::new(0.0, y + 2.0),
                iced::Size::new(w.max(1.0), (row_h - 4.0).max(2.0)),
            );
            frame.fill(&bar, iced::Color::from_rgb8(0xE8, 0x45, 0x2A));
        }
        vec![frame.into_geometry()]
    }
}

impl App {
    fn view_projects(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let pcol = theme::palette(kind);
        let mut col = column![
            row![
                text(self.tr(Key::Projects).to_uppercase())
                    .font(FONT_MONO)
                    .size(12)
                    .color(pcol.secondary),
                Space::new().width(8),
                button(text(self.tr(Key::NewProject)).size(12))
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
                    column![text(name).font(FONT_SANS).size(14), text(detail).size(11)].width(Fill),
                    button(
                        text(self.tr(Key::Edit).to_uppercase())
                            .font(FONT_MONO)
                            .size(10)
                    )
                    .on_press(Message::ProjectEdit(p.id.0))
                    .padding([4, 8])
                    .style(theme::button_secondary(kind)),
                    button(
                        text(if p.archived {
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
                text(if edit.id.is_some() {
                    self.tr(Key::EditProject)
                } else {
                    self.tr(Key::NewProject)
                })
                .font(FONT_SANS)
                .size(15),
            );
            col = col.push(
                text_input(self.tr(Key::ProjectName), &edit.name)
                    .on_input(Message::ProjectName)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            );
            col = col.push(
                text_input(self.tr(Key::Client), &edit.client)
                    .on_input(Message::ProjectClient)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            );
            col = col.push(
                text_input(self.tr(Key::HourlyRate), &edit.rate)
                    .on_input(Message::ProjectRate)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            );
            col = col.push(
                text_input(self.tr(Key::ColorTag), &edit.color)
                    .on_input(Message::ProjectColor)
                    .padding(6)
                    .style(theme::text_input_style(kind)),
            );
            col = col.push(
                row![
                    button(text(self.tr(Key::Save)).size(12))
                        .on_press(Message::ProjectSave)
                        .padding([6, 10])
                        .style(theme::button_secondary(kind)),
                    button(text(self.tr(Key::Cancel)).size(12))
                        .on_press(Message::ProjectCancel)
                        .padding([6, 10])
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
        let mut col = column![
            text(self.tr(Key::ImportExport)).font(FONT_SANS).size(16),
            rule::horizontal(1).style(theme::rule_style(kind)),
            text(self.tr(Key::Export)).font(FONT_SANS).size(14),
            text_input("Export path", &self.export_path)
                .on_input(Message::ExportPath)
                .padding(6)
                .style(theme::text_input_style(kind)),
            row![
                text(format!("{}:", self.tr(Key::Format))).size(12),
                button(text("CSV").size(11))
                    .on_press(Message::ExportFormatPick("csv".into()))
                    .padding([4, 8])
                    .style(theme::button_secondary(kind)),
                button(text("JSON").size(11))
                    .on_press(Message::ExportFormatPick("json".into()))
                    .padding([4, 8])
                    .style(theme::button_secondary(kind)),
                button(text("ICS").size(11))
                    .on_press(Message::ExportFormatPick("ics".into()))
                    .padding([4, 8])
                    .style(theme::button_secondary(kind)),
                button(text(self.tr(Key::InvoiceJson)).size(11))
                    .on_press(Message::ExportFormatPick("invoice-json".into()))
                    .padding([4, 8])
                    .style(theme::button_secondary(kind)),
                text(format!("[{}]", self.export_format)).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            text_input("From YYYY-MM-DD (optional)", &self.export_from)
                .on_input(Message::ExportFrom)
                .padding(6)
                .style(theme::text_input_style(kind)),
            text_input("To YYYY-MM-DD (optional)", &self.export_to)
                .on_input(Message::ExportTo)
                .padding(6)
                .style(theme::text_input_style(kind)),
            button(text(self.tr(Key::Export)).size(12))
                .on_press(Message::ExportRun)
                .padding([6, 10])
                .style(theme::button_secondary(kind)),
            rule::horizontal(1).style(theme::rule_style(kind)),
            text(self.tr(Key::Import)).font(FONT_SANS).size(14),
            text_input("Toggl/Clockify CSV path", &self.import_path)
                .on_input(Message::ImportPath)
                .padding(6)
                .style(theme::text_input_style(kind)),
            row![
                button(text(self.tr(Key::Preview)).size(12))
                    .on_press(Message::ImportPreview)
                    .padding([6, 10])
                    .style(theme::button_secondary(kind)),
                button(text(self.tr(Key::Apply)).size(12))
                    .on_press(Message::ImportApply)
                    .padding([6, 10])
                    .style(theme::button_secondary(kind)),
            ]
            .spacing(8),
        ]
        .spacing(8);

        if let Some(p) = &self.import_preview {
            col = col.push(
                text(format!(
                    "source: {:?}  candidates: {}  duplicates: {}  new projects: {}",
                    p.source,
                    p.candidates.len(),
                    p.duplicate_count,
                    p.new_projects.len()
                ))
                .size(12),
            );
            for name in &p.new_projects {
                col = col.push(text(format!("+ {}", name)).size(12));
            }
        }

        scrollable(col)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }

    fn view_settings(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let lang_row = row![
            text(format!("{}:", self.tr(Key::Language))).size(12),
            button(text("EN").size(11))
                .on_press(Message::SetLanguage("en".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text("PT-BR").size(11))
                .on_press(Message::SetLanguage("pt-BR".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text("ES").size(11))
                .on_press(Message::SetLanguage("es".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            text(format!("[{}]", self.settings.language)).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let theme_row = row![
            text(format!("{}:", self.tr(Key::Theme))).size(12),
            button(text(self.tr(Key::Dark)).size(11))
                .on_press(Message::SetTheme("dark".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text(self.tr(Key::Light)).size(11))
                .on_press(Message::SetTheme("light".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            text(format!("[{}]", self.settings.theme)).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let week_row = row![
            text(format!("{}:", self.tr(Key::WeekStartsOn))).size(12),
            button(text(self.tr(Key::Sunday)).size(11))
                .on_press(Message::SetWeekStart("sunday".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text(self.tr(Key::Monday)).size(11))
                .on_press(Message::SetWeekStart("monday".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            text(format!("[{}]", self.settings.week_start.as_str())).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let rounding_row = row![
            text(format!("{}:", self.tr(Key::Rounding))).size(12),
            button(text("0").size(11))
                .on_press(Message::SetRoundingMinutes("0".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text("1").size(11))
                .on_press(Message::SetRoundingMinutes("1".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text("5").size(11))
                .on_press(Message::SetRoundingMinutes("5".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text("6").size(11))
                .on_press(Message::SetRoundingMinutes("6".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text("15").size(11))
                .on_press(Message::SetRoundingMinutes("15".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text(self.tr(Key::RoundingNone)).size(11))
                .on_press(Message::SetRoundingMode("none".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text(self.tr(Key::RoundingUp)).size(11))
                .on_press(Message::SetRoundingMode("up".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text(self.tr(Key::RoundingNearest)).size(11))
                .on_press(Message::SetRoundingMode("nearest".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            text(format!(
                "[{}m {}]",
                self.settings.rounding.minutes,
                self.settings.rounding.mode.as_str()
            ))
            .size(12),
        ]
        .spacing(4)
        .align_y(Alignment::Center);

        let scale_row = row![
            text(format!("{}:", self.tr(Key::FontScale))).size(12),
            button(text("100%").size(11))
                .on_press(Message::SetFontScale("100".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text("125%").size(11))
                .on_press(Message::SetFontScale("125".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            button(text("150%").size(11))
                .on_press(Message::SetFontScale("150".into()))
                .padding([4, 8])
                .style(theme::button_secondary(kind)),
            text(format!("[{}%]", self.settings.font_scale_percent)).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let content = column![
            text(self.tr(Key::Settings)).font(FONT_SANS).size(16),
            lang_row,
            theme_row,
            row![
                text(format!("{}:", self.tr(Key::Timezone))).size(12),
                text_input(
                    "IANA timezone (e.g. America/Sao_Paulo)",
                    &self.settings.timezone
                )
                .on_input(Message::SetTimezone)
                .padding(6)
                .style(theme::text_input_style(kind))
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            week_row,
            row![
                text(format!(
                    "{} ({}):",
                    self.tr(Key::IdleLimit),
                    self.tr(Key::Minutes)
                ))
                .size(12),
                text_input("5", &self.settings.idle_limit_minutes.to_string())
                    .on_input(Message::SetIdleLimit)
                    .padding(6)
                    .style(theme::text_input_style(kind))
                    .width(80)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            rounding_row,
            scale_row,
            row![
                text(format!("{}:", self.tr(Key::GitRepoPath))).size(12),
                text_input(
                    "/path/to/repo (optional)",
                    &self.settings.git_repo_path.clone().unwrap_or_default()
                )
                .on_input(Message::SetGitPath)
                .padding(6)
                .style(theme::text_input_style(kind))
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            button(text(self.tr(Key::Save)).size(12))
                .on_press(Message::SaveSettings)
                .padding([6, 10])
                .style(theme::button_secondary(kind)),
        ]
        .spacing(10);

        scrollable(content)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }

    fn view_about(&self) -> Element<'_, Message> {
        let kind = theme::kind_from_str(&self.settings.theme);
        let content = column![
            text("Ticktape").font(FONT_SANS).size(24),
            text(format!(
                "{}: {}",
                self.tr(Key::Version),
                env!("CARGO_PKG_VERSION")
            ))
            .font(FONT_MONO)
            .size(13),
            rule::horizontal(1).style(theme::rule_style(kind)),
            text(self.tr(Key::LegalNotice)).font(FONT_SANS).size(16),
            text(self.tr(Key::LegalText)).size(13),
            text(self.tr(Key::LocalDataOnly)).size(13),
            rule::horizontal(1).style(theme::rule_style(kind)),
            text(self.tr(Key::Licenses)).font(FONT_SANS).size(16),
            text("Ticktape: MIT License").size(12),
            text("JetBrains Mono: SIL Open Font License 1.1").size(12),
            text("Space Grotesk: SIL Open Font License 1.1").size(12),
            text("Inter: SIL Open Font License 1.1").size(12),
            text("See THIRD_PARTY.md for full dependency licenses.").size(12),
            rule::horizontal(1).style(theme::rule_style(kind)),
            text("Keyboard: Tab/Shift+Tab to move focus, Enter/Space to activate buttons.")
                .size(12),
        ]
        .spacing(8);
        scrollable(content)
            .height(Fill)
            .style(theme::scrollable_style(kind))
            .into()
    }
}
