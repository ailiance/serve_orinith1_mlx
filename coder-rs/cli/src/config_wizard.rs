//! Interactive `config-start` wizard (CLI front-end).
//!
//! Walks the user through configuring a model provider, verifies it is
//! reachable, then writes a correct `config.toml` via [`coder_config::wizard`].
//! It also repairs the historical bug where `model` / `model_provider` were
//! nested under `[tui.model_availability_nux]`.

use std::io::Write;

use anyhow::Result;
use clap::Parser;
use coder_config::wizard;
use coder_config::wizard::ProjectSettingsDraft;
use coder_config::wizard::ProviderDraft;
use coder_config::wizard::WizardOutcome;
use coder_core::config::find_coder_home;
use coder_model_provider::ProbeResult;
use coder_model_provider::probe_openai_compatible;
use coder_protocol::config_types::SandboxMode;
use coder_protocol::config_types::TrustLevel;
use coder_protocol::protocol::AskForApproval;

/// CLI arguments for `ailiance_coder config-start`.
#[derive(Debug, Parser)]
pub struct ConfigStartCommand {}

/// Runs the interactive configuration wizard.
pub async fn run(_cmd: ConfigStartCommand) -> Result<()> {
    let coder_home = find_coder_home()?;
    let config_path = coder_home.join("config.toml");
    println!("── Assistant de configuration ailiance-coder ──");
    println!("Fichier : {}", config_path.display());
    println!();

    if wizard::migrate_user_config(&coder_home)? {
        println!("✓ Correction : `model`/`model_provider` remontés à la racine.\n");
    }

    // 1. Provider --------------------------------------------------------------
    println!("1) Model provider (endpoint compatible OpenAI)");
    let id = prompt_default("   Identifiant", "ailiance")?;
    let name = prompt_default("   Nom affiché", "Ailiance")?;
    let base_url = prompt_required("   base_url")?;
    let env_key = prompt_default("   Variable d'env de la clé API", "AILIANCE_CODER_API_KEY")?;
    // Ce fork ne supporte que l'API « responses » ; pas de choix à proposer.
    let wire_api = "responses".to_string();

    // 2. Reachability ----------------------------------------------------------
    println!("\n2) Test de joignabilité de {base_url} …");
    if std::env::var(&env_key).is_err() {
        println!(
            "   ⚠ La variable `{env_key}` n'est pas définie dans l'environnement ; le test risque d'échouer."
        );
    }
    let probe = probe_openai_compatible(
        &name,
        &base_url,
        Some(&env_key),
        env!("CARGO_PKG_VERSION"),
    )
    .await;
    let available_models = report_probe(&probe, &env_key);

    // 3. Default model ---------------------------------------------------------
    println!("\n3) Modèle par défaut");
    let model = choose_model(&available_models)?;

    // 4. Project settings (current directory) ----------------------------------
    println!("\n4) Paramètres du projet courant");
    let cwd = std::env::current_dir()?;
    println!("   Projet : {}", cwd.display());
    let project = prompt_project_settings()?;

    // 5. Write -----------------------------------------------------------------
    let outcome = WizardOutcome {
        provider: Some(ProviderDraft {
            id: id.clone(),
            name,
            base_url,
            env_key: Some(env_key),
            wire_api: Some(wire_api),
        }),
        model_provider: Some(id),
        model,
        project_path: Some(cwd),
        project,
        skills: Vec::new(),
        migrate: true,
    };
    wizard::apply(&coder_home, &outcome)?;

    println!("\n✓ Configuration écrite dans {}", config_path.display());
    println!("  (Sélection des skills par projet : à venir via le catalogue / `/config` dans le TUI.)");
    Ok(())
}

/// Prints the probe outcome and returns the model slugs (empty unless reachable).
fn report_probe(probe: &ProbeResult, env_key: &str) -> Vec<String> {
    match probe {
        ProbeResult::Ok { models } => {
            println!("   ✓ Gateway joignable — {} modèle(s) disponible(s).", models.len());
            models.clone()
        }
        ProbeResult::Unauthorized { detail } => {
            println!("   ✗ Authentification refusée ({detail}).");
            println!("     Vérifiez la clé API dans `{env_key}`.");
            Vec::new()
        }
        ProbeResult::NotFound { detail } => {
            println!("   ✗ Endpoint `/models` introuvable ({detail}) — base_url incorrecte ?");
            Vec::new()
        }
        ProbeResult::Unreachable { detail } => {
            println!("   ✗ Gateway injoignable ({detail}) — base_url ou réseau ?");
            Vec::new()
        }
        ProbeResult::Other { detail } => {
            println!("   ✗ Échec inattendu ({detail}).");
            Vec::new()
        }
    }
}

/// Lets the user pick a model from the probed list, or type one manually.
fn choose_model(models: &[String]) -> Result<Option<String>> {
    if models.is_empty() {
        let model = prompt_optional("   Modèle par défaut (laisser vide pour ne pas changer)")?;
        return Ok(model);
    }
    for (idx, model) in models.iter().enumerate() {
        println!("   {:>2}) {model}", idx + 1);
    }
    let choice = prompt_optional("   Numéro ou nom du modèle (vide = ne pas changer)")?;
    let Some(choice) = choice else {
        return Ok(None);
    };
    if let Ok(num) = choice.parse::<usize>() {
        if let Some(model) = num.checked_sub(1).and_then(|i| models.get(i)) {
            return Ok(Some(model.clone()));
        }
        println!("   (numéro hors plage, valeur utilisée telle quelle)");
    }
    Ok(Some(choice))
}

/// Collects per-project trust / sandbox / approval settings (all optional).
fn prompt_project_settings() -> Result<ProjectSettingsDraft> {
    let trust = match prompt_choice(
        "   Confiance",
        &["trusted", "untrusted", "(ne pas changer)"],
    )? {
        Some(0) => Some(TrustLevel::Trusted),
        Some(1) => Some(TrustLevel::Untrusted),
        _ => None,
    };
    let sandbox_mode = match prompt_choice(
        "   Sandbox",
        &["read-only", "workspace-write", "danger-full-access", "(ne pas changer)"],
    )? {
        Some(0) => Some(SandboxMode::ReadOnly),
        Some(1) => Some(SandboxMode::WorkspaceWrite),
        Some(2) => Some(SandboxMode::DangerFullAccess),
        _ => None,
    };
    let approval_policy = match prompt_choice(
        "   Approbations",
        &["on-request", "on-failure", "untrusted", "(ne pas changer)"],
    )? {
        Some(0) => Some(AskForApproval::OnRequest),
        Some(1) => Some(AskForApproval::OnFailure),
        Some(2) => Some(AskForApproval::UnlessTrusted),
        _ => None,
    };
    Ok(ProjectSettingsDraft {
        trust_level: trust,
        sandbox_mode,
        approval_policy,
    })
}

// --- tiny stdin prompt helpers (no extra deps) -------------------------------

fn read_line() -> Result<String> {
    let mut buf = String::new();
    std::io::stdin().read_line(&mut buf)?;
    Ok(buf.trim().to_string())
}

fn prompt(label: &str) -> Result<String> {
    print!("{label}: ");
    std::io::stdout().flush()?;
    read_line()
}

fn prompt_default(label: &str, default: &str) -> Result<String> {
    let answer = prompt(&format!("{label} [{default}]"))?;
    if answer.is_empty() {
        Ok(default.to_string())
    } else {
        Ok(answer)
    }
}

fn prompt_required(label: &str) -> Result<String> {
    loop {
        let answer = prompt(label)?;
        if !answer.is_empty() {
            return Ok(answer);
        }
        println!("   (valeur requise)");
    }
}

fn prompt_optional(label: &str) -> Result<Option<String>> {
    let answer = prompt(label)?;
    if answer.is_empty() {
        Ok(None)
    } else {
        Ok(Some(answer))
    }
}

/// Presents a numbered list and returns the chosen 0-based index (the last
/// option is treated as "no change" → `None`).
fn prompt_choice(label: &str, options: &[&str]) -> Result<Option<usize>> {
    println!("{label} :");
    for (idx, option) in options.iter().enumerate() {
        println!("     {}) {option}", idx + 1);
    }
    let answer = prompt("   choix")?;
    let Ok(num) = answer.parse::<usize>() else {
        return Ok(None);
    };
    match num.checked_sub(1) {
        Some(idx) if idx < options.len().saturating_sub(1) => Ok(Some(idx)),
        _ => Ok(None),
    }
}
