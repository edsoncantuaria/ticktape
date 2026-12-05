use super::*;

impl Database {
    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM settings WHERE key=?1",
                params![key],
                |r| r.get(0),
            )
            .optional()
            .map_err(CoreError::from)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES(?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn load_settings(&self) -> Result<Settings> {
        let mut s = Settings::default();
        if let Some(v) = self.get_setting("language")? {
            s.language = v;
        }
        if let Some(v) = self.get_setting("theme")? {
            s.theme = v;
        }
        if let Some(v) = self.get_setting("timezone")? {
            s.timezone = v;
        }
        if let Some(v) = self.get_setting("week_start")?
            && let Some(ws) = WeekStart::parse(&v)
        {
            s.week_start = ws;
        }
        if let Some(v) = self.get_setting("idle_limit_minutes")?
            && let Ok(n) = v.parse::<u32>()
        {
            s.idle_limit_minutes = n;
        }
        if let Some(v) = self.get_setting("rounding_minutes")?
            && let Ok(n) = v.parse::<u32>()
        {
            s.rounding.minutes = n;
        }
        if let Some(v) = self.get_setting("rounding_mode")?
            && let Some(m) = RoundingMode::parse(&v)
        {
            s.rounding.mode = m;
        }
        if let Some(v) = self.get_setting("font_scale_percent")?
            && let Ok(n) = v.parse::<u32>()
        {
            s.font_scale_percent = n;
        }
        if let Some(v) = self.get_setting("git_repo_path")?
            && !v.is_empty()
        {
            s.git_repo_path = Some(v);
        }
        Ok(s)
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        self.set_setting("language", &s.language)?;
        self.set_setting("theme", &s.theme)?;
        self.set_setting("timezone", &s.timezone)?;
        self.set_setting("week_start", s.week_start.as_str())?;
        self.set_setting("idle_limit_minutes", &s.idle_limit_minutes.to_string())?;
        self.set_setting("rounding_minutes", &s.rounding.minutes.to_string())?;
        self.set_setting("rounding_mode", s.rounding.mode.as_str())?;
        self.set_setting("font_scale_percent", &s.font_scale_percent.to_string())?;
        self.set_setting("git_repo_path", s.git_repo_path.as_deref().unwrap_or(""))?;
        Ok(())
    }
}
