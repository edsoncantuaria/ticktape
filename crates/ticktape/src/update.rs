use super::*;

impl App {
    pub(super) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                self.now = Utc::now();
                self.refresh();
                self.check_idle();
            }
            Message::Navigate(screen) => {
                self.screen = screen;
                self.error = None;
                self.status.clear();
            }
            Message::NoteInput(v) => self.note_input = v,
            Message::SelectProject(id) => self.selected_project = Some(id),
            Message::PunchIn => self.do_punch_in(),
            Message::PunchStop => self.do_punch_stop(),
            Message::IdleDismissKeep => {
                self.idle_notice = None;
            }
            Message::IdleDiscard => self.do_idle_discard(),
            Message::IdleSplit => self.do_idle_split(),
            Message::RecoveryKeep => {
                self.recovery_open = None;
            }
            Message::RecoveryStopNow => {
                if let Some(open) = self.recovery_open.clone()
                    && let Err(e) = self.db.stop_entry_at(open.id, self.now)
                {
                    self.show_error(e);
                }
                self.recovery_open = None;
                self.refresh();
            }
            Message::RecoveryStopAt(s) => self.recovery_stop_at = s,
            Message::RecoveryStopAtSubmit => self.do_recovery_stop_at(),
            Message::ProjectNew => {
                self.project_edit = Some(ProjectEditState {
                    id: None,
                    name: String::new(),
                    client: String::new(),
                    rate: String::new(),
                    color: "#4FB383".to_string(),
                });
            }
            Message::ProjectEdit(id) => {
                if let Some(p) = self.projects.iter().find(|p| p.id.0 == id).cloned() {
                    self.project_edit = Some(ProjectEditState {
                        id: Some(p.id.0),
                        name: p.name,
                        client: p.client.unwrap_or_default(),
                        rate: p
                            .hourly_rate_cents
                            .map(|v| v.to_string())
                            .unwrap_or_default(),
                        color: p.color_tag,
                    });
                }
            }
            Message::ProjectSave => self.do_project_save(),
            Message::ProjectCancel => self.project_edit = None,
            Message::ProjectName(v) => {
                if let Some(s) = &mut self.project_edit {
                    s.name = v;
                }
            }
            Message::ProjectClient(v) => {
                if let Some(s) = &mut self.project_edit {
                    s.client = v;
                }
            }
            Message::ProjectRate(v) => {
                if let Some(s) = &mut self.project_edit {
                    s.rate = v;
                }
            }
            Message::ProjectColor(v) => {
                if let Some(s) = &mut self.project_edit {
                    s.color = v;
                }
            }
            Message::ProjectArchiveToggle(id) => {
                if let Some(p) = self.projects.iter().find(|p| p.id.0 == id).cloned() {
                    if p.archived {
                        let _ = self.db.archive_project(p.id, false);
                    } else {
                        self.confirm = Some(ConfirmState {
                            message: self.tr(Key::ConfirmArchiveProject).to_string(),
                            action: ConfirmAction::ArchiveProject(id),
                        });
                    }
                }
                self.refresh();
            }
            Message::EntryEdit(id) => self.do_entry_edit(id),
            Message::EntrySave => self.do_entry_save(),
            Message::EntryCancel => self.entry_edit = None,
            Message::EntryNote(v) => {
                if let Some(s) = &mut self.entry_edit {
                    s.note = v;
                }
            }
            Message::EntryStart(v) => {
                if let Some(s) = &mut self.entry_edit {
                    s.start = v;
                }
            }
            Message::EntryEnd(v) => {
                if let Some(s) = &mut self.entry_edit {
                    s.end = v;
                }
            }
            Message::EntryProject(id) => {
                if let Some(s) = &mut self.entry_edit {
                    s.project_id = id;
                }
            }
            Message::EntryDeleteConfirm(id) => {
                self.confirm = Some(ConfirmState {
                    message: self.tr(Key::ConfirmDeleteEntry).to_string(),
                    action: ConfirmAction::DeleteEntry(id),
                });
            }
            Message::ImportPath(v) => self.import_path = v,
            Message::ImportPreview => self.do_import_preview(),
            Message::ImportApply => self.do_import_apply(),
            Message::ExportPath(v) => self.export_path = v,
            Message::ExportFormatPick(v) => self.export_format = v,
            Message::ExportFrom(v) => self.export_from = v,
            Message::ExportTo(v) => self.export_to = v,
            Message::ExportRun => self.do_export(),
            Message::SetLanguage(v) => {
                self.settings.language = v;
                self.lang = Lang::parse(&self.settings.language).unwrap_or(Lang::En);
            }
            Message::SetTheme(v) => {
                self.settings.theme = v;
            }
            Message::SetTimezone(v) => {
                self.settings.timezone = v;
            }
            Message::SetWeekStart(v) => {
                if let Some(ws) = WeekStart::parse(&v) {
                    self.settings.week_start = ws;
                }
            }
            Message::SetIdleLimit(v) => {
                if let Ok(n) = v.parse::<u32>() {
                    self.settings.idle_limit_minutes = n;
                }
            }
            Message::SetRoundingMinutes(v) => {
                if let Ok(n) = v.parse::<u32>() {
                    self.settings.rounding.minutes = n;
                }
            }
            Message::SetRoundingMode(v) => {
                if let Some(m) = RoundingMode::parse(&v) {
                    self.settings.rounding.mode = m;
                }
            }
            Message::SetFontScale(v) => {
                if let Ok(n) = v.parse::<u32>() {
                    self.settings.font_scale_percent = n;
                }
            }
            Message::SetGitPath(v) => {
                self.settings.git_repo_path = if v.trim().is_empty() { None } else { Some(v) };
            }
            Message::SaveSettings => {
                if let Err(e) = self.db.save_settings(&self.settings) {
                    self.show_error(e);
                } else {
                    self.show_status(self.tr(Key::EntrySaved).to_string());
                    self.refresh();
                }
            }
            Message::ConfirmCancel => {
                self.confirm = None;
            }
            Message::ConfirmAccept => self.do_confirm(),
            Message::ErrorDismiss => {
                self.error = None;
            }
        }
        Task::none()
    }
}
