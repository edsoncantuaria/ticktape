use super::*;
use chrono::Datelike;
use iced::widget::column;

impl App {
    pub(super) fn view_week(&self) -> Element<'_, Message> {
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
