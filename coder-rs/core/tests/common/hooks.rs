use coder_config::CONFIG_TOML_FILE;
use coder_config::ConfigLayerStack;
use coder_config::TomlValue;
use coder_core::config::Config;
use coder_features::Feature;
use coder_hooks::HookListEntry;
use coder_utils_absolute_path::AbsolutePathBuf;

pub fn trust_discovered_hooks(config: &mut Config) {
    if let Err(err) = config.features.enable(Feature::CoderHooks) {
        panic!("test config should allow feature update: {err}");
    }

    let listed = coder_hooks::list_hooks(coder_hooks::HooksConfig {
        feature_enabled: true,
        config_layer_stack: Some(config.config_layer_stack.clone()),
        ..coder_hooks::HooksConfig::default()
    });
    assert!(
        !listed.hooks.is_empty(),
        "trusted hook fixture should discover at least one hook"
    );
    trust_hooks(config, listed.hooks);
}

pub fn trust_hooks(config: &mut Config, hooks: Vec<HookListEntry>) {
    config.config_layer_stack =
        trusted_config_layer_stack(&config.config_layer_stack, &config.coder_home, hooks);
}

pub fn trusted_config_layer_stack(
    config_layer_stack: &ConfigLayerStack,
    coder_home: &AbsolutePathBuf,
    hooks: Vec<HookListEntry>,
) -> ConfigLayerStack {
    let mut user_config = config_layer_stack
        .get_active_user_layer()
        .map(|layer| layer.config.clone())
        .unwrap_or_else(|| TomlValue::Table(Default::default()));
    let Some(user_table) = user_config.as_table_mut() else {
        panic!("user config should be a table");
    };
    let Some(hooks_table) = user_table
        .entry("hooks")
        .or_insert_with(|| TomlValue::Table(Default::default()))
        .as_table_mut()
    else {
        panic!("hooks config should be a table");
    };
    let Some(state_table) = hooks_table
        .entry("state")
        .or_insert_with(|| TomlValue::Table(Default::default()))
        .as_table_mut()
    else {
        panic!("hook state config should be a table");
    };
    for hook in hooks {
        let mut hook_state = TomlValue::Table(Default::default());
        let Some(hook_state_table) = hook_state.as_table_mut() else {
            panic!("hook state should be a table");
        };
        hook_state_table.insert(
            "trusted_hash".to_string(),
            TomlValue::String(hook.current_hash),
        );
        state_table.insert(hook.key, hook_state);
    }

    config_layer_stack.with_user_config(&coder_home.join(CONFIG_TOML_FILE), user_config)
}
