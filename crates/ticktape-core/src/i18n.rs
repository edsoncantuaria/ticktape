use chrono::Datelike;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lang {
    En,
    PtBr,
    Es,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-BR",
            Self::Es => "es",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "en" | "en-US" => Some(Self::En),
            "pt-BR" | "pt" => Some(Self::PtBr),
            "es" | "es-ES" => Some(Self::Es),
            _ => None,
        }
    }

    pub fn all() -> [Self; 3] {
        [Self::En, Self::PtBr, Self::Es]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::PtBr => "Português (Brasil)",
            Self::Es => "Español",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    AppName,
    Today,
    Week,
    Projects,
    Settings,
    About,
    PunchIn,
    Stop,
    Project,
    TaskNote,
    Start,
    End,
    Duration,
    NoEntriesToday,
    Running,
    IdleDetected,
    IdleDiscard,
    IdleKeep,
    IdleSplit,
    IdleUnavailable,
    ManualPause,
    ResumeTimer,
    TimerWasOpen,
    KeepRunning,
    StopNow,
    StopAt,
    Save,
    Cancel,
    Delete,
    Edit,
    Archive,
    Unarchive,
    ConfirmDeleteEntry,
    ConfirmArchiveProject,
    NewProject,
    EditProject,
    ProjectName,
    Client,
    HourlyRate,
    ColorTag,
    Archived,
    NoProjects,
    ImportExport,
    Import,
    Export,
    Preview,
    Duplicates,
    Imported,
    Skipped,
    SourceFile,
    Format,
    From,
    To,
    Language,
    Theme,
    Dark,
    Light,
    Timezone,
    WeekStartsOn,
    Sunday,
    Monday,
    IdleLimit,
    Rounding,
    RoundingNone,
    RoundingUp,
    RoundingNearest,
    Minutes,
    FontScale,
    GitRepoPath,
    GitContext,
    LoadCommits,
    NoCommits,
    Version,
    Licenses,
    LegalNotice,
    LegalText,
    LocalDataOnly,
    PreviousWeek,
    Billable,
    Total,
    HoursByDay,
    HoursByProject,
    NoValue,
    Notes,
    Status,
    TodayTotal,
    WeekTotal,
    OverlapError,
    EndBeforeStart,
    NameRequired,
    NoRunningEntry,
    AlreadyRunning,
    EntrySaved,
    EntryDeleted,
    ProjectSaved,
    ProjectArchived,
    ExportDone,
    ImportDone,
    Csv,
    Json,
    Ics,
    InvoiceJson,
    Apply,
    Close,
    Back,
    SelectProject,
    NoProjectSelected,
    Entries,
    // CLI/help
    CliStatusRunning,
    CliStatusStopped,
    // UI labels/placeholders
    DatePlaceholder,
    DateTimePlaceholder,
    TimezonePlaceholder,
    GitPathPlaceholder,
    ImportFilePlaceholder,
    SourceLabel,
    CandidatesLabel,
    NewProjectsLabel,
    InvalidRate,
    InvalidDateTime,
    SettingsSaved,
    KeyboardHelp,
    LicenseThirdParty,
}

pub const ALL_KEYS: &[Key] = &[
    Key::AppName,
    Key::Today,
    Key::Week,
    Key::Projects,
    Key::Settings,
    Key::About,
    Key::PunchIn,
    Key::Stop,
    Key::Project,
    Key::TaskNote,
    Key::Start,
    Key::End,
    Key::Duration,
    Key::NoEntriesToday,
    Key::Running,
    Key::IdleDetected,
    Key::IdleDiscard,
    Key::IdleKeep,
    Key::IdleSplit,
    Key::IdleUnavailable,
    Key::ManualPause,
    Key::ResumeTimer,
    Key::TimerWasOpen,
    Key::KeepRunning,
    Key::StopNow,
    Key::StopAt,
    Key::Save,
    Key::Cancel,
    Key::Delete,
    Key::Edit,
    Key::Archive,
    Key::Unarchive,
    Key::ConfirmDeleteEntry,
    Key::ConfirmArchiveProject,
    Key::NewProject,
    Key::EditProject,
    Key::ProjectName,
    Key::Client,
    Key::HourlyRate,
    Key::ColorTag,
    Key::Archived,
    Key::NoProjects,
    Key::ImportExport,
    Key::Import,
    Key::Export,
    Key::Preview,
    Key::Duplicates,
    Key::Imported,
    Key::Skipped,
    Key::SourceFile,
    Key::Format,
    Key::From,
    Key::To,
    Key::Language,
    Key::Theme,
    Key::Dark,
    Key::Light,
    Key::Timezone,
    Key::WeekStartsOn,
    Key::Sunday,
    Key::Monday,
    Key::IdleLimit,
    Key::Rounding,
    Key::RoundingNone,
    Key::RoundingUp,
    Key::RoundingNearest,
    Key::Minutes,
    Key::FontScale,
    Key::GitRepoPath,
    Key::GitContext,
    Key::LoadCommits,
    Key::NoCommits,
    Key::Version,
    Key::Licenses,
    Key::LegalNotice,
    Key::LegalText,
    Key::LocalDataOnly,
    Key::PreviousWeek,
    Key::Billable,
    Key::Total,
    Key::HoursByDay,
    Key::HoursByProject,
    Key::NoValue,
    Key::Notes,
    Key::Status,
    Key::TodayTotal,
    Key::WeekTotal,
    Key::OverlapError,
    Key::EndBeforeStart,
    Key::NameRequired,
    Key::NoRunningEntry,
    Key::AlreadyRunning,
    Key::EntrySaved,
    Key::EntryDeleted,
    Key::ProjectSaved,
    Key::ProjectArchived,
    Key::ExportDone,
    Key::ImportDone,
    Key::Csv,
    Key::Json,
    Key::Ics,
    Key::InvoiceJson,
    Key::Apply,
    Key::Close,
    Key::Back,
    Key::SelectProject,
    Key::NoProjectSelected,
    Key::Entries,
    Key::CliStatusRunning,
    Key::CliStatusStopped,
    Key::DatePlaceholder,
    Key::DateTimePlaceholder,
    Key::TimezonePlaceholder,
    Key::GitPathPlaceholder,
    Key::ImportFilePlaceholder,
    Key::SourceLabel,
    Key::CandidatesLabel,
    Key::NewProjectsLabel,
    Key::InvalidRate,
    Key::InvalidDateTime,
    Key::SettingsSaved,
    Key::KeyboardHelp,
    Key::LicenseThirdParty,
];

pub fn t(lang: Lang, key: Key) -> &'static str {
    match (lang, key) {
        (_, Key::AppName) => "Ticktape",
        (Lang::En, Key::Today) => "Today",
        (Lang::PtBr, Key::Today) => "Hoje",
        (Lang::Es, Key::Today) => "Hoy",
        (Lang::En, Key::Week) => "Week",
        (Lang::PtBr, Key::Week) => "Semana",
        (Lang::Es, Key::Week) => "Semana",
        (Lang::En, Key::Projects) => "Projects",
        (Lang::PtBr, Key::Projects) => "Projetos",
        (Lang::Es, Key::Projects) => "Proyectos",
        (Lang::En, Key::Settings) => "Settings",
        (Lang::PtBr, Key::Settings) => "Ajustes",
        (Lang::Es, Key::Settings) => "Ajustes",
        (Lang::En, Key::About) => "About",
        (Lang::PtBr, Key::About) => "Sobre",
        (Lang::Es, Key::About) => "Acerca de",
        (Lang::En, Key::PunchIn) => "PUNCH IN",
        (Lang::PtBr, Key::PunchIn) => "REGISTRAR ENTRADA",
        (Lang::Es, Key::PunchIn) => "FICHAR ENTRADA",
        (Lang::En, Key::Stop) => "STOP",
        (Lang::PtBr, Key::Stop) => "PARAR",
        (Lang::Es, Key::Stop) => "DETENER",
        (Lang::En, Key::Project) => "Project",
        (Lang::PtBr, Key::Project) => "Projeto",
        (Lang::Es, Key::Project) => "Proyecto",
        (Lang::En, Key::TaskNote) => "Task / note",
        (Lang::PtBr, Key::TaskNote) => "Tarefa / nota",
        (Lang::Es, Key::TaskNote) => "Tarea / nota",
        (Lang::En, Key::Start) => "Start",
        (Lang::PtBr, Key::Start) => "Início",
        (Lang::Es, Key::Start) => "Inicio",
        (Lang::En, Key::End) => "End",
        (Lang::PtBr, Key::End) => "Fim",
        (Lang::Es, Key::End) => "Fin",
        (Lang::En, Key::Duration) => "Duration",
        (Lang::PtBr, Key::Duration) => "Duração",
        (Lang::Es, Key::Duration) => "Duración",
        (Lang::En, Key::NoEntriesToday) => "No entries today.",
        (Lang::PtBr, Key::NoEntriesToday) => "Nenhum apontamento hoje.",
        (Lang::Es, Key::NoEntriesToday) => "No hay registros hoy.",
        (Lang::En, Key::Running) => "Running",
        (Lang::PtBr, Key::Running) => "Em andamento",
        (Lang::Es, Key::Running) => "En curso",
        (Lang::En, Key::IdleDetected) => "Away time detected",
        (Lang::PtBr, Key::IdleDetected) => "Ausência detectada",
        (Lang::Es, Key::IdleDetected) => "Ausencia detectada",
        (Lang::En, Key::IdleDiscard) => "Discard idle time",
        (Lang::PtBr, Key::IdleDiscard) => "Descartar tempo parado",
        (Lang::Es, Key::IdleDiscard) => "Descartar tiempo inactivo",
        (Lang::En, Key::IdleKeep) => "Keep",
        (Lang::PtBr, Key::IdleKeep) => "Manter",
        (Lang::Es, Key::IdleKeep) => "Mantener",
        (Lang::En, Key::IdleSplit) => "Split",
        (Lang::PtBr, Key::IdleSplit) => "Dividir",
        (Lang::Es, Key::IdleSplit) => "Dividir",
        (Lang::En, Key::IdleUnavailable) => {
            "Idle detection unavailable in this environment: use manual pause."
        }
        (Lang::PtBr, Key::IdleUnavailable) => {
            "Detecção de ociosidade indisponível neste ambiente: use pausa manual."
        }
        (Lang::Es, Key::IdleUnavailable) => {
            "Detección de inactividad no disponible en este entorno: use pausa manual."
        }
        (Lang::En, Key::ManualPause) => "Manual pause",
        (Lang::PtBr, Key::ManualPause) => "Pausa manual",
        (Lang::Es, Key::ManualPause) => "Pausa manual",
        (Lang::En, Key::ResumeTimer) => "Resume timer",
        (Lang::PtBr, Key::ResumeTimer) => "Retomar timer",
        (Lang::Es, Key::ResumeTimer) => "Reanudar temporizador",
        (Lang::En, Key::TimerWasOpen) => "The timer was left open since",
        (Lang::PtBr, Key::TimerWasOpen) => "O timer ficou aberto desde",
        (Lang::Es, Key::TimerWasOpen) => "El temporizador quedó abierto desde",
        (Lang::En, Key::KeepRunning) => "Keep running",
        (Lang::PtBr, Key::KeepRunning) => "Manter em andamento",
        (Lang::Es, Key::KeepRunning) => "Mantener en curso",
        (Lang::En, Key::StopNow) => "Stop now",
        (Lang::PtBr, Key::StopNow) => "Parar agora",
        (Lang::Es, Key::StopNow) => "Detener ahora",
        (Lang::En, Key::StopAt) => "Stop at",
        (Lang::PtBr, Key::StopAt) => "Parar em",
        (Lang::Es, Key::StopAt) => "Detener en",
        (Lang::En, Key::Save) => "Save",
        (Lang::PtBr, Key::Save) => "Salvar",
        (Lang::Es, Key::Save) => "Guardar",
        (Lang::En, Key::Cancel) => "Cancel",
        (Lang::PtBr, Key::Cancel) => "Cancelar",
        (Lang::Es, Key::Cancel) => "Cancelar",
        (Lang::En, Key::Delete) => "Delete",
        (Lang::PtBr, Key::Delete) => "Apagar",
        (Lang::Es, Key::Delete) => "Eliminar",
        (Lang::En, Key::Edit) => "Edit",
        (Lang::PtBr, Key::Edit) => "Editar",
        (Lang::Es, Key::Edit) => "Editar",
        (Lang::En, Key::Archive) => "Archive",
        (Lang::PtBr, Key::Archive) => "Arquivar",
        (Lang::Es, Key::Archive) => "Archivar",
        (Lang::En, Key::Unarchive) => "Unarchive",
        (Lang::PtBr, Key::Unarchive) => "Desarquivar",
        (Lang::Es, Key::Unarchive) => "Desarchivar",
        (Lang::En, Key::ConfirmDeleteEntry) => "Delete this time entry? This cannot be undone.",
        (Lang::PtBr, Key::ConfirmDeleteEntry) => {
            "Apagar este apontamento? Isso não pode ser desfeito."
        }
        (Lang::Es, Key::ConfirmDeleteEntry) => {
            "¿Eliminar este registro? Esto no se puede deshacer."
        }
        (Lang::En, Key::ConfirmArchiveProject) => {
            "Archive this project? It will be hidden from new entries."
        }
        (Lang::PtBr, Key::ConfirmArchiveProject) => {
            "Arquivar este projeto? Ele ficará oculto para novos apontamentos."
        }
        (Lang::Es, Key::ConfirmArchiveProject) => {
            "¿Archivar este proyecto? Quedará oculto para nuevos registros."
        }
        (Lang::En, Key::NewProject) => "New project",
        (Lang::PtBr, Key::NewProject) => "Novo projeto",
        (Lang::Es, Key::NewProject) => "Nuevo proyecto",
        (Lang::En, Key::EditProject) => "Edit project",
        (Lang::PtBr, Key::EditProject) => "Editar projeto",
        (Lang::Es, Key::EditProject) => "Editar proyecto",
        (Lang::En, Key::ProjectName) => "Project name",
        (Lang::PtBr, Key::ProjectName) => "Nome do projeto",
        (Lang::Es, Key::ProjectName) => "Nombre del proyecto",
        (Lang::En, Key::Client) => "Client (optional)",
        (Lang::PtBr, Key::Client) => "Cliente (opcional)",
        (Lang::Es, Key::Client) => "Cliente (opcional)",
        (Lang::En, Key::HourlyRate) => "Hourly rate (cents, optional)",
        (Lang::PtBr, Key::HourlyRate) => "Valor/hora (centavos, opcional)",
        (Lang::Es, Key::HourlyRate) => "Tarifa por hora (centavos, opcional)",
        (Lang::En, Key::ColorTag) => "Color tag",
        (Lang::PtBr, Key::ColorTag) => "Cor",
        (Lang::Es, Key::ColorTag) => "Color",
        (Lang::En, Key::Archived) => "Archived",
        (Lang::PtBr, Key::Archived) => "Arquivado",
        (Lang::Es, Key::Archived) => "Archivado",
        (Lang::En, Key::NoProjects) => "No projects yet.",
        (Lang::PtBr, Key::NoProjects) => "Nenhum projeto ainda.",
        (Lang::Es, Key::NoProjects) => "Aún no hay proyectos.",
        (Lang::En, Key::ImportExport) => "Import / Export",
        (Lang::PtBr, Key::ImportExport) => "Importar / Exportar",
        (Lang::Es, Key::ImportExport) => "Importar / Exportar",
        (Lang::En, Key::Import) => "Import",
        (Lang::PtBr, Key::Import) => "Importar",
        (Lang::Es, Key::Import) => "Importar",
        (Lang::En, Key::Export) => "Export",
        (Lang::PtBr, Key::Export) => "Exportar",
        (Lang::Es, Key::Export) => "Exportar",
        (Lang::En, Key::Preview) => "Preview",
        (Lang::PtBr, Key::Preview) => "Pré-visualizar",
        (Lang::Es, Key::Preview) => "Vista previa",
        (Lang::En, Key::Duplicates) => "Duplicates",
        (Lang::PtBr, Key::Duplicates) => "Duplicados",
        (Lang::Es, Key::Duplicates) => "Duplicados",
        (Lang::En, Key::Imported) => "Imported",
        (Lang::PtBr, Key::Imported) => "Importados",
        (Lang::Es, Key::Imported) => "Importados",
        (Lang::En, Key::Skipped) => "Skipped",
        (Lang::PtBr, Key::Skipped) => "Ignorados",
        (Lang::Es, Key::Skipped) => "Omitidos",
        (Lang::En, Key::SourceFile) => "Source file",
        (Lang::PtBr, Key::SourceFile) => "Arquivo de origem",
        (Lang::Es, Key::SourceFile) => "Archivo de origen",
        (Lang::En, Key::Format) => "Format",
        (Lang::PtBr, Key::Format) => "Formato",
        (Lang::Es, Key::Format) => "Formato",
        (Lang::En, Key::From) => "From",
        (Lang::PtBr, Key::From) => "De",
        (Lang::Es, Key::From) => "Desde",
        (Lang::En, Key::To) => "To",
        (Lang::PtBr, Key::To) => "Até",
        (Lang::Es, Key::To) => "Hasta",
        (Lang::En, Key::Language) => "Language",
        (Lang::PtBr, Key::Language) => "Idioma",
        (Lang::Es, Key::Language) => "Idioma",
        (Lang::En, Key::Theme) => "Theme",
        (Lang::PtBr, Key::Theme) => "Tema",
        (Lang::Es, Key::Theme) => "Tema",
        (Lang::En, Key::Dark) => "Dark",
        (Lang::PtBr, Key::Dark) => "Escuro",
        (Lang::Es, Key::Dark) => "Oscuro",
        (Lang::En, Key::Light) => "Light",
        (Lang::PtBr, Key::Light) => "Claro",
        (Lang::Es, Key::Light) => "Claro",
        (Lang::En, Key::Timezone) => "Timezone",
        (Lang::PtBr, Key::Timezone) => "Fuso horário",
        (Lang::Es, Key::Timezone) => "Zona horaria",
        (Lang::En, Key::WeekStartsOn) => "Week starts on",
        (Lang::PtBr, Key::WeekStartsOn) => "Semana começa em",
        (Lang::Es, Key::WeekStartsOn) => "La semana comienza en",
        (Lang::En, Key::Sunday) => "Sunday",
        (Lang::PtBr, Key::Sunday) => "Domingo",
        (Lang::Es, Key::Sunday) => "Domingo",
        (Lang::En, Key::Monday) => "Monday",
        (Lang::PtBr, Key::Monday) => "Segunda-feira",
        (Lang::Es, Key::Monday) => "Lunes",
        (Lang::En, Key::IdleLimit) => "Idle limit",
        (Lang::PtBr, Key::IdleLimit) => "Limite de ociosidade",
        (Lang::Es, Key::IdleLimit) => "Límite de inactividad",
        (Lang::En, Key::Rounding) => "Rounding (reports only)",
        (Lang::PtBr, Key::Rounding) => "Arredondamento (só relatórios)",
        (Lang::Es, Key::Rounding) => "Redondeo (solo informes)",
        (Lang::En, Key::RoundingNone) => "None",
        (Lang::PtBr, Key::RoundingNone) => "Nenhum",
        (Lang::Es, Key::RoundingNone) => "Ninguno",
        (Lang::En, Key::RoundingUp) => "Up",
        (Lang::PtBr, Key::RoundingUp) => "Acima",
        (Lang::Es, Key::RoundingUp) => "Arriba",
        (Lang::En, Key::RoundingNearest) => "Nearest",
        (Lang::PtBr, Key::RoundingNearest) => "Próximo",
        (Lang::Es, Key::RoundingNearest) => "Cercano",
        (Lang::En, Key::Minutes) => "minutes",
        (Lang::PtBr, Key::Minutes) => "minutos",
        (Lang::Es, Key::Minutes) => "minutos",
        (Lang::En, Key::FontScale) => "Font scale",
        (Lang::PtBr, Key::FontScale) => "Escala de fonte",
        (Lang::Es, Key::FontScale) => "Escala de fuente",
        (Lang::En, Key::GitRepoPath) => "Git repository path (optional)",
        (Lang::PtBr, Key::GitRepoPath) => "Caminho do repositório Git (opcional)",
        (Lang::Es, Key::GitRepoPath) => "Ruta del repositorio Git (opcional)",
        (Lang::En, Key::GitContext) => "Git context",
        (Lang::PtBr, Key::GitContext) => "Contexto Git",
        (Lang::Es, Key::GitContext) => "Contexto Git",
        (Lang::En, Key::LoadCommits) => "Load commits",
        (Lang::PtBr, Key::LoadCommits) => "Carregar commits",
        (Lang::Es, Key::LoadCommits) => "Cargar commits",
        (Lang::En, Key::NoCommits) => "No commits found for this period.",
        (Lang::PtBr, Key::NoCommits) => "Nenhum commit encontrado para este período.",
        (Lang::Es, Key::NoCommits) => "No se encontraron commits para este período.",
        (Lang::En, Key::Version) => "Version",
        (Lang::PtBr, Key::Version) => "Versão",
        (Lang::Es, Key::Version) => "Versión",
        (Lang::En, Key::Licenses) => "Licenses",
        (Lang::PtBr, Key::Licenses) => "Licenças",
        (Lang::Es, Key::Licenses) => "Licencias",
        (Lang::En, Key::LegalNotice) => "Legal notice",
        (Lang::PtBr, Key::LegalNotice) => "Aviso legal",
        (Lang::Es, Key::LegalNotice) => "Aviso legal",
        (Lang::En, Key::LegalText) => {
            "Ticktape is not a legal timekeeping or labor-compliance system. It is a personal productivity tool."
        }
        (Lang::PtBr, Key::LegalText) => {
            "O Ticktape não é um sistema de controle de ponto legal/CLT. É uma ferramenta pessoal de produtividade."
        }
        (Lang::Es, Key::LegalText) => {
            "Ticktape no es un sistema legal de control horario laboral. Es una herramienta personal de productividad."
        }
        (Lang::En, Key::LocalDataOnly) => {
            "All data stays local on this device. No telemetry. No server."
        }
        (Lang::PtBr, Key::LocalDataOnly) => {
            "Todos os dados ficam locais neste dispositivo. Sem telemetria. Sem servidor."
        }
        (Lang::Es, Key::LocalDataOnly) => {
            "Todos los datos permanecen locales en este dispositivo. Sin telemetría. Sin servidor."
        }
        (Lang::En, Key::PreviousWeek) => "Previous week",
        (Lang::PtBr, Key::PreviousWeek) => "Semana anterior",
        (Lang::Es, Key::PreviousWeek) => "Semana anterior",
        (Lang::En, Key::Billable) => "Billable",
        (Lang::PtBr, Key::Billable) => "A faturar",
        (Lang::Es, Key::Billable) => "Facturable",
        (Lang::En, Key::Total) => "Total",
        (Lang::PtBr, Key::Total) => "Total",
        (Lang::Es, Key::Total) => "Total",
        (Lang::En, Key::HoursByDay) => "Hours by day",
        (Lang::PtBr, Key::HoursByDay) => "Horas por dia",
        (Lang::Es, Key::HoursByDay) => "Horas por día",
        (Lang::En, Key::HoursByProject) => "Hours by project",
        (Lang::PtBr, Key::HoursByProject) => "Horas por projeto",
        (Lang::Es, Key::HoursByProject) => "Horas por proyecto",
        (Lang::En, Key::NoValue) => "No hourly rate",
        (Lang::PtBr, Key::NoValue) => "Sem valor/hora",
        (Lang::Es, Key::NoValue) => "Sin tarifa por hora",
        (Lang::En, Key::Notes) => "Notes",
        (Lang::PtBr, Key::Notes) => "Notas",
        (Lang::Es, Key::Notes) => "Notas",
        (Lang::En, Key::Status) => "Status",
        (Lang::PtBr, Key::Status) => "Estado",
        (Lang::Es, Key::Status) => "Estado",
        (Lang::En, Key::TodayTotal) => "Today total",
        (Lang::PtBr, Key::TodayTotal) => "Total de hoje",
        (Lang::Es, Key::TodayTotal) => "Total de hoy",
        (Lang::En, Key::WeekTotal) => "Week total",
        (Lang::PtBr, Key::WeekTotal) => "Total da semana",
        (Lang::Es, Key::WeekTotal) => "Total de la semana",
        (Lang::En, Key::OverlapError) => {
            "Time entry overlaps an existing entry; adjust start/end to avoid overlap."
        }
        (Lang::PtBr, Key::OverlapError) => {
            "O apontamento sobrepõe outro existente; ajuste início/fim para evitar sobreposição."
        }
        (Lang::Es, Key::OverlapError) => {
            "El registro se superpone con otro existente; ajuste inicio/fin para evitar la superposición."
        }
        (Lang::En, Key::EndBeforeStart) => "End cannot be before start.",
        (Lang::PtBr, Key::EndBeforeStart) => "O fim não pode ser antes do início.",
        (Lang::Es, Key::EndBeforeStart) => "El fin no puede ser anterior al inicio.",
        (Lang::En, Key::NameRequired) => "Name is required.",
        (Lang::PtBr, Key::NameRequired) => "O nome é obrigatório.",
        (Lang::Es, Key::NameRequired) => "El nombre es obligatorio.",
        (Lang::En, Key::NoRunningEntry) => "No entry is currently running.",
        (Lang::PtBr, Key::NoRunningEntry) => "Nenhum apontamento está em andamento.",
        (Lang::Es, Key::NoRunningEntry) => "No hay ningún registro en curso.",
        (Lang::En, Key::AlreadyRunning) => "An entry is already running.",
        (Lang::PtBr, Key::AlreadyRunning) => "Já existe um apontamento em andamento.",
        (Lang::Es, Key::AlreadyRunning) => "Ya hay un registro en curso.",
        (Lang::En, Key::EntrySaved) => "Entry saved.",
        (Lang::PtBr, Key::EntrySaved) => "Apontamento salvo.",
        (Lang::Es, Key::EntrySaved) => "Registro guardado.",
        (Lang::En, Key::EntryDeleted) => "Entry deleted.",
        (Lang::PtBr, Key::EntryDeleted) => "Apontamento apagado.",
        (Lang::Es, Key::EntryDeleted) => "Registro eliminado.",
        (Lang::En, Key::ProjectSaved) => "Project saved.",
        (Lang::PtBr, Key::ProjectSaved) => "Projeto salvo.",
        (Lang::Es, Key::ProjectSaved) => "Proyecto guardado.",
        (Lang::En, Key::ProjectArchived) => "Project archived.",
        (Lang::PtBr, Key::ProjectArchived) => "Projeto arquivado.",
        (Lang::Es, Key::ProjectArchived) => "Proyecto archivado.",
        (Lang::En, Key::ExportDone) => "Export completed.",
        (Lang::PtBr, Key::ExportDone) => "Exportação concluída.",
        (Lang::Es, Key::ExportDone) => "Exportación completada.",
        (Lang::En, Key::ImportDone) => "Import completed.",
        (Lang::PtBr, Key::ImportDone) => "Importação concluída.",
        (Lang::Es, Key::ImportDone) => "Importación completada.",
        (Lang::En, Key::Csv) => "CSV",
        (Lang::PtBr, Key::Csv) => "CSV",
        (Lang::Es, Key::Csv) => "CSV",
        (Lang::En, Key::Json) => "JSON",
        (Lang::PtBr, Key::Json) => "JSON",
        (Lang::Es, Key::Json) => "JSON",
        (Lang::En, Key::Ics) => "ICS",
        (Lang::PtBr, Key::Ics) => "ICS",
        (Lang::Es, Key::Ics) => "ICS",
        (Lang::En, Key::InvoiceJson) => "Invoice JSON",
        (Lang::PtBr, Key::InvoiceJson) => "JSON de proposta/recibo",
        (Lang::Es, Key::InvoiceJson) => "JSON de propuesta/recibo",
        (Lang::En, Key::Apply) => "Apply",
        (Lang::PtBr, Key::Apply) => "Aplicar",
        (Lang::Es, Key::Apply) => "Aplicar",
        (Lang::En, Key::Close) => "Close",
        (Lang::PtBr, Key::Close) => "Fechar",
        (Lang::Es, Key::Close) => "Cerrar",
        (Lang::En, Key::Back) => "Back",
        (Lang::PtBr, Key::Back) => "Voltar",
        (Lang::Es, Key::Back) => "Volver",
        (Lang::En, Key::SelectProject) => "Select a project",
        (Lang::PtBr, Key::SelectProject) => "Selecione um projeto",
        (Lang::Es, Key::SelectProject) => "Seleccione un proyecto",
        (Lang::En, Key::NoProjectSelected) => "No project selected.",
        (Lang::PtBr, Key::NoProjectSelected) => "Nenhum projeto selecionado.",
        (Lang::Es, Key::NoProjectSelected) => "Ningún proyecto seleccionado.",
        (Lang::En, Key::Entries) => "Entries",
        (Lang::PtBr, Key::Entries) => "Apontamentos",
        (Lang::Es, Key::Entries) => "Registros",
        (Lang::En, Key::CliStatusRunning) => "running",
        (Lang::PtBr, Key::CliStatusRunning) => "em andamento",
        (Lang::Es, Key::CliStatusRunning) => "en curso",
        (Lang::En, Key::CliStatusStopped) => "stopped",
        (Lang::PtBr, Key::CliStatusStopped) => "parado",
        (Lang::Es, Key::CliStatusStopped) => "detenido",

        (Lang::En, Key::DatePlaceholder) => "YYYY-MM-DD",
        (Lang::PtBr, Key::DatePlaceholder) => "AAAA-MM-DD",
        (Lang::Es, Key::DatePlaceholder) => "AAAA-MM-DD",
        (Lang::En, Key::DateTimePlaceholder) => "YYYY-MM-DD HH:MM:SS",
        (Lang::PtBr, Key::DateTimePlaceholder) => "AAAA-MM-DD HH:MM:SS",
        (Lang::Es, Key::DateTimePlaceholder) => "AAAA-MM-DD HH:MM:SS",
        (Lang::En, Key::TimezonePlaceholder) => "IANA timezone",
        (Lang::PtBr, Key::TimezonePlaceholder) => "Fuso IANA",
        (Lang::Es, Key::TimezonePlaceholder) => "Zona horaria IANA",
        (Lang::En, Key::GitPathPlaceholder) => "Repository path (optional)",
        (Lang::PtBr, Key::GitPathPlaceholder) => "Caminho do repo (opcional)",
        (Lang::Es, Key::GitPathPlaceholder) => "Ruta del repo (opcional)",
        (Lang::En, Key::ImportFilePlaceholder) => "CSV file (Toggl / Clockify)",
        (Lang::PtBr, Key::ImportFilePlaceholder) => "Arquivo CSV (Toggl / Clockify)",
        (Lang::Es, Key::ImportFilePlaceholder) => "Archivo CSV (Toggl / Clockify)",
        (Lang::En, Key::SourceLabel) => "Source",
        (Lang::PtBr, Key::SourceLabel) => "Origem",
        (Lang::Es, Key::SourceLabel) => "Origen",
        (Lang::En, Key::CandidatesLabel) => "Candidates",
        (Lang::PtBr, Key::CandidatesLabel) => "Candidatos",
        (Lang::Es, Key::CandidatesLabel) => "Candidatos",
        (Lang::En, Key::NewProjectsLabel) => "New projects",
        (Lang::PtBr, Key::NewProjectsLabel) => "Novos projetos",
        (Lang::Es, Key::NewProjectsLabel) => "Proyectos nuevos",
        (Lang::En, Key::InvalidRate) => "Invalid hourly rate.",
        (Lang::PtBr, Key::InvalidRate) => "Valor/hora inválido.",
        (Lang::Es, Key::InvalidRate) => "Tarifa por hora inválida.",
        (Lang::En, Key::InvalidDateTime) => "Expected YYYY-MM-DD HH:MM:SS.",
        (Lang::PtBr, Key::InvalidDateTime) => "Esperado AAAA-MM-DD HH:MM:SS.",
        (Lang::Es, Key::InvalidDateTime) => "Se esperaba AAAA-MM-DD HH:MM:SS.",
        (Lang::En, Key::SettingsSaved) => "Settings saved.",
        (Lang::PtBr, Key::SettingsSaved) => "Ajustes salvos.",
        (Lang::Es, Key::SettingsSaved) => "Ajustes guardados.",
        (Lang::En, Key::KeyboardHelp) => {
            "Keyboard: Tab/Shift+Tab moves focus, Enter/Space activates buttons."
        }
        (Lang::PtBr, Key::KeyboardHelp) => {
            "Teclado: Tab/Shift+Tab move o foco, Enter/Espaço ativa botões."
        }
        (Lang::Es, Key::KeyboardHelp) => {
            "Teclado: Tab/Shift+Tab mueve el foco, Enter/Espacio activa botones."
        }
        (Lang::En, Key::LicenseThirdParty) => "See THIRD_PARTY.md for full dependency licenses.",
        (Lang::PtBr, Key::LicenseThirdParty) => {
            "Veja THIRD_PARTY.md para as licenças completas das dependências."
        }
        (Lang::Es, Key::LicenseThirdParty) => {
            "Vea THIRD_PARTY.md para las licencias completas de dependencias."
        }
    }
}

/// Formats a decimal number with locale-friendly separator.
pub fn format_number(lang: Lang, value: f64, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, value);
    match lang {
        Lang::En => s,
        Lang::PtBr | Lang::Es => s.replace('.', ","),
    }
}

/// Formats cents as a currency-like decimal without symbol (neutral).
pub fn format_cents(lang: Lang, cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.unsigned_abs();
    let whole = abs / 100;
    let frac = abs % 100;
    let num = format!("{whole}.{frac:02}");
    let num = match lang {
        Lang::En => num,
        Lang::PtBr | Lang::Es => num.replace('.', ","),
    };
    format!("{sign}{num}")
}

pub fn weekday_short(lang: Lang, weekday: chrono::Weekday) -> &'static str {
    use chrono::Weekday::*;
    match (lang, weekday) {
        (Lang::En, Mon) => "Mon",
        (Lang::En, Tue) => "Tue",
        (Lang::En, Wed) => "Wed",
        (Lang::En, Thu) => "Thu",
        (Lang::En, Fri) => "Fri",
        (Lang::En, Sat) => "Sat",
        (Lang::En, Sun) => "Sun",
        (Lang::PtBr, Mon) => "seg",
        (Lang::PtBr, Tue) => "ter",
        (Lang::PtBr, Wed) => "qua",
        (Lang::PtBr, Thu) => "qui",
        (Lang::PtBr, Fri) => "sex",
        (Lang::PtBr, Sat) => "sáb",
        (Lang::PtBr, Sun) => "dom",
        (Lang::Es, Mon) => "lun",
        (Lang::Es, Tue) => "mar",
        (Lang::Es, Wed) => "mié",
        (Lang::Es, Thu) => "jue",
        (Lang::Es, Fri) => "vie",
        (Lang::Es, Sat) => "sáb",
        (Lang::Es, Sun) => "dom",
    }
}

pub fn month_short(lang: Lang, month: u32) -> &'static str {
    match (lang, month) {
        (Lang::En, 1) => "Jan",
        (Lang::En, 2) => "Feb",
        (Lang::En, 3) => "Mar",
        (Lang::En, 4) => "Apr",
        (Lang::En, 5) => "May",
        (Lang::En, 6) => "Jun",
        (Lang::En, 7) => "Jul",
        (Lang::En, 8) => "Aug",
        (Lang::En, 9) => "Sep",
        (Lang::En, 10) => "Oct",
        (Lang::En, 11) => "Nov",
        (Lang::En, 12) => "Dec",
        (Lang::PtBr, 1) => "jan",
        (Lang::PtBr, 2) => "fev",
        (Lang::PtBr, 3) => "mar",
        (Lang::PtBr, 4) => "abr",
        (Lang::PtBr, 5) => "mai",
        (Lang::PtBr, 6) => "jun",
        (Lang::PtBr, 7) => "jul",
        (Lang::PtBr, 8) => "ago",
        (Lang::PtBr, 9) => "set",
        (Lang::PtBr, 10) => "out",
        (Lang::PtBr, 11) => "nov",
        (Lang::PtBr, 12) => "dez",
        (Lang::Es, 1) => "ene",
        (Lang::Es, 2) => "feb",
        (Lang::Es, 3) => "mar",
        (Lang::Es, 4) => "abr",
        (Lang::Es, 5) => "may",
        (Lang::Es, 6) => "jun",
        (Lang::Es, 7) => "jul",
        (Lang::Es, 8) => "ago",
        (Lang::Es, 9) => "sep",
        (Lang::Es, 10) => "oct",
        (Lang::Es, 11) => "nov",
        (Lang::Es, 12) => "dic",
        _ => "---",
    }
}

/// Localized short date like "Dec 5" / "5 dez" / "5 dic".
pub fn format_day_month(lang: Lang, date: chrono::NaiveDate) -> String {
    let day = date.day();
    let month = month_short(lang, date.month());
    match lang {
        Lang::En => format!("{month} {day}"),
        Lang::PtBr | Lang::Es => format!("{day} {month}"),
    }
}

/// Localized weekday + day + month like "Fri, Dec 5" / "sex, 5 dez" / "vie, 5 dic".
pub fn format_weekday_day_month(lang: Lang, date: chrono::NaiveDate) -> String {
    let wd = weekday_short(lang, date.weekday());
    let dm = format_day_month(lang, date);
    format!("{wd}, {dm}")
}

/// Localized week range like "Nov 30 – Dec 6, 2026" / "30 nov – 6 dez 2026".
pub fn format_week_range(lang: Lang, start: chrono::NaiveDate, end: chrono::NaiveDate) -> String {
    let s_day = start.day();
    let e_day = end.day();
    let s_month = month_short(lang, start.month());
    let e_month = month_short(lang, end.month());
    let s_year = start.year();
    let e_year = end.year();
    match lang {
        Lang::En => {
            if s_year == e_year {
                if start.month() == end.month() {
                    format!("{s_month} {s_day} – {e_day}, {e_year}")
                } else {
                    format!("{s_month} {s_day} – {e_month} {e_day}, {e_year}")
                }
            } else {
                format!("{s_month} {s_day}, {s_year} – {e_month} {e_day}, {e_year}")
            }
        }
        Lang::PtBr | Lang::Es => {
            if s_year == e_year {
                if start.month() == end.month() {
                    format!("{s_day} – {e_day} {e_month} {e_year}")
                } else {
                    format!("{s_day} {s_month} – {e_day} {e_month} {e_year}")
                }
            } else {
                format!("{s_day} {s_month} {s_year} – {e_day} {e_month} {e_year}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, Weekday};

    #[test]
    fn weekday_month_parity_all_langs() {
        let days = [
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ];
        for lang in Lang::all() {
            for d in days {
                let s = weekday_short(lang, d);
                assert!(!s.is_empty(), "{:?} {:?}", lang, d);
            }
            for m in 1..=12 {
                let s = month_short(lang, m);
                assert!(!s.is_empty() && s != "---", "{:?} {}", lang, m);
            }
        }
    }

    #[test]
    fn format_weekday_day_month_examples() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap(); // Saturday? 2026-12-05 is a Saturday
        // The user examples: en: Fri, Dec 5; pt-BR: sex, 5 dez; es: vie, 5 dic
        let fri = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        assert_eq!(weekday_short(Lang::En, Weekday::Fri), "Fri");
        assert_eq!(weekday_short(Lang::PtBr, Weekday::Fri), "sex");
        assert_eq!(weekday_short(Lang::Es, Weekday::Fri), "vie");
        assert_eq!(format_weekday_day_month(Lang::En, fri), "Fri, Dec 4");
        // user-given examples (Dec 5)
        let dec5 = NaiveDate::from_ymd_opt(2025, 12, 5).unwrap();
        assert_eq!(format_weekday_day_month(Lang::En, dec5), "Fri, Dec 5");
        assert_eq!(format_weekday_day_month(Lang::PtBr, dec5), "sex, 5 dez");
        assert_eq!(format_weekday_day_month(Lang::Es, dec5), "vie, 5 dic");
        // ensure Saturday also localizes
        let sat = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        assert_eq!(format_weekday_day_month(Lang::PtBr, sat), "sáb, 5 dez");
        let _ = d;
    }

    #[test]
    fn format_week_range_localized() {
        let start = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        assert_eq!(
            format_week_range(Lang::PtBr, start, end),
            "30 nov – 6 dez 2026"
        );
        assert_eq!(
            format_week_range(Lang::Es, start, end),
            "30 nov – 6 dic 2026"
        );
        let en = format_week_range(Lang::En, start, end);
        assert!(en.contains("Nov") && en.contains("Dec") && en.contains("2026"));
        assert!(!en.contains("2026-"));
    }
}
