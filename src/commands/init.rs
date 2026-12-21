//! Init command - Initialize configuration files

use anyhow::{Context, Result};

use crate::color;
use crate::commands::common::get_main_repo_root;
use crate::config;
use crate::config::template_generator::TemplateContext;
use crate::integrations::git::{GitClient, RealGitClient};
use crate::output::stderrln;
use crate::path_utils::display_path;

/// Write config file if it doesn't exist (or force overwrite)
fn write_config_if_needed(
    path: &std::path::Path,
    template: &str,
    force: bool,
    label: &str,
    color_mode: color::ColorMode,
) -> Result<()> {
    // Check if already exists
    if path.exists() && !force {
        stderrln!(
            "{}",
            color::warn(
                color_mode,
                format!("{label} config already exists: {}", display_path(path))
            )
        );
        stderrln!("Use --force to overwrite");
        return Ok(());
    }

    // Create parent directory if needed
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create config directory: {}", parent.display()))?;
    }

    // Write template
    std::fs::write(path, template)
        .with_context(|| format!("Failed to write config file: {}", path.display()))?;

    stderrln!(
        "{}",
        color::success(
            color_mode,
            format!("Created {label} config: {}", display_path(path))
        )
    );
    Ok(())
}

/// Initialize configuration files
///
/// # Errors
/// Returns an error if:
/// - Global config path cannot be determined
/// - File write fails
pub fn cmd_init(
    scope_global: bool,
    scope_local: bool,
    force: bool,
    color_mode: color::ColorMode,
) -> Result<()> {
    // Determine what to generate
    // Default (no flags): create both configs
    let generate_global = scope_global || !scope_local;
    let generate_local = scope_local || !scope_global;

    // Detect tool availability
    let ctx = TemplateContext::detect();

    // Generate global config
    if generate_global {
        let Some(path) = config::Config::global_config_path() else {
            anyhow::bail!(
                "Could not determine global config path (HOME directory not found). \
                 Please set the HOME environment variable or XDG_CONFIG_HOME."
            );
        };
        write_config_if_needed(&path, &ctx.generate_global(), force, "Global", color_mode)?;
    }

    // Generate local config
    if generate_local {
        // Outside a repository the config goes to the current directory; inside one whose main
        // worktree cannot be found, writing there would hide that the layout is unsupported
        let config_path = match get_main_repo_root() {
            Ok(repo_root) => config::Config::local_config_path_from(&repo_root),
            Err(e)
                if RealGitClient
                    .rev_parse(&["rev-parse", "--git-dir"], None)
                    .is_ok() =>
            {
                return Err(e);
            }
            Err(_) => config::Config::local_config_path(),
        };

        write_config_if_needed(
            &config_path,
            &ctx.generate_local(),
            force,
            "Local",
            color_mode,
        )?;
    }

    Ok(())
}
