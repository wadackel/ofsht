//! Configuration module
//!
//! This module handles loading and managing ofsht configuration from TOML files.

pub mod loader;
pub mod schema;
pub mod template_generator;

// Re-export public types and functions
// Note: These are part of the public API and used in tests, even if not all are used in main.rs
#[allow(unused_imports)]
pub use schema::{
    Config, FzfConfig, GhConfig, HookActions, Hooks, IntegrationsConfig, OpenMode, ProjectConfig,
    TmuxBehavior, TmuxConfig, UserConfig, WorktreeConfig, ZoxideConfig,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use tempfile::TempDir;

    /// RAII helper: save and restore `XDG_CONFIG_HOME` around env mutations
    /// so tests cannot leak state to one another even when they panic.
    struct XdgGuard {
        original: Option<OsString>,
    }

    impl XdgGuard {
        fn set(value: &std::path::Path) -> Self {
            let original = std::env::var_os("XDG_CONFIG_HOME");
            std::env::set_var("XDG_CONFIG_HOME", value);
            Self { original }
        }

        fn unset() -> Self {
            let original = std::env::var_os("XDG_CONFIG_HOME");
            std::env::remove_var("XDG_CONFIG_HOME");
            Self { original }
        }
    }

    impl Drop for XdgGuard {
        fn drop(&mut self) {
            match &self.original {
                Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
                None => std::env::remove_var("XDG_CONFIG_HOME"),
            }
        }
    }

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.worktree.dir, "../{repo}-worktrees/{branch}");
        assert!(config.hooks.create.run.is_empty());
        assert!(config.hooks.delete.run.is_empty());
        assert!(config.integrations.zoxide.enabled);
        assert!(config.integrations.fzf.enabled);
        assert_eq!(config.integrations.tmux.create, OpenMode::Window);
    }

    #[test]
    fn test_zoxide_config_default() {
        let config = ZoxideConfig::default();
        assert!(config.enabled);
    }

    #[test]
    fn test_zoxide_config_from_toml() {
        let toml = r"
            [integration.zoxide]
            enabled = false
        ";
        let config: Config = toml::from_str(toml).unwrap();
        assert!(!config.integrations.zoxide.enabled);
    }

    #[test]
    fn test_zoxide_config_missing_defaults_to_true() {
        let toml = r#"
            [worktree]
            dir = "/tmp/worktrees/{branch}"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(config.integrations.zoxide.enabled);
    }

    #[test]
    fn test_fzf_config_default() {
        let config = FzfConfig::default();
        assert!(config.enabled);
        assert!(config.options.is_empty());
    }

    #[test]
    fn test_fzf_config_from_toml() {
        let toml = r#"
            [integration.fzf]
            enabled = false
            options = ["--height=50%", "--border"]
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(!config.integrations.fzf.enabled);
        assert_eq!(config.integrations.fzf.options.len(), 2);
    }

    #[test]
    fn test_tmux_config_default() {
        let config = TmuxConfig::default();
        assert_eq!(config.behavior, TmuxBehavior::Auto);
        assert_eq!(config.create, OpenMode::Window);
        assert_eq!(config.open, OpenMode::Window);
    }

    #[test]
    fn test_tmux_config_from_toml() {
        let toml = r#"
            [integration.tmux]
            behavior = "always"
            create = "pane"
            open = "pane"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.integrations.tmux.behavior, TmuxBehavior::Always);
        assert_eq!(config.integrations.tmux.create, OpenMode::Pane);
        assert_eq!(config.integrations.tmux.open, OpenMode::Pane);
    }

    #[test]
    fn test_tmux_config_missing_defaults_to_window() {
        let toml = r#"
            [integration.tmux]
            behavior = "never"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.integrations.tmux.create, OpenMode::Window);
        assert_eq!(config.integrations.tmux.open, OpenMode::Window);
    }

    #[test]
    fn test_tmux_create_invalid_value() {
        let toml = r#"
            [integration.tmux]
            create = "invalid"
        "#;
        let result: Result<Config, _> = toml::from_str(toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_tmux_open_invalid_value() {
        let toml = r#"
            [integration.tmux]
            open = "invalid"
        "#;
        let result: Result<Config, _> = toml::from_str(toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_open_mode_display() {
        assert_eq!(format!("{}", OpenMode::Window), "window");
        assert_eq!(format!("{}", OpenMode::Pane), "pane");
    }

    #[test]
    fn test_open_mode_default() {
        assert_eq!(OpenMode::default(), OpenMode::Window);
    }

    #[test]
    fn test_tmux_config_behavior_auto() {
        let toml = r#"
            [integration.tmux]
            behavior = "auto"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.integrations.tmux.behavior, TmuxBehavior::Auto);
    }

    #[test]
    fn test_tmux_config_behavior_always() {
        let toml = r#"
            [integration.tmux]
            behavior = "always"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.integrations.tmux.behavior, TmuxBehavior::Always);
    }

    #[test]
    fn test_tmux_config_behavior_never() {
        let toml = r#"
            [integration.tmux]
            behavior = "never"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.integrations.tmux.behavior, TmuxBehavior::Never);
    }

    #[test]
    fn test_tmux_behavior_invalid_value() {
        let toml = r#"
            [integration.tmux]
            behavior = "invalid"
        "#;
        let result: Result<Config, _> = toml::from_str(toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_gh_config_default() {
        let config = GhConfig::default();
        assert!(config.enabled);
    }

    #[test]
    fn test_gh_config_from_toml() {
        let toml = r"
            [integration.gh]
            enabled = false
        ";
        let config: Config = toml::from_str(toml).unwrap();
        assert!(!config.integrations.gh.enabled);
    }

    #[test]
    fn test_gh_config_enabled_by_default() {
        let toml = r#"
            [worktree]
            dir = "/tmp"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(config.integrations.gh.enabled);
    }

    #[test]
    fn test_integrations_default() {
        let config = IntegrationsConfig::default();
        assert!(config.zoxide.enabled);
        assert!(config.fzf.enabled);
        assert_eq!(config.tmux.behavior, TmuxBehavior::Auto);
        assert_eq!(config.tmux.create, OpenMode::Window);
        assert!(config.gh.enabled);
    }

    #[test]
    fn test_integrations_config_from_toml() {
        let toml = r#"
            [integration.zoxide]
            enabled = false

            [integration.fzf]
            enabled = true
            options = ["--height=100%"]

            [integration.tmux]
            behavior = "always"
            create = "pane"

            [integration.gh]
            enabled = true
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(!config.integrations.zoxide.enabled);
        assert!(config.integrations.fzf.enabled);
        assert_eq!(config.integrations.fzf.options, vec!["--height=100%"]);
        assert_eq!(config.integrations.tmux.behavior, TmuxBehavior::Always);
        assert_eq!(config.integrations.tmux.create, OpenMode::Pane);
        assert!(config.integrations.gh.enabled);
    }

    // ---- ProjectConfig / UserConfig parse-only DTO unit tests ----

    #[test]
    fn test_project_config_accepts_hooks_and_worktree() {
        let toml = r#"
            [worktree]
            dir = "/tmp/{branch}"

            [hooks.create]
            run = ["echo hi"]

            [hooks.delete]
            run = ["echo bye"]
        "#;
        let parsed: ProjectConfig = toml::from_str(toml).expect("project-only TOML must parse");
        assert_eq!(parsed.worktree.dir.as_deref(), Some("/tmp/{branch}"));
        assert_eq!(parsed.hooks.create.run, Some(vec!["echo hi".to_string()]));
        assert_eq!(parsed.hooks.delete.run, Some(vec!["echo bye".to_string()]));
    }

    #[test]
    fn test_project_config_denies_integration_section() {
        let toml = r#"
            [worktree]
            dir = "/tmp/{branch}"

            [integration.zoxide]
            enabled = false
        "#;
        let result: Result<ProjectConfig, _> = toml::from_str(toml);
        assert!(
            result.is_err(),
            "ProjectConfig must reject [integration.*] sections"
        );
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("unknown field `integration`"),
            "expected unknown-field error, got: {msg}"
        );
    }

    #[test]
    fn test_user_config_accepts_integration_alias() {
        let toml = r#"
            [worktree]
            dir = "/tmp/{branch}"

            [integration.tmux]
            behavior = "always"
            create = "pane"
            open = "pane"
        "#;
        let parsed: UserConfig =
            toml::from_str(toml).expect("user TOML with integration alias must parse");
        assert_eq!(parsed.integrations.tmux.behavior, TmuxBehavior::Always);
        assert_eq!(parsed.integrations.tmux.create, OpenMode::Pane);
        assert_eq!(parsed.integrations.tmux.open, OpenMode::Pane);
    }

    #[test]
    fn test_user_config_denies_unknown_top_level_field() {
        let toml = r#"
            [wortkree]
            dir = "/typo"
        "#;
        let result: Result<UserConfig, _> = toml::from_str(toml);
        assert!(
            result.is_err(),
            "UserConfig must reject unknown top-level fields"
        );
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("unknown field `wortkree`"),
            "expected unknown-field error, got: {msg}"
        );
    }

    #[test]
    fn test_local_config_path() {
        let path = Config::local_config_path();
        assert_eq!(path, std::path::PathBuf::from(".ofsht.toml"));
    }

    #[test]
    fn test_local_config_path_from_repo_root() {
        let repo_root = std::path::PathBuf::from("/tmp/my-repo");
        let path = Config::local_config_path_from(&repo_root);
        assert_eq!(path, std::path::PathBuf::from("/tmp/my-repo/.ofsht.toml"));
    }

    #[test]
    fn test_global_config_path_is_public() {
        // This test just ensures the method is public
        let _ = Config::global_config_path();
    }

    #[test]
    #[serial_test::serial]
    fn test_global_config_path_default() {
        let _xdg = XdgGuard::unset();
        if let Some(path) = Config::global_config_path() {
            assert!(path.ends_with(".config/ofsht/config.toml"));
        }
    }

    #[test]
    #[serial_test::serial]
    fn test_global_config_path_with_xdg_env() {
        let xdg_dir = TempDir::new().expect("tempdir");
        let _xdg = XdgGuard::set(xdg_dir.path());

        let path = Config::global_config_path();
        assert_eq!(path, Some(xdg_dir.path().join("ofsht/config.toml")));
    }

    #[test]
    #[serial_test::serial]
    fn test_global_config_path_relative_xdg_ignored() {
        // A relative XDG_CONFIG_HOME must be ignored; we cannot use TempDir
        // here because the value itself must be relative.
        let _xdg = XdgGuard::set(std::path::Path::new("relative/path"));

        if let Some(path) = Config::global_config_path() {
            assert!(path.ends_with(".config/ofsht/config.toml"));
        }
    }

    #[test]
    #[serial_test::serial]
    fn test_load_from_repo_root_fallback_to_global() {
        // Serial: load_from_repo_root reads the global config via
        // `XDG_CONFIG_HOME`, which other tests mutate.
        let temp_dir = std::env::temp_dir().join("ofsht_test_repo");
        std::fs::create_dir_all(&temp_dir).ok();

        // Should fall back to global or default config
        let result = Config::load_from_repo_root(&temp_dir);
        assert!(result.is_ok());

        // Clean up
        std::fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    #[serial_test::serial]
    fn test_load_from_specific_repo_root() {
        // Serial: same env-state dependency as the fallback test above.
        let temp_dir = std::env::temp_dir().join("ofsht_test_repo_specific");
        std::fs::create_dir_all(&temp_dir).ok();

        let config_path = temp_dir.join(".ofsht.toml");
        std::fs::write(
            &config_path,
            r#"
                [worktree]
                dir = "/tmp/custom/{branch}"
            "#,
        )
        .ok();

        let result = Config::load_from_repo_root(&temp_dir);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().worktree.dir, "/tmp/custom/{branch}");

        // Clean up
        std::fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_local_config_with_integration_section_fails_to_load() {
        let temp_dir = std::env::temp_dir().join("ofsht_test_local_integrations");
        std::fs::create_dir_all(&temp_dir).ok();

        let config_path = temp_dir.join(".ofsht.toml");
        std::fs::write(
            &config_path,
            r#"
                [worktree]
                dir = "/tmp/{branch}"

                [integration.zoxide]
                enabled = false

                [integration.fzf]
                enabled = false
            "#,
        )
        .ok();

        // ProjectConfig denies `integration` at the top level via
        // `#[serde(deny_unknown_fields)]`. Loading must fail with a parse
        // error mentioning the offending field.
        let result = Config::load_from_repo_root(&temp_dir);
        assert!(result.is_err());
        let msg = format!("{:#}", result.unwrap_err());
        assert!(
            msg.contains("unknown field `integration`"),
            "expected unknown-field error, got: {msg}"
        );

        // Clean up
        std::fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_local_config_with_integration_section_fails_even_with_other_fields() {
        let temp_dir = std::env::temp_dir().join("ofsht_test_integration_override");
        std::fs::create_dir_all(&temp_dir).ok();

        let local_config_path = temp_dir.join(".ofsht.toml");
        std::fs::write(
            &local_config_path,
            r#"
                [worktree]
                dir = "/local/{branch}"

                [integration.zoxide]
                enabled = false
            "#,
        )
        .ok();

        // Even when paired with valid `[worktree]` and `[hooks.*]`, an
        // `[integration.*]` section in a project-local file is rejected.
        let result = Config::load_from_repo_root(&temp_dir);
        assert!(result.is_err());
        let msg = format!("{:#}", result.unwrap_err());
        assert!(
            msg.contains("unknown field `integration`"),
            "expected unknown-field error, got: {msg}"
        );

        // Clean up
        std::fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    #[serial_test::serial]
    fn test_local_config_without_global_uses_defaults() {
        // Point XDG_CONFIG_HOME at an empty tempdir so the global file is
        // absent and integrations fall back to defaults.
        let xdg_dir = TempDir::new().expect("tempdir xdg");
        let _xdg = XdgGuard::set(xdg_dir.path());

        let repo_dir = TempDir::new().expect("tempdir repo");
        std::fs::write(
            repo_dir.path().join(".ofsht.toml"),
            r#"
                [worktree]
                dir = "/no-global/{branch}"
            "#,
        )
        .expect("write local config");

        let config = Config::load_from_repo_root(repo_dir.path()).unwrap();

        assert_eq!(config.worktree.dir, "/no-global/{branch}");
        assert!(config.integrations.zoxide.enabled);
        assert!(config.integrations.fzf.enabled);
    }

    // ---- build_effective_config composition matrix ----
    // ¬project ∧ ¬user is covered by `test_load_from_repo_root_fallback_to_global` above.

    #[test]
    #[serial_test::serial]
    fn test_compose_project_and_user_uses_user_integrations() {
        let xdg_dir = TempDir::new().expect("tempdir xdg");
        let global_dir = xdg_dir.path().join("ofsht");
        std::fs::create_dir_all(&global_dir).expect("global dir");
        std::fs::write(
            global_dir.join("config.toml"),
            r#"
                [worktree]
                dir = "/global/{branch}"

                [integration.zoxide]
                enabled = false

                [integration.fzf]
                enabled = false
            "#,
        )
        .expect("write global config");
        let _xdg = XdgGuard::set(xdg_dir.path());

        let repo_dir = TempDir::new().expect("tempdir repo");
        std::fs::write(
            repo_dir.path().join(".ofsht.toml"),
            r#"
                [worktree]
                dir = "/local/{branch}"

                [hooks.create]
                run = ["echo project"]
            "#,
        )
        .expect("write local config");

        let config = Config::load_from_repo_root(repo_dir.path()).expect("compose must succeed");

        assert_eq!(config.worktree.dir, "/local/{branch}");
        assert_eq!(config.hooks.create.run, vec!["echo project"]);
        assert!(!config.integrations.zoxide.enabled);
        assert!(!config.integrations.fzf.enabled);
    }

    #[test]
    #[serial_test::serial]
    fn test_global_fzf_filter_option_is_rejected_naming_the_option() {
        for option in ["--filter=slot-", "--filter", "-f", "-fslot-"] {
            let xdg_dir = TempDir::new().expect("tempdir xdg");
            let global_dir = xdg_dir.path().join("ofsht");
            std::fs::create_dir_all(&global_dir).expect("global dir");
            std::fs::write(
                global_dir.join("config.toml"),
                format!("[integration.fzf]\noptions = [\"--border\", \"{option}\"]\n"),
            )
            .expect("write global config");
            let _xdg = XdgGuard::set(xdg_dir.path());
            let repo_dir = TempDir::new().expect("tempdir repo");

            let err = Config::load_from_repo_root(repo_dir.path()).expect_err("must be rejected");
            let msg = format!("{err:#}");
            assert!(msg.contains(&format!("`{option}`")), "{msg}");
            assert!(msg.contains("[integration.fzf]"), "{msg}");
        }
    }

    fn load_local_config_error(toml: &str) -> String {
        let xdg_dir = TempDir::new().expect("tempdir xdg");
        let _xdg = XdgGuard::set(xdg_dir.path());
        let repo_dir = TempDir::new().expect("tempdir repo");
        std::fs::write(repo_dir.path().join(".ofsht.toml"), toml).expect("write local config");
        let err = Config::load_from_repo_root(repo_dir.path()).expect_err("must be rejected");
        format!("{err:#}")
    }

    #[test]
    #[serial_test::serial]
    fn test_local_unknown_keys_in_worktree_and_hooks_are_rejected() {
        for (toml, key) in [
            ("[hooks.create]\nrunn = [\"echo hi\"]\n", "runn"),
            ("[hooks.delete]\ncopi = [\"a\"]\n", "copi"),
            ("[hooks.creat]\nrun = [\"echo hi\"]\n", "creat"),
            ("[worktree]\nbogus = 1\n", "bogus"),
        ] {
            let msg = load_local_config_error(toml);
            assert!(msg.contains(&format!("unknown field `{key}`")), "{msg}");
        }
    }

    #[test]
    #[serial_test::serial]
    fn test_global_unknown_keys_in_worktree_and_hooks_are_rejected() {
        for (toml, key) in [
            ("[hooks.create]\nrunn = [\"echo hi\"]\n", "runn"),
            ("[worktree]\nbogus = 1\n", "bogus"),
        ] {
            let xdg_dir = TempDir::new().expect("tempdir xdg");
            let global_dir = xdg_dir.path().join("ofsht");
            std::fs::create_dir_all(&global_dir).expect("global dir");
            std::fs::write(global_dir.join("config.toml"), toml).expect("write global config");
            let _xdg = XdgGuard::set(xdg_dir.path());
            let repo_dir = TempDir::new().expect("tempdir repo");

            let err = Config::load_from_repo_root(repo_dir.path()).expect_err("must be rejected");
            let msg = format!("{err:#}");
            assert!(msg.contains(&format!("unknown field `{key}`")), "{msg}");
        }
    }

    #[test]
    #[serial_test::serial]
    fn test_unknown_dir_placeholder_is_rejected_quoting_value_and_naming_valid_ones() {
        let msg = load_local_config_error("[worktree]\ndir = \"../{repos}-worktrees/{Branch}\"\n");
        assert!(msg.contains("`{repos}`"), "{msg}");
        assert!(msg.contains("../{repos}-worktrees/{Branch}"), "{msg}");
        assert!(msg.contains("{repo}") && msg.contains("{branch}"), "{msg}");
        assert!(msg.contains(".ofsht.toml"), "{msg}");
    }

    #[test]
    #[serial_test::serial]
    fn test_unclosed_brace_before_a_placeholder_is_not_quoted_with_it() {
        let msg = load_local_config_error("[worktree]\ndir = \"../{a-{repos}\"\n");
        assert!(msg.contains("`{repos}`"), "{msg}");
        assert!(!msg.contains("`{a-{repos}`"), "{msg}");
    }

    #[test]
    #[serial_test::serial]
    fn test_empty_dir_is_rejected() {
        for dir in ["", "  "] {
            let msg = load_local_config_error(&format!("[worktree]\ndir = \"{dir}\"\n"));
            assert!(msg.contains("must not be empty"), "{msg}");
        }
    }

    #[test]
    #[serial_test::serial]
    fn test_global_dir_is_validated_too() {
        let xdg_dir = TempDir::new().expect("tempdir xdg");
        let global_dir = xdg_dir.path().join("ofsht");
        std::fs::create_dir_all(&global_dir).expect("global dir");
        std::fs::write(
            global_dir.join("config.toml"),
            "[worktree]\ndir = \"/tmp/{name}\"\n",
        )
        .expect("write global config");
        let _xdg = XdgGuard::set(xdg_dir.path());
        let repo_dir = TempDir::new().expect("tempdir repo");

        let err = Config::load_from_repo_root(repo_dir.path()).expect_err("must be rejected");
        let msg = format!("{err:#}");
        assert!(msg.contains("`{name}`"), "{msg}");
        assert!(msg.contains("config.toml"), "{msg}");
    }

    #[test]
    #[serial_test::serial]
    fn test_valid_dir_templates_are_accepted() {
        for dir in [
            "../{repo}-worktrees/{branch}",
            "/pool/{repo}/{branch}/src",
            "~/wt/{branch}",
            "../fixed",
            "../odd{brace",
        ] {
            let xdg_dir = TempDir::new().expect("tempdir xdg");
            let _xdg = XdgGuard::set(xdg_dir.path());
            let repo_dir = TempDir::new().expect("tempdir repo");
            std::fs::write(
                repo_dir.path().join(".ofsht.toml"),
                format!("[worktree]\ndir = \"{dir}\"\n"),
            )
            .expect("write local config");
            let config = Config::load_from_repo_root(repo_dir.path()).expect("must load");
            assert_eq!(config.worktree.dir, dir);
        }
    }

    #[test]
    #[serial_test::serial]
    fn test_global_fzf_other_options_are_accepted() {
        let xdg_dir = TempDir::new().expect("tempdir xdg");
        let global_dir = xdg_dir.path().join("ofsht");
        std::fs::create_dir_all(&global_dir).expect("global dir");
        std::fs::write(
            global_dir.join("config.toml"),
            "[integration.fzf]\noptions = [\"--height=50%\", \"--border\", \"--select-1\", \"--multi\"]\n",
        )
        .expect("write global config");
        let _xdg = XdgGuard::set(xdg_dir.path());
        let repo_dir = TempDir::new().expect("tempdir repo");

        let config = Config::load_from_repo_root(repo_dir.path()).expect("must load");
        assert_eq!(config.integrations.fzf.options.len(), 4);
    }

    #[test]
    #[serial_test::serial]
    fn test_compose_project_only_uses_default_integrations() {
        // Point XDG at an empty tempdir so the global file is absent.
        let xdg_dir = TempDir::new().expect("tempdir xdg");
        let _xdg = XdgGuard::set(xdg_dir.path());

        let repo_dir = TempDir::new().expect("tempdir repo");
        std::fs::write(
            repo_dir.path().join(".ofsht.toml"),
            r#"
                [worktree]
                dir = "/project-only/{branch}"

                [hooks.delete]
                run = ["echo bye"]
            "#,
        )
        .expect("write local config");

        let config = Config::load_from_repo_root(repo_dir.path()).expect("compose must succeed");

        assert_eq!(config.worktree.dir, "/project-only/{branch}");
        assert_eq!(config.hooks.delete.run, vec!["echo bye"]);
        assert!(config.integrations.zoxide.enabled);
        assert!(config.integrations.fzf.enabled);
        assert!(config.integrations.gh.enabled);
        assert_eq!(config.integrations.tmux.behavior, TmuxBehavior::Auto);
    }

    #[test]
    #[serial_test::serial]
    fn test_compose_user_only_uses_full_user_config() {
        let xdg_dir = TempDir::new().expect("tempdir xdg");
        let global_dir = xdg_dir.path().join("ofsht");
        std::fs::create_dir_all(&global_dir).expect("global dir");
        std::fs::write(
            global_dir.join("config.toml"),
            r#"
                [worktree]
                dir = "/user-only/{branch}"

                [hooks.create]
                run = ["echo user"]

                [integration.tmux]
                behavior = "always"
                create = "pane"
            "#,
        )
        .expect("write global config");
        let _xdg = XdgGuard::set(xdg_dir.path());

        // Empty repo root — no .ofsht.toml.
        let repo_dir = TempDir::new().expect("tempdir repo");

        let config = Config::load_from_repo_root(repo_dir.path()).expect("compose must succeed");

        assert_eq!(config.worktree.dir, "/user-only/{branch}");
        assert_eq!(config.hooks.create.run, vec!["echo user"]);
        assert_eq!(config.integrations.tmux.behavior, TmuxBehavior::Always);
        assert_eq!(config.integrations.tmux.create, OpenMode::Pane);
    }

    #[test]
    #[serial_test::serial]
    fn test_global_config_parse_error_propagates() {
        // Plant a malformed global config and verify the error surfaces
        // instead of being swallowed by the previous `.ok()` fallback.
        let xdg_dir = TempDir::new().expect("tempdir xdg");
        let global_dir = xdg_dir.path().join("ofsht");
        std::fs::create_dir_all(&global_dir).expect("global dir");
        let global_path = global_dir.join("config.toml");
        std::fs::write(&global_path, "this is not = valid toml [[").expect("plant bad config");
        let _xdg = XdgGuard::set(xdg_dir.path());

        // Empty repo root so the loader falls through to the global file.
        let repo_dir = TempDir::new().expect("tempdir repo");

        let result = Config::load_from_repo_root(repo_dir.path());
        assert!(result.is_err());
        let msg = format!("{:#}", result.unwrap_err());
        assert!(
            msg.contains("Failed to parse config file"),
            "expected parse-error context, got: {msg}"
        );
        assert!(
            msg.contains(global_path.to_string_lossy().as_ref()),
            "expected global path in error, got: {msg}"
        );
    }

    #[test]
    fn test_local_config_integration_zoxide_only_fails() {
        let temp_dir = std::env::temp_dir().join("ofsht_test_zoxide_ignore");
        std::fs::create_dir_all(&temp_dir).ok();

        let config_path = temp_dir.join(".ofsht.toml");
        std::fs::write(
            &config_path,
            r"
                [integration.zoxide]
                enabled = false
            ",
        )
        .ok();

        let result = Config::load_from_repo_root(&temp_dir);
        assert!(result.is_err());
        let msg = format!("{:#}", result.unwrap_err());
        assert!(
            msg.contains("unknown field `integration`"),
            "expected unknown-field error, got: {msg}"
        );

        // Clean up
        std::fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_local_config_integration_gh_only_fails() {
        let temp_dir = std::env::temp_dir().join("ofsht_test_gh_ignore");
        std::fs::create_dir_all(&temp_dir).ok();

        let config_path = temp_dir.join(".ofsht.toml");
        std::fs::write(
            &config_path,
            r"
                [integration.gh]
                enabled = false
            ",
        )
        .ok();

        let result = Config::load_from_repo_root(&temp_dir);
        assert!(result.is_err());
        let msg = format!("{:#}", result.unwrap_err());
        assert!(
            msg.contains("unknown field `integration`"),
            "expected unknown-field error, got: {msg}"
        );

        // Clean up
        std::fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_template_global_is_valid_toml() {
        let ctx = template_generator::TemplateContext {
            gh_available: true,
            zoxide_available: true,
            fzf_available: true,
            tmux_available: true,
        };
        let template = ctx.generate_global();
        let result: Result<UserConfig, _> = toml::from_str(&template);
        assert!(result.is_ok());
    }

    #[test]
    fn test_template_local_is_valid_toml() {
        let ctx = template_generator::TemplateContext {
            gh_available: true,
            zoxide_available: true,
            fzf_available: true,
            tmux_available: true,
        };
        let template = ctx.generate_local();
        let result: Result<ProjectConfig, _> = toml::from_str(&template);
        assert!(result.is_ok());
    }

    #[test]
    fn test_template_global_contains_all_sections() {
        let ctx = template_generator::TemplateContext {
            gh_available: true,
            zoxide_available: true,
            fzf_available: true,
            tmux_available: true,
        };
        let template = ctx.generate_global();
        assert!(template.contains("[worktree]"));
        assert!(template.contains("[hooks.create]"));
        assert!(template.contains("[hooks.delete]"));
        assert!(template.contains("[integration.zoxide]"));
        assert!(template.contains("[integration.fzf]"));
        assert!(template.contains("[integration.tmux]"));
        assert!(template.contains("[integration.gh]"));
    }

    #[test]
    fn test_template_local_contains_all_sections() {
        let ctx = template_generator::TemplateContext {
            gh_available: true,
            zoxide_available: true,
            fzf_available: true,
            tmux_available: true,
        };
        let template = ctx.generate_local();
        // Local config should NOT contain [worktree] section
        assert!(!template.contains("[worktree]"));
        assert!(template.contains("[hooks.create]"));
        assert!(template.contains("[hooks.delete]"));
        // Should NOT contain integration sections
        assert!(!template.contains("[integration.zoxide]"));
        assert!(!template.contains("[integration.fzf]"));
        assert!(!template.contains("[integration.tmux]"));
        assert!(!template.contains("[integration.gh]"));
    }

    #[test]
    fn test_template_global_has_explanatory_comments() {
        let ctx = template_generator::TemplateContext {
            gh_available: true,
            zoxide_available: true,
            fzf_available: true,
            tmux_available: true,
        };
        let template = ctx.generate_global();
        assert!(template.contains("# Variables:"));
    }
}
