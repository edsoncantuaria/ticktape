use super::*;
use iced::widget::column;

impl App {
    pub(super) fn view_import_export(&self) -> Element<'_, Message> {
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
}
