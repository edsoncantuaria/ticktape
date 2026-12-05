use super::*;
use iced::widget::column;

mod about;
mod import_export;
mod projects;
mod settings;
mod today;
mod week;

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
}
