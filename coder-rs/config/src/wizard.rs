//! UI-agnostic core for the configuration wizard (`config-start` / `/config`).
//!
//! This module owns the *logic* of the wizard — turning the values gathered by
//! a front-end (CLI prompts or TUI screens) into edits applied to the user
//! `config.toml`, **without** clobbering the rest of the file. It reuses the
//! same `toml_edit` read-modify-write pattern as [`crate::marketplace_edit`] so
//! comments and unrelated tables are preserved.
//!
//! It also fixes a historical mistake where `model` / `model_provider` were
//! written *under* `[tui.model_availability_nux]` (and therefore ignored) — see
//! [`migrate_misplaced_model_keys`].

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;
use toml_edit::ArrayOfTables;
use toml_edit::DocumentMut;
use toml_edit::Item as TomlItem;
use toml_edit::Table as TomlTable;
use toml_edit::value;

use coder_protocol::config_types::SandboxMode;
use coder_protocol::config_types::TrustLevel;
use coder_protocol::protocol::AskForApproval;

use crate::CONFIG_TOML_FILE;
use crate::loader::project_trust_key;

/// A model provider as entered in the wizard, mirroring the configurable subset
/// of [`coder_model_provider_info::ModelProviderInfo`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderDraft {
    /// Key under `[model_providers.<id>]`.
    pub id: String,
    /// Human-readable provider name.
    pub name: String,
    /// OpenAI-compatible base URL.
    pub base_url: String,
    /// Environment variable holding the API key (e.g. `AILIANCE_CODER_API_KEY`).
    pub env_key: Option<String>,
    /// Wire protocol: `"responses"` (default) or `"chat"`.
    pub wire_api: Option<String>,
}

/// Per-project settings written under `[projects."<path>"]` (and a few roots).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProjectSettingsDraft {
    pub trust_level: Option<TrustLevel>,
    pub sandbox_mode: Option<SandboxMode>,
    pub approval_policy: Option<AskForApproval>,
}

/// One skill activation choice destined for `[[skills.config]]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillSelection {
    /// Path-based selector (`SKILL.md` path) — mutually exclusive with `name`.
    pub path: Option<String>,
    /// Name-based selector.
    pub name: Option<String>,
    pub enabled: bool,
}

/// Everything the wizard collected, applied in a single atomic rewrite.
#[derive(Debug, Clone, Default)]
pub struct WizardOutcome {
    /// `[model_providers.<id>]` to upsert.
    pub provider: Option<ProviderDraft>,
    /// Root `model_provider` (active provider id).
    pub model_provider: Option<String>,
    /// Root `model` (default model).
    pub model: Option<String>,
    /// Project path whose settings should be written (uses [`project_trust_key`]).
    pub project_path: Option<std::path::PathBuf>,
    /// Settings for `project_path`.
    pub project: ProjectSettingsDraft,
    /// Skill activations to upsert into `[[skills.config]]`.
    pub skills: Vec<SkillSelection>,
    /// Run the misplaced-key migration as part of this write.
    pub migrate: bool,
}

/// Applies the full [`WizardOutcome`] to `<coder_home>/config.toml`.
///
/// Reads the existing document (or starts a fresh one), applies every requested
/// edit, then writes once. Unrelated keys, tables and comments are preserved.
///
/// # Errors
/// Returns an [`std::io::Error`] if the config file exists but cannot be parsed,
/// or if the directory/file cannot be written.
pub fn apply(coder_home: &Path, outcome: &WizardOutcome) -> std::io::Result<()> {
    let config_path = coder_home.join(CONFIG_TOML_FILE);
    let mut doc = read_or_create_document(&config_path)?;

    if outcome.migrate {
        migrate_misplaced_model_keys(&mut doc);
    }
    if let Some(provider) = &outcome.provider {
        upsert_provider(&mut doc, provider);
    }
    if let Some(model_provider) = &outcome.model_provider {
        doc.as_table_mut().insert("model_provider", value(model_provider));
    }
    if let Some(model) = &outcome.model {
        doc.as_table_mut().insert("model", value(model));
    }
    if let Some(project_path) = &outcome.project_path {
        set_project_settings(&mut doc, project_path, &outcome.project);
    }
    if !outcome.skills.is_empty() {
        upsert_skills(&mut doc, &outcome.skills);
    }

    fs::create_dir_all(coder_home)?;
    fs::write(config_path, doc.to_string())
}

/// One-shot migration helper: move `model` / `model_provider` accidentally
/// nested under `[tui.model_availability_nux]` back to the document root.
///
/// # Errors
/// Same as [`apply`] (parse / write failures).
pub fn migrate_user_config(coder_home: &Path) -> std::io::Result<bool> {
    let config_path = coder_home.join(CONFIG_TOML_FILE);
    let mut doc = read_or_create_document(&config_path)?;
    if !migrate_misplaced_model_keys(&mut doc) {
        return Ok(false);
    }
    fs::create_dir_all(coder_home)?;
    fs::write(config_path, doc.to_string())?;
    Ok(true)
}

fn read_or_create_document(config_path: &Path) -> std::io::Result<DocumentMut> {
    match fs::read_to_string(config_path) {
        Ok(raw) => raw
            .parse::<DocumentMut>()
            .map_err(|err| std::io::Error::new(ErrorKind::InvalidData, err)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(DocumentMut::new()),
        Err(err) => Err(err),
    }
}

/// Moves misplaced `model` / `model_provider` keys from
/// `[tui.model_availability_nux]` to the root. Returns `true` if anything moved.
///
/// Existing root keys are never overwritten; the nested copies are removed
/// regardless so the stray keys stop shadowing the real ones.
fn migrate_misplaced_model_keys(doc: &mut DocumentMut) -> bool {
    // Phase 1: pull the stray keys out of the nested table, capturing their
    // string values. Scoped so the mutable borrow of `nux` ends here.
    let mut removed: Vec<(&'static str, Option<String>)> = Vec::new();
    if let Some(nux) = doc
        .get_mut("tui")
        .and_then(TomlItem::as_table_mut)
        .and_then(|tui| tui.get_mut("model_availability_nux"))
        .and_then(TomlItem::as_table_mut)
    {
        for key in ["model", "model_provider"] {
            if let Some(item) = nux.remove(key) {
                removed.push((key, item.as_str().map(str::to_string)));
            }
        }
    }
    if removed.is_empty() {
        return false;
    }

    // Phase 2: promote to root, never overwriting an existing root value.
    for (key, val) in removed {
        if !doc_root_has(doc, key)
            && let Some(v) = val
        {
            doc.as_table_mut().insert(key, value(v));
        }
    }
    true
}

fn doc_root_has(doc: &DocumentMut, key: &str) -> bool {
    doc.as_table().get(key).is_some_and(|item| !item.is_none())
}

fn upsert_provider(doc: &mut DocumentMut, provider: &ProviderDraft) {
    let Some(providers) = get_or_create_table(doc.as_table_mut(), "model_providers") else {
        return;
    };
    let mut entry = TomlTable::new();
    entry.set_implicit(false);
    entry["name"] = value(provider.name.clone());
    entry["base_url"] = value(provider.base_url.clone());
    if let Some(env_key) = &provider.env_key {
        entry["env_key"] = value(env_key.clone());
    }
    if let Some(wire_api) = &provider.wire_api {
        entry["wire_api"] = value(wire_api.clone());
    }
    providers.insert(&provider.id, TomlItem::Table(entry));
}

fn set_project_settings(doc: &mut DocumentMut, project_path: &Path, draft: &ProjectSettingsDraft) {
    if let Some(trust) = &draft.trust_level
        && let Some(item) = enum_to_item(trust)
    {
        let key = project_trust_key(project_path);
        if let Some(projects) = get_or_create_table(doc.as_table_mut(), "projects")
            && let Some(entry) = get_or_create_table(projects, &key)
        {
            entry["trust_level"] = item;
        }
    }
    if let Some(sandbox) = &draft.sandbox_mode
        && let Some(item) = enum_to_item(sandbox)
    {
        doc.as_table_mut().insert("sandbox_mode", item);
    }
    if let Some(approval) = &draft.approval_policy
        && let Some(item) = enum_to_item(approval)
    {
        doc.as_table_mut().insert("approval_policy", item);
    }
}

/// Upserts skill activation entries into `[[skills.config]]`, matched by
/// `path` (preferred) or `name`.
fn upsert_skills(doc: &mut DocumentMut, skills: &[SkillSelection]) {
    let Some(skills_table) = get_or_create_table(doc.as_table_mut(), "skills") else {
        return;
    };
    if !skills_table
        .get("config")
        .is_some_and(TomlItem::is_array_of_tables)
    {
        skills_table.insert("config", TomlItem::ArrayOfTables(ArrayOfTables::new()));
    }
    let Some(config) = skills_table
        .get_mut("config")
        .and_then(TomlItem::as_array_of_tables_mut)
    else {
        return;
    };

    for selection in skills {
        if let Some(existing) = config.iter_mut().find(|t| skill_matches(t, selection)) {
            existing["enabled"] = value(selection.enabled);
            continue;
        }
        let mut entry = TomlTable::new();
        if let Some(path) = &selection.path {
            entry["path"] = value(path.clone());
        }
        if let Some(name) = &selection.name {
            entry["name"] = value(name.clone());
        }
        entry["enabled"] = value(selection.enabled);
        config.push(entry);
    }
}

fn skill_matches(table: &TomlTable, selection: &SkillSelection) -> bool {
    let same = |key: &str, want: &Option<String>| -> bool {
        match want {
            Some(want) => table.get(key).and_then(TomlItem::as_str) == Some(want.as_str()),
            None => true,
        }
    };
    if selection.path.is_some() {
        return same("path", &selection.path);
    }
    if selection.name.is_some() {
        return same("name", &selection.name);
    }
    false
}

fn get_or_create_table<'a>(parent: &'a mut TomlTable, key: &str) -> Option<&'a mut TomlTable> {
    if !parent.get(key).is_some_and(TomlItem::is_table) {
        let mut table = TomlTable::new();
        table.set_implicit(true);
        parent.insert(key, TomlItem::Table(table));
    }
    parent.get_mut(key).and_then(TomlItem::as_table_mut)
}

/// Serializes a unit enum value to a TOML string item via its `Serialize` impl,
/// guaranteeing the written value round-trips with the config deserializer.
fn enum_to_item<T: Serialize>(x: &T) -> Option<TomlItem> {
    match toml::Value::try_from(x).ok()? {
        toml::Value::String(s) => Some(value(s)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use tempfile::TempDir;

    fn read(coder_home: &Path) -> toml::Value {
        toml::from_str(&fs::read_to_string(coder_home.join(CONFIG_TOML_FILE)).unwrap()).unwrap()
    }

    #[test]
    fn migration_moves_misplaced_keys_to_root() {
        let home = TempDir::new().unwrap();
        fs::write(
            home.path().join(CONFIG_TOML_FILE),
            r#"
[tui.model_availability_nux]
"gpt-5.5" = 2
model = "ailiance-coder-next"
model_provider = "ailiance"
"#,
        )
        .unwrap();

        let moved = migrate_user_config(home.path()).unwrap();
        assert!(moved);

        let cfg = read(home.path());
        assert_eq!(cfg.get("model").and_then(toml::Value::as_str), Some("ailiance-coder-next"));
        assert_eq!(
            cfg.get("model_provider").and_then(toml::Value::as_str),
            Some("ailiance")
        );
        let nux = cfg
            .get("tui")
            .and_then(|t| t.get("model_availability_nux"))
            .and_then(toml::Value::as_table)
            .unwrap();
        assert!(!nux.contains_key("model"));
        assert!(!nux.contains_key("model_provider"));
        assert_eq!(nux.get("gpt-5.5").and_then(toml::Value::as_integer), Some(2));
    }

    #[test]
    fn migration_does_not_overwrite_existing_root_keys() {
        let home = TempDir::new().unwrap();
        fs::write(
            home.path().join(CONFIG_TOML_FILE),
            r#"
model = "keep-me"

[tui.model_availability_nux]
model = "stray"
"#,
        )
        .unwrap();

        assert!(migrate_user_config(home.path()).unwrap());
        let cfg = read(home.path());
        assert_eq!(cfg.get("model").and_then(toml::Value::as_str), Some("keep-me"));
    }

    #[test]
    fn apply_writes_provider_defaults_project_and_skills() {
        let home = TempDir::new().unwrap();
        let outcome = WizardOutcome {
            provider: Some(ProviderDraft {
                id: "ailiance".to_string(),
                name: "Ailiance".to_string(),
                base_url: "https://gateway.ailiance.fr/v1".to_string(),
                env_key: Some("AILIANCE_CODER_API_KEY".to_string()),
                wire_api: Some("responses".to_string()),
            }),
            model_provider: Some("ailiance".to_string()),
            model: Some("ailiance-coder-next".to_string()),
            project_path: Some(home.path().to_path_buf()),
            project: ProjectSettingsDraft {
                trust_level: Some(TrustLevel::Trusted),
                sandbox_mode: Some(SandboxMode::WorkspaceWrite),
                approval_policy: Some(AskForApproval::OnRequest),
            },
            skills: vec![SkillSelection {
                path: None,
                name: Some("rust".to_string()),
                enabled: true,
            }],
            migrate: true,
        };

        apply(home.path(), &outcome).unwrap();
        let cfg = read(home.path());

        assert_eq!(cfg.get("model").and_then(toml::Value::as_str), Some("ailiance-coder-next"));
        assert_eq!(cfg.get("model_provider").and_then(toml::Value::as_str), Some("ailiance"));
        let provider = cfg
            .get("model_providers")
            .and_then(|p| p.get("ailiance"))
            .and_then(toml::Value::as_table)
            .unwrap();
        assert_eq!(provider.get("base_url").and_then(toml::Value::as_str), Some("https://gateway.ailiance.fr/v1"));
        assert_eq!(provider.get("wire_api").and_then(toml::Value::as_str), Some("responses"));
        assert_eq!(cfg.get("sandbox_mode").and_then(toml::Value::as_str), Some("workspace-write"));
        // approval_policy + trust_level round-trip via serde (exact spelling owned by the enums).
        assert!(cfg.get("approval_policy").and_then(toml::Value::as_str).is_some());
        let skills = cfg
            .get("skills")
            .and_then(|s| s.get("config"))
            .and_then(toml::Value::as_array)
            .unwrap();
        assert_eq!(skills.len(), 1);
        assert_eq!(skills[0].get("name").and_then(toml::Value::as_str), Some("rust"));
        assert_eq!(skills[0].get("enabled").and_then(toml::Value::as_bool), Some(true));
    }

    #[test]
    fn upsert_skill_toggles_existing_entry() {
        let home = TempDir::new().unwrap();
        let enable = WizardOutcome {
            skills: vec![SkillSelection { path: Some("/s/SKILL.md".to_string()), name: None, enabled: true }],
            ..Default::default()
        };
        apply(home.path(), &enable).unwrap();
        let disable = WizardOutcome {
            skills: vec![SkillSelection { path: Some("/s/SKILL.md".to_string()), name: None, enabled: false }],
            ..Default::default()
        };
        apply(home.path(), &disable).unwrap();

        let cfg = read(home.path());
        let skills = cfg
            .get("skills")
            .and_then(|s| s.get("config"))
            .and_then(toml::Value::as_array)
            .unwrap();
        assert_eq!(skills.len(), 1, "toggle must update in place, not duplicate");
        assert_eq!(skills[0].get("enabled").and_then(toml::Value::as_bool), Some(false));
    }
}
