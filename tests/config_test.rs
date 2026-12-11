use std::fs;
use taskmage::config::{
    CONFIG_FILE_NAME, Config, DEFAULT_TASKS_FILE, PathResolution, init_tasks_file,
    resolve_tasks_path,
};
use tempfile::tempdir;

#[test]
fn test_default_config() {
    let config = Config::default();
    assert_eq!(config.tasks_file, DEFAULT_TASKS_FILE);
}

#[test]
fn test_save_and_load_config() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path();

    assert!(!Config::exists_in_dir(dir_path));
    assert_eq!(Config::load_from_dir(dir_path).unwrap(), None);

    let config = Config::new("my_todo.md");
    config.save_to_dir(dir_path).unwrap();

    assert!(Config::exists_in_dir(dir_path));
    let loaded = Config::load_from_dir(dir_path)
        .unwrap()
        .expect("config not found");
    assert_eq!(loaded.tasks_file, "my_todo.md");

    let file_content = fs::read_to_string(dir_path.join(CONFIG_FILE_NAME)).unwrap();
    assert!(file_content.contains("tasks_file = \"my_todo.md\""));
}

#[test]
fn test_init_tasks_file() {
    let dir = tempdir().unwrap();
    let task_path = dir.path().join("subfolder").join("TASKS.md");

    // First initialization should create directory, write template, return true
    let created = init_tasks_file(&task_path).unwrap();
    assert!(created);
    assert!(task_path.is_file());

    let content = fs::read_to_string(&task_path).unwrap();
    assert!(content.contains("# Aufgaben") || content.contains("# Tasks"));
    assert!(content.contains("<!-- id: t-welcome -->"));

    // Second initialization should not overwrite, return false
    let created_again = init_tasks_file(&task_path).unwrap();
    assert!(!created_again);

    // Verify language-specific initialization explicitly
    let de_path = dir.path().join("DE_TASKS.md");
    taskmage::config::init_tasks_file_with_lang(&de_path, taskmage::i18n::Language::De).unwrap();
    let de_content = fs::read_to_string(&de_path).unwrap();
    assert!(de_content.contains("# Aufgaben"));

    let en_path = dir.path().join("EN_TASKS.md");
    taskmage::config::init_tasks_file_with_lang(&en_path, taskmage::i18n::Language::En).unwrap();
    let en_content = fs::read_to_string(&en_path).unwrap();
    assert!(en_content.contains("# Tasks"));
}

#[test]
fn test_resolve_tasks_path() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path();

    // 1. Without config or CLI: needs onboarding
    let res = resolve_tasks_path(None, dir_path).unwrap();
    assert_eq!(res, PathResolution::NeedsOnboarding);

    // 2. With CLI flag: overrides everything
    let res_cli = resolve_tasks_path(Some("custom.md"), dir_path).unwrap();
    assert_eq!(
        res_cli,
        PathResolution::Resolved(dir_path.join("custom.md"))
    );

    // 3. With config in directory: resolved from config
    let config = Config::new("configured_tasks.md");
    config.save_to_dir(dir_path).unwrap();

    let res_cfg = resolve_tasks_path(None, dir_path).unwrap();
    assert_eq!(
        res_cfg,
        PathResolution::Resolved(dir_path.join("configured_tasks.md"))
    );

    // 4. CLI flag still takes priority over existing config
    let res_cli_override = resolve_tasks_path(Some("override.md"), dir_path).unwrap();
    assert_eq!(
        res_cli_override,
        PathResolution::Resolved(dir_path.join("override.md"))
    );
}

#[test]
fn test_config_layout_serialization() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path();

    let config = Config::new("tasks.md").with_layout(taskmage::config::ListLayout::Vertical);
    config.save_to_dir(dir_path).unwrap();

    let loaded = Config::load_from_dir(dir_path).unwrap().unwrap();
    assert_eq!(loaded.layout, taskmage::config::ListLayout::Vertical);
}

#[test]
fn test_i18n_language_choice_and_templates() {
    use taskmage::config::{
        default_completed_status_for_lang, default_statuses_for_lang, starter_template_for_lang,
    };
    use taskmage::i18n::{Language, LanguageChoice};

    assert_eq!(LanguageChoice::De.resolve(), Language::De);
    assert_eq!(LanguageChoice::En.resolve(), Language::En);

    let tmpl_de = starter_template_for_lang(Language::De);
    assert!(tmpl_de.contains("# Aufgaben"));
    assert!(tmpl_de.contains("Erste Aufgabe"));

    let tmpl_en = starter_template_for_lang(Language::En);
    assert!(tmpl_en.contains("# Tasks"));
    assert!(tmpl_en.contains("Try out your first task"));

    let statuses_en = default_statuses_for_lang(Language::En);
    assert!(statuses_en.contains(&"In Progress".to_string()));
    assert_eq!(default_completed_status_for_lang(Language::En), "Done");

    let dir = tempdir().unwrap();
    let dir_path = dir.path();

    let config = Config::new("tasks.md").with_language(LanguageChoice::En);
    config.save_to_dir(dir_path).unwrap();

    let loaded = Config::load_from_dir(dir_path).unwrap().unwrap();
    assert_eq!(loaded.language, LanguageChoice::En);
}

#[test]
fn test_config_theme_and_hide_completed_serialization() {
    use taskmage::ui::theme::{DarkTheme, LightTheme, ThemeMode};

    let dir = tempdir().unwrap();
    let dir_path = dir.path();

    let config = Config::new("tasks.md")
        .with_theme(ThemeMode::Dark)
        .with_dark_theme(DarkTheme::TokyoNight)
        .with_light_theme(LightTheme::CatppuccinLatte)
        .with_hide_completed(true);
    config.save_to_dir(dir_path).unwrap();

    let loaded = Config::load_from_dir(dir_path).unwrap().unwrap();
    assert_eq!(loaded.theme, ThemeMode::Dark);
    assert_eq!(loaded.dark_theme, DarkTheme::TokyoNight);
    assert_eq!(loaded.light_theme, LightTheme::CatppuccinLatte);
    assert!(loaded.hide_completed);
    assert_eq!(loaded.active_theme().name, "Tokyo Night");
}

#[test]
fn test_config_server_serialization() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path();

    let config = Config::new("tasks.md").with_server(true, 8080);
    config.save_to_dir(dir_path).unwrap();

    let loaded = Config::load_from_dir(dir_path).unwrap().unwrap();
    assert!(loaded.server_enabled);
    assert_eq!(loaded.server_port, 8080);
}
