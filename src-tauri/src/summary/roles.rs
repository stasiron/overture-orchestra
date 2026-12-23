//! What 2O proposes for each downloaded model: its role (summaries only, or coding too) and its context.

use super::catalog::{CatalogModel, InstalledModel};
use super::model_info::ModelInfo;
use super::ollama::Listed;
use crate::config::local_model::{is_cloud_model, LocalModelConfig, ModelRole};
use crate::config::model_names::{full_name, variant_name};

/// The shortest context a coding agent can work with.
const CODING_CONTEXT: u64 = 32 * 1024;
const MIN_CONTEXT: u64 = 16 * 1024;
const MAX_DEFAULT_CONTEXT: u64 = 64 * 1024;
const CONTEXT_STEP: u64 = 8 * 1024;
const MIN_CODING_PARAMS_B: f64 = 7.0;

/// MiB for the weights and `context` tokens; `None` when either is unknown.
fn needed_mb(weights_mb: Option<u64>, info: &ModelInfo, context: u64) -> Option<u64> {
    let kv = info.kv_bytes_per_token?.checked_mul(context)?;
    Some(weights_mb? + kv.div_ceil(1024 * 1024))
}

/// `Err` = why the model should only make summaries.
fn coding_reason(
    listed: &Listed,
    info: Option<&ModelInfo>,
    vram_mb: Option<u64>,
    catalog: &[CatalogModel],
) -> Result<String, String> {
    if is_cloud_model(&listed.name) {
        return Err("Runs in the cloud; 2O codes only with models on this computer".into());
    }
    let info = info.ok_or("Ollama did not describe this model")?;
    if !info.tools {
        return Err("Cannot use tools, so it cannot edit files".into());
    }
    let context = info.context_max.ok_or("Its longest context is unknown")?;
    if context < CODING_CONTEXT {
        let k = context / 1024;
        return Err(format!(
            "Its longest context is {k}K tokens; coding needs at least 32K"
        ));
    }
    let entry = catalog
        .iter()
        .find(|m| full_name(&m.name) == full_name(&listed.name));
    match (entry, info.params_b) {
        (Some(m), _) if m.tier == "code" => {}
        (Some(_), _) => return Err("2O's model list has it as a summary model".into()),
        (None, Some(b)) if b >= MIN_CODING_PARAMS_B => {}
        (None, Some(b)) => {
            return Err(format!(
                "Too small for coding: {b}B parameters, at least 7B needed"
            ))
        }
        (None, None) => return Err("Its number of parameters is unknown".into()),
    }
    let vram = vram_mb.ok_or("No graphics card with its own memory was found")?;
    let need = needed_mb(listed.size_mb, info, CODING_CONTEXT)
        .ok_or("The memory its context needs is unknown")?;
    let gb = |mb: u64| mb as f64 / 1024.0;
    if need > vram {
        return Err(format!(
            "Needs {:.1} GB with a 32K context; the graphics card has {:.1} GB",
            gb(need),
            gb(vram)
        ));
    }
    Ok("Can use tools and fits the graphics card with a 32K context".into())
}

/// The longest context up to 64K that fits the card together with the weights, at least 16K.
fn default_context(weights_mb: Option<u64>, info: &ModelInfo, vram_mb: Option<u64>) -> u64 {
    let longest = info.context_max.unwrap_or(0).min(MAX_DEFAULT_CONTEXT);
    let fits = |context: &u64| {
        let need = needed_mb(weights_mb, info, *context);
        need.zip(vram_mb).is_some_and(|(need, vram)| need <= vram)
    };
    (MIN_CONTEXT..=longest)
        .step_by(CONTEXT_STEP as usize)
        .filter(fits)
        .last()
        .unwrap_or(MIN_CONTEXT)
}

/// One downloaded model with the person's choices applied; `names` = everything in `ollama list`.
pub fn installed(
    listed: &Listed,
    info: Option<ModelInfo>,
    vram_mb: Option<u64>,
    catalog: &[CatalogModel],
    config: &LocalModelConfig,
    names: &[String],
) -> InstalledModel {
    let name = listed.name.clone();
    let (recommended_role, reason) = match coding_reason(listed, info.as_ref(), vram_mb, catalog) {
        Ok(reason) => (ModelRole::Coding, reason),
        Err(reason) => (ModelRole::Summary, reason),
    };
    let chosen = config.roles.get(&name).copied();
    let role = chosen
        .filter(|_| !is_cloud_model(&name))
        .unwrap_or(recommended_role);
    let described = info.is_some() || is_cloud_model(&name);
    let info = info.unwrap_or_default();
    let context = config
        .contexts
        .get(&name)
        .copied()
        .filter(|c| *c >= MIN_CONTEXT)
        .unwrap_or_else(|| default_context(listed.size_mb, &info, vram_mb));
    let variant = variant_name(&name, context);
    InstalledModel {
        recommended_role,
        reason,
        role,
        tools: info.tools,
        context_max: info.context_max,
        context,
        weights_mb: listed.size_mb.unwrap_or(0),
        kv_bytes_per_token: info.kv_bytes_per_token,
        variant_ready: names.contains(&variant),
        variant,
        described,
        name,
    }
}

#[cfg(test)]
#[path = "roles_tests.rs"]
mod tests;
