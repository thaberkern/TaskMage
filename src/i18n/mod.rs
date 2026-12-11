use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    En,
    De,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LanguageChoice {
    #[default]
    Auto,
    De,
    En,
}

impl LanguageChoice {
    pub fn resolve(&self) -> Language {
        match self {
            Self::Auto => detect_system_language(),
            Self::De => Language::De,
            Self::En => Language::En,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Auto => "Auto (System)",
            Self::De => "Deutsch",
            Self::En => "English",
        }
    }

    pub fn all() -> &'static [LanguageChoice] {
        &[LanguageChoice::Auto, LanguageChoice::De, LanguageChoice::En]
    }
}

pub fn detect_system_language() -> Language {
    if let Some(locale) = sys_locale::get_locale() {
        let lower = locale.to_lowercase();
        if lower.starts_with("de") {
            return Language::De;
        }
    }

    if let Ok(lang) = std::env::var("LANG").or_else(|_| std::env::var("LC_ALL")) {
        let lower = lang.to_lowercase();
        if lower.starts_with("de") {
            return Language::De;
        }
    }

    Language::En
}

pub struct Messages {
    pub lang: Language,
}

impl Messages {
    pub fn new(lang: Language) -> Self {
        Self { lang }
    }

    // Onboarding
    pub fn onboarding_title(&self) -> &'static str {
        match self.lang {
            Language::De => "— Ersteinrichtung ",
            Language::En => "— Initial Setup ",
        }
    }

    pub fn onboarding_desc_1(&self) -> &'static str {
        match self.lang {
            Language::De => "Keine Aufgaben-Datei (.taskmage.toml) im Verzeichnis gefunden.",
            Language::En => "No task file (.taskmage.toml) found in directory.",
        }
    }

    pub fn onboarding_desc_2(&self) -> &'static str {
        match self.lang {
            Language::De => "Gib den Namen oder Pfad für deine Markdown-Aufgabendatei an:",
            Language::En => "Specify the name or path for your Markdown task file:",
        }
    }

    pub fn onboarding_input_title(&self) -> &'static str {
        match self.lang {
            Language::De => " Speicherort & Dateiname ",
            Language::En => " Storage Location & Filename ",
        }
    }

    pub fn onboarding_btn_save(&self) -> &'static str {
        match self.lang {
            Language::De => " [ Erstellen & Starten ] ",
            Language::En => " [ Create & Launch ] ",
        }
    }

    pub fn onboarding_btn_cancel(&self) -> &'static str {
        match self.lang {
            Language::De => " [ Abbrechen ] ",
            Language::En => " [ Cancel ] ",
        }
    }

    pub fn onboarding_err_empty(&self) -> &'static str {
        match self.lang {
            Language::De => "Bitte gib einen Dateinamen an!",
            Language::En => "Please enter a filename!",
        }
    }

    // Header & Tabs
    pub fn tab_list(&self) -> &'static str {
        match self.lang {
            Language::De => "[ 1: Liste ]",
            Language::En => "[ 1: List ]",
        }
    }

    pub fn tab_kanban(&self) -> &'static str {
        match self.lang {
            Language::De => "[ 2: Kanban ]",
            Language::En => "[ 2: Kanban ]",
        }
    }

    pub fn header_no_file(&self) -> &'static str {
        match self.lang {
            Language::De => "Keine Datei",
            Language::En => "No file",
        }
    }

    // Main / List view
    pub fn pane_tasks(&self) -> &'static str {
        match self.lang {
            Language::De => "Aufgaben",
            Language::En => "Tasks",
        }
    }

    pub fn pane_details(&self) -> &'static str {
        match self.lang {
            Language::De => " Details ",
            Language::En => " Details ",
        }
    }

    pub fn details_empty_title(&self) -> &'static str {
        match self.lang {
            Language::De => "Keine Aufgabe ausgewählt.",
            Language::En => "No task selected.",
        }
    }

    pub fn details_empty_hint(&self) -> &'static str {
        match self.lang {
            Language::De => "Drücke [a] um eine neue Aufgabe anzulegen.",
            Language::En => "Press [a] to create a new task.",
        }
    }

    pub fn label_title(&self) -> &'static str {
        match self.lang {
            Language::De => "Titel:      ",
            Language::En => "Title:      ",
        }
    }

    pub fn label_status(&self) -> &'static str {
        match self.lang {
            Language::De => "Status:     ",
            Language::En => "Status:     ",
        }
    }

    pub fn label_priority(&self) -> &'static str {
        match self.lang {
            Language::De => "Priorität:  ",
            Language::En => "Priority:   ",
        }
    }

    pub fn label_due_date(&self) -> &'static str {
        match self.lang {
            Language::De => "Fälligkeit: ",
            Language::En => "Due Date:   ",
        }
    }

    pub fn label_tags(&self) -> &'static str {
        match self.lang {
            Language::De => "Tags:       ",
            Language::En => "Tags:       ",
        }
    }

    pub fn label_section(&self) -> &'static str {
        match self.lang {
            Language::De => "Abschnitt:  ",
            Language::En => "Section:    ",
        }
    }

    pub fn label_id(&self) -> &'static str {
        "ID:         "
    }

    pub fn label_notes(&self) -> &'static str {
        match self.lang {
            Language::De => "Notizen & Beschreibung:",
            Language::En => "Notes & Description:",
        }
    }

    pub fn label_no_notes(&self) -> &'static str {
        match self.lang {
            Language::De => "(keine Notizen vorhanden)",
            Language::En => "(no notes provided)",
        }
    }

    pub fn footer_shortcuts_list(&self) -> &'static str {
        match self.lang {
            Language::De => {
                "[a] Neu  [e] Edit  [d/Entf] Löschen  [D] Erledigte löschen  [x] Filter  [r] Neu laden  [Space] Abhaken  [s] Status  [c] Settings  [q] Beenden"
            }
            Language::En => {
                "[a] Add  [e] Edit  [d/Del] Delete  [D] Purge done  [x] Filter  [r] Reload  [Space] Check  [s] Status  [c] Settings  [q] Quit"
            }
        }
    }

    pub fn footer_shortcuts_kanban(&self) -> &'static str {
        match self.lang {
            Language::De => {
                "[1: Liste] [2: Kanban] | [←/→] Spalte  [↑/↓] Karte  [H/L] Verschieben  [x] Filter  [r] Neu laden  [D] Erledigte löschen  [c] Settings"
            }
            Language::En => {
                "[1: List] [2: Kanban] | [←/→] Column  [↑/↓] Card  [H/L] Shift  [x] Filter  [r] Reload  [D] Purge done  [c] Settings"
            }
        }
    }

    pub fn kanban_empty(&self) -> &'static str {
        match self.lang {
            Language::De => "Keine Status-Pipeline konfiguriert.",
            Language::En => "No status pipeline configured.",
        }
    }

    // Settings
    pub fn settings_header(&self) -> &'static str {
        match self.lang {
            Language::De => "Einstellungen (.taskmage.toml)",
            Language::En => "Settings (.taskmage.toml)",
        }
    }

    pub fn settings_layout_title(&self) -> &'static str {
        match self.lang {
            Language::De => " 📐 Ansichts-Layout ",
            Language::En => " 📐 View Layout ",
        }
    }

    pub fn settings_layout_label(&self) -> &'static str {
        match self.lang {
            Language::De => " Ausrichtung der Aufgaben & Details:  ",
            Language::En => " Task & Detail Pane Orientation:     ",
        }
    }

    pub fn settings_layout_horiz(&self) -> &'static str {
        match self.lang {
            Language::De => " [ 1: Nebeneinander (Horizontal) ] ",
            Language::En => " [ 1: Side-by-Side (Horizontal) ] ",
        }
    }

    pub fn settings_layout_vert(&self) -> &'static str {
        match self.lang {
            Language::De => " [ 2: Untereinander (Vertikal) ] ",
            Language::En => " [ 2: Stacked (Vertical) ] ",
        }
    }

    pub fn settings_layout_hint(&self) -> &'static str {
        match self.lang {
            Language::De => "  (Umschalten mit [Space/1/2])",
            Language::En => "  (Toggle with [Space/1/2])",
        }
    }

    pub fn settings_theme_title(&self) -> &'static str {
        match self.lang {
            Language::De => " 🎨 Farbschema (Theme) ",
            Language::En => " 🎨 Color Theme ",
        }
    }

    pub fn settings_theme_label(&self) -> &'static str {
        match self.lang {
            Language::De => " Erscheinungsbild:                  ",
            Language::En => " Appearance Theme:                  ",
        }
    }

    pub fn settings_theme_dark(&self) -> &'static str {
        match self.lang {
            Language::De => " [ 1: Dunkel (Dark) ] ",
            Language::En => " [ 1: Dark Mode ] ",
        }
    }

    pub fn settings_theme_light(&self) -> &'static str {
        match self.lang {
            Language::De => " [ 2: Hell (Light) ] ",
            Language::En => " [ 2: Light Mode ] ",
        }
    }

    pub fn settings_theme_variant_label(&self) -> &'static str {
        match self.lang {
            Language::De => " Farbpalette:                       ",
            Language::En => " Color Palette:                     ",
        }
    }

    pub fn settings_hide_completed_title(&self) -> &'static str {
        match self.lang {
            Language::De => " 👁️ Erledigte Aufgaben ",
            Language::En => " 👁️ Completed Tasks Visibility ",
        }
    }

    pub fn settings_hide_completed_label(&self) -> &'static str {
        match self.lang {
            Language::De => " Filterung:                         ",
            Language::En => " Visibility Filter:                 ",
        }
    }

    pub fn settings_hide_completed_show(&self) -> &'static str {
        match self.lang {
            Language::De => " [ 1: Alle anzeigen (Show All) ] ",
            Language::En => " [ 1: Show All ] ",
        }
    }

    pub fn settings_hide_completed_hide(&self) -> &'static str {
        match self.lang {
            Language::De => " [ 2: Erledigte ausblenden (Hide Done) ] ",
            Language::En => " [ 2: Hide Completed ] ",
        }
    }

    pub fn settings_lang_title(&self) -> &'static str {
        match self.lang {
            Language::De => " 🌐 Sprache (Language) ",
            Language::En => " 🌐 Language (Sprache) ",
        }
    }

    pub fn settings_lang_label(&self) -> &'static str {
        match self.lang {
            Language::De => " Benutzeroberfläche:                 ",
            Language::En => " User Interface Language:           ",
        }
    }

    pub fn settings_server_title(&self) -> &'static str {
        match self.lang {
            Language::De => " 🌐 Lokaler Webserver (Web UI) ",
            Language::En => " 🌐 Local Web Server (Web UI) ",
        }
    }

    pub fn settings_server_label(&self) -> &'static str {
        match self.lang {
            Language::De => " Webserver Status:                 ",
            Language::En => " Web Server Status:                ",
        }
    }

    pub fn settings_server_disabled(&self) -> &'static str {
        match self.lang {
            Language::De => " [ 1: Aus (Disabled) ] ",
            Language::En => " [ 1: Disabled (Off) ] ",
        }
    }

    pub fn settings_server_enabled(&self) -> &'static str {
        match self.lang {
            Language::De => " [ 2: Ein (Enabled) ] ",
            Language::En => " [ 2: Enabled (On) ] ",
        }
    }

    pub fn settings_server_port_label(&self) -> &'static str {
        match self.lang {
            Language::De => " Port (Standard 1337):              ",
            Language::En => " Port (Default 1337):              ",
        }
    }

    pub fn settings_server_port_btn(&self, port: u16) -> String {
        match self.lang {
            Language::De => format!(" [ Port: {port} ] (ändern mit [p]) "),
            Language::En => format!(" [ Port: {port} ] (change with [p]) "),
        }
    }

    pub fn settings_dialog_port_title(&self) -> &'static str {
        match self.lang {
            Language::De => " Webserver-Port konfigurieren ",
            Language::En => " Configure Web Server Port ",
        }
    }

    pub fn settings_err_port_invalid(&self) -> &'static str {
        match self.lang {
            Language::De => "Port muss eine Zahl zwischen 1 und 65535 sein!",
            Language::En => "Port must be a number between 1 and 65535!",
        }
    }

    pub fn settings_pipeline_title(&self) -> &'static str {
        match self.lang {
            Language::De => " Status-Pipeline (Reihenfolge des Workflows) ",
            Language::En => " Status Pipeline (Workflow Sequence) ",
        }
    }

    pub fn settings_completed_badge(&self) -> &'static str {
        match self.lang {
            Language::De => "[✓ Abschluss-Status]",
            Language::En => "[✓ Completed Status]",
        }
    }

    pub fn settings_help_title(&self) -> &'static str {
        match self.lang {
            Language::De => " Aktionen & Anleitung ",
            Language::En => " Actions & Guide ",
        }
    }

    pub fn settings_btn_save(&self) -> &'static str {
        match self.lang {
            Language::De => " [ Speichern & Übernehmen ] ",
            Language::En => " [ Save & Apply ] ",
        }
    }

    pub fn settings_btn_back(&self) -> &'static str {
        match self.lang {
            Language::De => " [ Zurück / Abbrechen ] ",
            Language::En => " [ Back / Cancel ] ",
        }
    }

    pub fn settings_dialog_add_title(&self) -> &'static str {
        match self.lang {
            Language::De => " Neuer Status ",
            Language::En => " New Status ",
        }
    }

    pub fn settings_dialog_edit_title(&self) -> &'static str {
        match self.lang {
            Language::De => " Status umbenennen ",
            Language::En => " Rename Status ",
        }
    }

    pub fn settings_err_min_statuses(&self) -> &'static str {
        match self.lang {
            Language::De => "Mindestens 2 Status-Werte müssen erhalten bleiben!",
            Language::En => "At least 2 status values must be preserved!",
        }
    }

    pub fn settings_err_empty(&self) -> &'static str {
        match self.lang {
            Language::De => "Name darf nicht leer sein!",
            Language::En => "Name cannot be empty!",
        }
    }

    pub fn settings_err_exists(&self) -> &'static str {
        match self.lang {
            Language::De => "Status existiert bereits!",
            Language::En => "Status already exists!",
        }
    }

    // Task Modal
    pub fn modal_add_title(&self) -> &'static str {
        match self.lang {
            Language::De => " ➕ Neue Aufgabe erstellen ",
            Language::En => " ➕ Create New Task ",
        }
    }

    pub fn modal_edit_title(&self) -> &'static str {
        match self.lang {
            Language::De => " ✏️ Aufgabe bearbeiten ",
            Language::En => " ✏️ Edit Task ",
        }
    }

    pub fn field_title(&self) -> &'static str {
        match self.lang {
            Language::De => "Titel (erforderlich)",
            Language::En => "Title (required)",
        }
    }

    pub fn field_due_date(&self) -> &'static str {
        match self.lang {
            Language::De => "Fälligkeit (YYYY-MM-DD, optional)",
            Language::En => "Due Date (YYYY-MM-DD, optional)",
        }
    }

    pub fn field_tags(&self) -> &'static str {
        match self.lang {
            Language::De => "Tags (z.B. #backend #bug)",
            Language::En => "Tags (e.g. #backend #bug)",
        }
    }

    pub fn field_status(&self) -> &'static str {
        match self.lang {
            Language::De => " Status (Auswahl mit [←/→/Space]) ",
            Language::En => " Status (Select with [←/→/Space]) ",
        }
    }

    pub fn field_priority(&self) -> &'static str {
        match self.lang {
            Language::De => " Priorität (Auswahl mit [←/→/Space]) ",
            Language::En => " Priority (Select with [←/→/Space]) ",
        }
    }

    pub fn field_section(&self) -> &'static str {
        match self.lang {
            Language::De => "Abschnitt / Sektion (optional)",
            Language::En => "Section / Heading (optional)",
        }
    }

    pub fn field_notes(&self) -> &'static str {
        match self.lang {
            Language::De => "Notizen / Beschreibung",
            Language::En => "Notes / Description",
        }
    }

    pub fn modal_err_title_empty(&self) -> &'static str {
        match self.lang {
            Language::De => "Bitte gib einen Titel an!",
            Language::En => "Please enter a title!",
        }
    }

    pub fn btn_save(&self) -> &'static str {
        match self.lang {
            Language::De => " [ Speichern ] ",
            Language::En => " [ Save ] ",
        }
    }

    pub fn btn_cancel(&self) -> &'static str {
        match self.lang {
            Language::De => " [ Abbrechen ] ",
            Language::En => " [ Cancel ] ",
        }
    }

    // Confirm Delete
    pub fn confirm_del_title(&self) -> &'static str {
        match self.lang {
            Language::De => " 🗑️ Aufgabe löschen ",
            Language::En => " 🗑️ Delete Task ",
        }
    }

    pub fn confirm_del_prompt(&self) -> &'static str {
        match self.lang {
            Language::De => "Möchtest du diese Aufgabe wirklich löschen?",
            Language::En => "Do you really want to delete this task?",
        }
    }

    pub fn confirm_btn_delete(&self) -> &'static str {
        match self.lang {
            Language::De => " [ Löschen ] ",
            Language::En => " [ Delete ] ",
        }
    }

    pub fn confirm_purge_title(&self) -> &'static str {
        match self.lang {
            Language::De => " 🗑️ Erledigte Aufgaben löschen ",
            Language::En => " 🗑️ Purge Completed Tasks ",
        }
    }

    pub fn confirm_purge_prompt(&self) -> &'static str {
        match self.lang {
            Language::De => "Möchtest du alle erledigten Aufgaben wirklich unwiderruflich löschen?",
            Language::En => "Do you really want to permanently delete all completed tasks?",
        }
    }

    pub fn confirm_purge_count(&self, count: usize) -> String {
        match self.lang {
            Language::De => format!("Insgesamt {count} erledigte Aufgabe(n) werden gelöscht"),
            Language::En => format!("Total of {count} completed task(s) will be deleted"),
        }
    }

    // Notifications
    pub fn msg_loaded(&self) -> &'static str {
        match self.lang {
            Language::De => "Aufgaben geladen.",
            Language::En => "Tasks loaded.",
        }
    }

    pub fn msg_initialized(&self) -> &'static str {
        match self.lang {
            Language::De => "Datei initialisiert und geladen.",
            Language::En => "File initialized and loaded.",
        }
    }

    pub fn msg_task_toggled(&self) -> &'static str {
        match self.lang {
            Language::De => "Task-Status umgeschaltet.",
            Language::En => "Task status toggled.",
        }
    }

    pub fn msg_status_changed(&self, new_status: &str) -> String {
        match self.lang {
            Language::De => format!("Status geändert auf: {new_status}"),
            Language::En => format!("Status changed to: {new_status}"),
        }
    }

    pub fn msg_task_updated(&self) -> &'static str {
        match self.lang {
            Language::De => "Aufgabe aktualisiert.",
            Language::En => "Task updated.",
        }
    }

    pub fn msg_task_created(&self) -> &'static str {
        match self.lang {
            Language::De => "Neue Aufgabe erstellt.",
            Language::En => "New task created.",
        }
    }

    pub fn msg_task_deleted(&self) -> &'static str {
        match self.lang {
            Language::De => "Aufgabe gelöscht.",
            Language::En => "Task deleted.",
        }
    }

    pub fn msg_task_shifted(&self, new_status: &str) -> String {
        match self.lang {
            Language::De => format!("Aufgabe verschoben nach '{new_status}'."),
            Language::En => format!("Task moved to '{new_status}'."),
        }
    }

    pub fn msg_settings_saved(&self) -> &'static str {
        match self.lang {
            Language::De => "Einstellungen gespeichert.",
            Language::En => "Settings saved.",
        }
    }

    pub fn msg_completed_purged(&self, count: usize) -> String {
        match self.lang {
            Language::De => format!("{count} erledigte Aufgabe(n) gelöscht."),
            Language::En => format!("{count} completed task(s) purged."),
        }
    }

    pub fn msg_no_completed_to_purge(&self) -> &'static str {
        match self.lang {
            Language::De => "Keine erledigten Aufgaben zum Löschen vorhanden.",
            Language::En => "No completed tasks to purge.",
        }
    }

    pub fn msg_hide_completed_toggled(&self, hidden: bool) -> &'static str {
        match (self.lang, hidden) {
            (Language::De, true) => "Erledigte Aufgaben ausgeblendet.",
            (Language::De, false) => "Alle Aufgaben werden angezeigt.",
            (Language::En, true) => "Completed tasks hidden.",
            (Language::En, false) => "All tasks shown.",
        }
    }

    pub fn msg_external_reload(&self) -> &'static str {
        match self.lang {
            Language::De => "⚡ Aufgaben extern aktualisiert.",
            Language::En => "⚡ Tasks updated externally.",
        }
    }

    pub fn msg_manual_reload(&self) -> &'static str {
        match self.lang {
            Language::De => "Aufgaben neu von Datei geladen.",
            Language::En => "Tasks reloaded from file.",
        }
    }

    pub fn msg_server_status(&self, enabled: bool, port: u16) -> String {
        match (self.lang, enabled) {
            (Language::De, true) => format!("🌐 Webserver aktiviert auf Port {port}."),
            (Language::De, false) => "🌐 Webserver deaktiviert.".to_string(),
            (Language::En, true) => format!("🌐 Web server enabled on port {port}."),
            (Language::En, false) => "🌐 Web server disabled.".to_string(),
        }
    }
}
