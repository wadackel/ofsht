//! Configuration schema and type definitions

use anyhow::Result;
use serde::Deserialize;
use std::fmt;

/// Effective runtime configuration for ofsht.
///
/// Composed by `build_effective_config` from a `ProjectConfig` (local
/// `.ofsht.toml`) and a `UserConfig` (global `~/.config/ofsht/config.toml`).
/// Consumers receive this type via `Config::load_from_repo_root`.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub hooks: Hooks,
    #[serde(default)]
    pub worktree: WorktreeConfig,
    #[serde(default, alias = "integration")]
    pub integrations: IntegrationsConfig,
}

/// Parse-only DTO for `.ofsht.toml` (project-root local config).
///
/// Top-level `deny_unknown_fields` enforces "integrations only in global
/// config" at parse time — a local file containing `[integration.*]` fails
/// loudly instead of being silently ignored.
#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    #[serde(default)]
    pub hooks: ProjectHooks,
    #[serde(default)]
    pub worktree: ProjectWorktreeConfig,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectWorktreeConfig {
    pub dir: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectHooks {
    #[serde(default)]
    pub create: ProjectHookActions,
    #[serde(default)]
    pub delete: ProjectHookActions,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ProjectHookActions {
    pub run: Option<Vec<String>>,
    pub copy: Option<Vec<String>>,
    pub link: Option<Vec<String>>,
}

/// Parse-only DTO for `~/.config/ofsht/config.toml` (user-level global
/// config). Carries integrations alongside hooks/worktree.
///
/// Top-level `deny_unknown_fields` surfaces top-level typos (`[hook]` instead
/// of `[hooks]`, etc.) as parse errors rather than silently dropping them.
#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct UserConfig {
    #[serde(default)]
    pub hooks: Hooks,
    #[serde(default)]
    pub worktree: WorktreeConfig,
    #[serde(default, alias = "integration")]
    pub integrations: IntegrationsConfig,
}

/// Hook configuration
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Hooks {
    #[serde(default)]
    pub create: HookActions,
    #[serde(default)]
    pub delete: HookActions,
}

/// Actions to perform in a hook
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct HookActions {
    /// Commands to run
    #[serde(default)]
    pub run: Vec<String>,
    /// Files to copy from source repository
    #[serde(default)]
    pub copy: Vec<String>,
    /// Symbolic links to create
    /// Patterns are expanded and linked to the same relative path in the worktree
    #[serde(default)]
    pub link: Vec<String>,
}

/// Worktree settings
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeConfig {
    /// Directory template for worktree creation
    /// Variables: {repo}, {branch}
    #[serde(default = "default_dir")]
    pub dir: String,
}

impl Default for WorktreeConfig {
    fn default() -> Self {
        Self { dir: default_dir() }
    }
}

fn default_dir() -> String {
    "../{repo}-worktrees/{branch}".to_string()
}

/// Placeholders a `worktree.dir` template may contain.
const DIR_PLACEHOLDERS: [&str; 2] = ["{repo}", "{branch}"];

/// Reject a `worktree.dir` that cannot name a directory: it is empty, or it
/// holds a `{...}` placeholder other than `{repo}` and `{branch}`, which would
/// otherwise be used literally as part of the path.
///
/// # Errors
/// Returns an error quoting the value and naming the valid placeholders.
pub fn validate_worktree_dir(dir: &str) -> Result<()> {
    if dir.trim().is_empty() {
        anyhow::bail!("`worktree.dir` must not be empty");
    }
    let mut rest = dir;
    while let Some(open) = rest.find('{') {
        let Some(len) = rest[open..].find('}') else {
            break;
        };
        // An unclosed `{` before a real placeholder must not be quoted as part of it.
        let start = open + rest[open..open + len].rfind('{').unwrap_or(0);
        let placeholder = &rest[start..=open + len];
        if !DIR_PLACEHOLDERS.contains(&placeholder) {
            anyhow::bail!(
                "unknown placeholder `{placeholder}` in `worktree.dir` value `{dir}`: only `{{repo}}` and `{{branch}}` are supported"
            );
        }
        rest = &rest[open + len + 1..];
    }
    Ok(())
}

impl WorktreeConfig {
    /// # Errors
    /// See [`validate_worktree_dir`].
    pub fn validate(&self) -> Result<()> {
        validate_worktree_dir(&self.dir)
    }
}

impl ProjectConfig {
    /// # Errors
    /// See [`validate_worktree_dir`].
    pub fn validate(&self) -> Result<()> {
        self.worktree
            .dir
            .as_deref()
            .map_or(Ok(()), validate_worktree_dir)
    }
}

impl UserConfig {
    /// # Errors
    /// Returns an error for an invalid `worktree.dir` or fzf option.
    pub fn validate(&self) -> Result<()> {
        self.worktree.validate()?;
        self.integrations.fzf.validate()
    }
}

/// Integration configurations
#[derive(Debug, Clone, Deserialize, Default)]
pub struct IntegrationsConfig {
    #[serde(default)]
    pub zoxide: ZoxideConfig,
    #[serde(default)]
    pub fzf: FzfConfig,
    #[serde(default)]
    pub tmux: TmuxConfig,
    #[serde(default)]
    pub gh: GhConfig,
}

/// zoxide integration configuration
#[derive(Debug, Clone, Deserialize)]
pub struct ZoxideConfig {
    /// Enable zoxide integration
    #[serde(default = "default_zoxide_enabled")]
    pub enabled: bool,
}

impl Default for ZoxideConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

const fn default_zoxide_enabled() -> bool {
    true
}

/// fzf integration configuration
#[derive(Debug, Clone, Deserialize)]
pub struct FzfConfig {
    /// Enable fzf integration
    #[serde(default = "default_fzf_enabled")]
    pub enabled: bool,
    /// Additional fzf command-line options
    #[serde(default)]
    pub options: Vec<String>,
}

impl Default for FzfConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            options: Vec::new(),
        }
    }
}

const fn default_fzf_enabled() -> bool {
    true
}

impl FzfConfig {
    /// Reject options that would let fzf choose without the user.
    ///
    /// fzf has no `--no-filter`, so ofsht cannot override a filter after the
    /// fact: with one set, `rm` would remove every match without a picker.
    ///
    /// # Errors
    /// Returns an error naming the first `--filter` / `-f` option found.
    pub fn validate(&self) -> Result<()> {
        if let Some(option) = self.options.iter().find(|option| is_filter_option(option)) {
            anyhow::bail!(
                "`{option}` is not allowed in [integration.fzf] options: it makes fzf select without showing the picker"
            );
        }
        Ok(())
    }
}

fn is_filter_option(option: &str) -> bool {
    option == "--filter" || option.starts_with("--filter=") || option.starts_with("-f")
}

/// tmux integration behavior
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum TmuxBehavior {
    /// Flag-based (default): only use tmux when --tmux is specified
    #[default]
    Auto,
    /// Always use tmux integration (can be overridden with --no-tmux)
    Always,
    /// Never use tmux integration
    Never,
}

/// What kind of tmux entity to create / open: a new window or a split pane.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum OpenMode {
    /// Create a new tmux window.
    #[default]
    Window,
    /// Split the current window into a pane.
    Pane,
}

impl fmt::Display for OpenMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Window => f.write_str("window"),
            Self::Pane => f.write_str("pane"),
        }
    }
}

/// tmux integration configuration
#[derive(Debug, Clone, Deserialize, Default)]
pub struct TmuxConfig {
    /// Close eligible single-pane windows after successful worktree removal.
    #[serde(default)]
    pub close_on_rm: bool,
    /// Automatic tmux integration behavior
    #[serde(default)]
    pub behavior: TmuxBehavior,
    /// What to create when adding a worktree with --tmux
    #[serde(default)]
    pub create: OpenMode,
    /// Default mode for `ofsht open`
    #[serde(default)]
    pub open: OpenMode,
}

/// GitHub CLI integration configuration
#[derive(Debug, Clone, Deserialize)]
pub struct GhConfig {
    /// Enable GitHub CLI integration
    #[serde(default = "default_gh_enabled")]
    pub enabled: bool,
}

impl Default for GhConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

const fn default_gh_enabled() -> bool {
    true
}
