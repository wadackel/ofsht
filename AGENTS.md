# AGENTS.md

This file provides guidance to coding agents when working with code in this repository.

> **Note**: For general development information, setup instructions, and contribution guidelines, see [CONTRIBUTING.md](CONTRIBUTING.md). This file contains Claude Code-specific guidance and detailed architecture information.

## Project Overview

**ofsht** is a Git worktree management CLI tool written in Rust. It wraps `git worktree` commands and adds automation features like hooks, file copying, symlink creation, and zoxide integration.

## Development Commands

All canonical checks run inside the Nix dev shell. Plain `cargo` commands work for quick local iteration, but reproduce CI failures with `nix develop --command ...`.

### Essential Commands
```bash
# Run all quality checks before committing (required)
nix develop --command just check

# Build the project
nix develop --command cargo build
# or for release
nix develop --command cargo build --release

# Run all tests
nix develop --command cargo test
# or CI-equivalent
nix develop --command just test-ci

# Run specific test module
nix develop --command cargo test config::tests
nix develop --command cargo test zoxide::tests

# Check formatting
nix develop --command just fmt-ci

# Run clippy with strict warnings
nix develop --command just clippy-ci
```

### Testing the CLI
```bash
# Run the CLI in development
cargo run -- add feature-branch
cargo run -- ls
cargo run -- ls --status
cargo run -- ls --json --status
cargo run -- cd feature-branch
cargo run -- switch feature-branch --in slot-1
cargo run -- switch '#123' --in slot-1
cargo run -- rm .
cargo run -- rm /path/to/worktree
cargo run -- rm feature-a feature-b  # Remove multiple worktrees
cargo run -- rm feature-a . feature-b  # Remove multiple including current
cargo run -- rm --keep-branch feature-a   # Remove worktree, keep branch
cargo run -- rm --force-branch feature-a  # Delete branch even if unmerged
cargo run -- rm --force feature-a  # Remove even with modified files or submodules (not locked ones)
cargo run -- rm --dry-run feature-a  # Print the removal plan, change nothing (exit 1 if refused)
cargo run -- add --detach slot-1 origin/main  # Detached worktree named slot-1, no branch created

# Test open command (must be run inside tmux)
cargo run -- open            # Open all worktrees as windows
cargo run -- open --pane     # Open all worktrees as panes
cargo run -- open --window   # Explicitly use window mode

# Test tmux integration (must be run inside tmux)
cargo run -- add feature-branch --tmux

# Test sync command
cargo run -- sync
cargo run -- sync --link
cargo run -- sync --run --copy

# Test stdin input (auto-detected when piped; CLI arg always wins)
echo feature-branch | cargo run -- add
echo feature-branch | cargo run -- create
echo feature-branch | cargo run -- cd
printf 'feature-a\nfeature-b\n' | cargo run -- rm
cargo run -- add < /dev/null  # errors with "branch name required"

# Use release binary
./target/release/ofsht add feature-branch
```

See `docs/TEST.md` for comprehensive manual testing procedures.

### New Subcommand Documentation Checklist

When adding a new subcommand, update ALL of the following:
- `README.md`: ToC, Features section, new Usage section, Common Workflows
- `CONTRIBUTING.md`: Module Structure tree, Command Modules list
- `docs/TEST.md`: New verification section, Summary checklist
- `AGENTS.md`: Testing the CLI examples, Module Structure, Command Modules

## Code Architecture

### Module Structure

The codebase follows a modular design with clear separation of concerns:

```
src/
├── main.rs           # CLI entry point and command routing only (~160 lines)
├── cli.rs            # CLI definitions and completion logic
├── commands/         # Command handlers (extracted from main.rs)
│   ├── add.rs        # Add command with GitHub/tmux integration
│   ├── cd.rs         # Navigate to worktree
│   ├── common.rs     # Shared command utilities
│   ├── completion.rs # Generate shell completions
│   ├── create.rs     # Simple worktree creation
│   ├── init.rs       # Initialize config files
│   ├── list.rs       # List worktrees
│   ├── open.rs       # Open all worktrees in tmux
│   ├── rm.rs         # Remove worktrees
│   ├── shell_init.rs # Generate shell integration scripts
│   ├── switch.rs     # Reuse a clean linked worktree for a branch
│   └── sync.rs       # Sync hooks to existing worktrees
├── config.rs         # TOML configuration loading (local + global)
├── domain/           # Domain models and logic
│   ├── worktree.rs   # Worktree entry parsing and formatting
│   └── worktree_state.rs # Observed operation and availability state
├── hooks.rs          # Hook execution engine (run/copy/link)
├── stdin.rs          # Stdin input helpers (TTY-aware) for piped argument resolution
├── repo_lock.rs      # Repository lock (<common git dir>/ofsht.lock) serializing add, create, switch and rm
├── integrations/     # External tool integrations
│   ├── fzf/          # Interactive selection
│   ├── gh/           # GitHub CLI integration
│   ├── git/          # Git operations abstraction
│   │   └── worktree_state.rs # Operation and status inspection (`StatusMode`)
│   ├── tmux/         # Tmux window/pane creation
│   └── zoxide/       # Directory tracking
├── service/          # Business logic layer
│   └── worktree.rs   # Worktree creation service
└── color.rs          # Terminal color output
```

### Key Design Patterns

**Two-tier Configuration System** (`config/loader.rs`)
- Local config: `.ofsht.toml` in **main repository root** (highest priority)
  - **Always loaded from main repository root**, not from individual worktrees
  - Use `Config::load_from_repo_root(&repo_root)` for git operations
  - Ensures consistent behavior across all worktrees
  - **Integration settings are NOT read from local config** - they are always sourced from global config
- Global config: Respects `XDG_CONFIG_HOME` on all platforms
  - Uses `$XDG_CONFIG_HOME/ofsht/config.toml` if set (must be absolute path)
  - Fallbacks to `~/.config/ofsht/config.toml` otherwise
  - **Integration settings (`zoxide`, `fzf`, `tmux`) are ONLY available in global config**
- Default config: Hard-coded defaults for fields omitted from both files
- The loader composes configuration per field:
  1. Start with global settings or defaults
  2. Override only supplied local `worktree.dir` and create/delete `run`, `copy`, and `link` fields
  3. Keep global/default integration settings; local integration sections are parse errors
- Local lists replace global lists; an explicit `[]` disables that action, while an omitted field or empty section inherits it

**Hook Execution Flow** (`hooks.rs`)
1. Commands run first (`actions.run`)
2. Files copied second (`actions.copy`)
3. Symlinks created last (`actions.link`)
- All hooks execute in the worktree directory context
- Source files are resolved from the original repository
- Missing source files emit warnings but don't fail execution
- **Output Streams**: Hook command stdout/stderr are redirected to stderr to prevent polluting the stdout stream (required for shell integration to work correctly)
- **Idempotent symlinks**: `ensure_symlink()` checks existing symlinks before creating — returns `AlreadyCorrect` (unchanged), `Replaced` (wrong target fixed), or `Created` (new)

**Graceful Degradation for zoxide** (`integrations/zoxide.rs`)
- Checks `zoxide --version` to detect availability
- If zoxide is not installed, silently skips registration
- If installed but `enabled = false` in config, skips registration
- Only fails if zoxide is installed, enabled, and returns an error

**tmux Integration** (`integrations/tmux.rs`)
- Configurable via `behavior` setting: "auto" (default, flag-based), "always" (always enabled), "never" (disabled)
- CLI flags override config: `--tmux` (enable), `--no-tmux` (disable)
- Priority: `--no-tmux` > `--tmux` > `behavior` setting
- Early detection before git worktree add (fail fast if not in tmux session)
- Window/pane creation happens AFTER git/hooks/zoxide (ensures worktree is ready)
- `TmuxLauncher::detect()`: Checks $TMUX env var and tmux binary availability
- `TmuxLauncher::create_window()`: Creates tmux window with sanitized branch name
- `TmuxLauncher::create_pane()`: Creates horizontal split pane in current window
- `sanitize_window_name()`: Replaces `/` and spaces with `·`, truncates to 50 chars
- `create` config determines what to create: "window" (default) or "pane"
- `open` config determines the default mode for `ofsht open`: "window" (default) or "pane"
- `ofsht open`: Opens all worktrees in tmux (windows or panes), skipping the current worktree
- Failures are warnings only (worktree preserved, error goes to stderr)

**Interactive Selection with fzf** (`integrations/fzf/`)
- When `ofsht cd` or `ofsht rm` is run without arguments, fzf launches for interactive selection
- Display format: `{worktree_name} · [{branch}] · {display_path}` with column alignment
  - Main worktree: name=`@`, branch shows its actual symbolic branch or detached state
  - Detached HEAD: branch=`[detached]`
  - Branch bracket style `[...]` matches `format_worktree_table` in `ofsht ls`
- Graceful degradation: returns error if fzf is disabled or not installed
- Uses `FzfPicker` trait for testability (`MockFzfPicker` in tests)
- `build_worktree_items()` parses `git worktree list --porcelain` output
- `RealFzfPicker::pick()` handles multi-select mode (for `rm`) and single-select (for `cd`)
- Exit codes 130/1 (Esc/no selection) are treated as Ok(vec![]) rather than errors
- Preview window shows `git log --oneline -n 10` for each worktree

**Worktree Name Resolution** (`domain/worktree.rs`)
- The root is derived from `worktree.dir` by `worktree_root_from_template()`: the complete path components before `{branch}`, or `None` when the template has no `{branch}`
- `WorktreeList::resolve_short_name()`: unions the worktrees on that branch with the directory match (the path below the root, or failing that every worktree outside the root with that directory name). One distinct match is found; several fail with `Ambiguous worktree name`. Never matches the main worktree and never reads the current directory
- `WorktreeList::resolve_name()`: adds absolute paths and paths relative to the current directory
- `WorktreeList::short_name()` returns a name only when typing it reaches that worktree; `display_names()` falls back to the path, so `ofsht ls`, fzf, and `ofsht open` agree with what `cd` and `rm` accept
- `cd` also accepts the main worktree's branch name and path; `rm` refuses both with `Cannot remove main worktree`
- Read-only navigation enriches the list with a separate operation branch for rebase/bisect; the actual branch and removal/creation policy remain unchanged.
- Readable `ls` and fzf show operation, locked, prunable and missing state. `ls --status` adds dirty/upstream divergence; fzf collects it automatically. Inspection verifies both the registered root and common Git directory with one `git rev-parse` per worktree, and failures remain unknown. Commands inspect only the worktrees they read: `cd` and `switch` look at detached worktrees (the only ones that can answer to a branch being rebased or bisected), and `rm` does the same only to word a failed lookup (it still never resolves such a branch), and `switch --in` takes the status of the named worktree alone.
- `ls --json` emits identity and state with full HEAD, absolute UTF-8 paths, and null unknowns. Every worktree listing (`list_worktrees`, `ls --json`) is NUL-delimited porcelain (`-z`, Git 2.36+), so a path containing a newline stays whole; `WorktreeList::parse`, `locked_paths`, `detached_heads` and `bare_main_worktree` accept both formats. Plain piped `ls` retains its fast name-only contract.

**Path Template Expansion** (`commands/add.rs`, `commands/create.rs`)
- Template variables: `{repo}` and `{branch}`
- Supports both absolute paths (`/tmp/worktrees/...`) and relative paths (`../{repo}-worktrees/...`)
- A leading `~` component expands to the home directory in creation, name resolution, and creation-branch cleanup
- Repository name extracted from main repository root directory name
- Relative paths are resolved from main repository root (not current directory)
- Default template: `../{repo}-worktrees/{branch}`
- Uses `git rev-parse --git-common-dir` to find main repository (requires Git ≥2.5, 2015)

**CLI Argument Convention**
- **Positional arguments**: Names/entities to operate on (`add <branch>`, `rm [target...]`, `cd [name]`)
- **Flags (`--flag`)**: Behavior modifiers that filter or change how the command runs (`sync --link`, `add --tmux`)
- When in doubt: if the argument represents *what to act on*, use positional; if it controls *how to act*, use flag

### Command Implementation

All commands in `src/commands/` modules follow a consistent pattern:
1. Get main repository root via `get_main_repo_root()` (from `commands/common.rs`)
2. Load configuration via `Config::load_from_repo_root()`
3. Execute git command via `Command::new("git")`
4. Check exit status and handle stderr
5. Execute side effects (hooks, zoxide, tmux)

**Command Modules** (in `src/commands/`):
- **add.rs** (`cmd_new`): GitHub integration (PR/issue detection) → repository lock → checks, branch and worktree creation (failed-add branch cleanup) → fork PR provenance → lock released → hooks → zoxide → optional tmux window/pane
- **cd.rs** (`cmd_goto`): Parse worktree list → optional fzf selection → resolve name → print path for shell integration
- **common.rs**: Shared utilities (`get_main_repo_root`, `parse_all_worktrees`, `resolve_worktree_target`, etc.)
- **completion.rs** (`cmd_completion`): Print shell-specific completion setup instructions
- **create.rs** (`cmd_create`): Simple worktree creation without GitHub/tmux (deprecated command); holds the repository lock through `git worktree add` as `add` does
- **init.rs** (`cmd_init`): Generate global/local config templates
- **list.rs** (`cmd_list`): Format and display worktree list (interactive vs pipe mode)
- **open.rs** (`cmd_open`): Open all worktrees in tmux windows or panes, skipping current worktree
- **rm.rs** (`cmd_rm_many`): Multi-target removal with fzf support → repository lock (not for `--dry-run`) → duplicate detection → current worktree last → branch deletion (`git branch -d` by default, `--keep-branch` / `--force-branch`)
- **shell_init.rs** (`cmd_shell_init`): Generate shell wrapper functions for cd/add/switch/rm integration
- **switch.rs** (`cmd_switch`): Existing checkout navigation or explicit/fzf clean-member selection → repository lock, existing-checkout recheck and revalidation → checkout → preservation-aware hooks → zoxide → navigation path
- **sync.rs** (`cmd_sync`): Re-apply `hooks.create` to all existing non-main worktrees with `--run`/`--copy`/`--link` filtering

**Key Shared Functions** (in `commands/common.rs`):
- `get_main_repo_root()`: Find the main worktree: `--show-toplevel` from the main worktree, otherwise the directory whose `.git` leads to the common git directory; bare repositories without one and linked worktrees of `--separate-git-dir` repositories fail
- `resolve_worktree_target()`: Resolve a removal target (`.`, branch name, worktree name, or path) to a canonical worktree path
- `ambiguous_name_error()`: Error listing the worktrees a name matches, with their branches
- `parse_all_worktrees()`: Parse `git worktree list --porcelain` output
- `find_worktree_by_branch()`: Locate worktree path by branch name

### Configuration Schema

The global configuration accepts all sections below. Local `.ofsht.toml` accepts
only `worktree` and `hooks`. Both hook sections support `run`, `copy`, and `link`;
delete hooks run before Git removes the worktree. Link entries are path lists and
use the same relative path in the main repository and the target worktree.

```toml
[worktree]
dir = "../{repo}-worktrees/{branch}"

[hooks.create]
run = ["command1", "command2"]  # Shell commands
copy = ["file1", "file2"]       # Files to copy
link = ["path"]

[hooks.delete]
run = ["command1"]

[integration.zoxide]
enabled = true  # Default: true (only available in global config)

[integration.fzf]
enabled = true  # Default: true (only available in global config)
options = ["--height=50%", "--border"]  # Additional fzf command-line options

[integration.tmux]
behavior = "auto"   # "auto" (flag-based, default), "always", "never"
create = "window"   # "window" (default), "pane"
open = "window"     # Default mode for `ofsht open`: "window" or "pane"
close_on_rm = false
```

## Development Philosophy

This project follows **t_wada's philosophy**:
- **TDD**: Write tests first, then minimal implementation
- **Small steps**: Incremental changes with test verification
- **YAGNI**: Only implement what's needed now
- **Quality built-in**: All checks must pass before committing (`just check`)

### Testing Strategy

- Each module has a `#[cfg(test)]` section with unit tests
- Test-first development: write test, see it fail, implement, see it pass
- Mock external dependencies (e.g., `MockZoxideClient` in `integrations/zoxide.rs`)
- Integration tests verify actual git and zoxide commands work
- Shell completion tests (`tests/completions.rs`): smoke tests that verify generation succeeds and basic commands are present

### Clippy Configuration

Strict linting is enabled in `Cargo.toml`:
```toml
[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
nursery = { level = "warn", priority = -1 }
```

Common allowed lints in code:
- `#[allow(clippy::literal_string_with_formatting_args)]` for path templates
- `#[allow(clippy::missing_const_for_fn)]` is fixed by making functions `const`

## Project Status

Current phase: **v0.2.0 Development**

Completed:
- ✅ Phase 0: CLI framework setup
- ✅ Phase 1: Basic operations (add, ls, cd, rm)
- ✅ Phase 2: Hook functionality
- ✅ Phase 3: `ofsht init` command to generate config templates
- ✅ Phase 4: zoxide integration
- ✅ Phase 5: Shell completion generation (Bash, Zsh, Fish)
- ✅ v0.2.0: Breaking changes (path template, repo root resolution, XDG config)

Remaining:
- 🚀 Phase 6: crates.io release

## Important Implementation Notes

### Platform-Specific Code

Symlink creation differs between Unix and Windows (`hooks.rs`):
- Unix: `std::os::unix::fs::symlink`
- Windows: `symlink_dir` vs `symlink_file` based on source type

### Error Handling

Uses `anyhow::Result` throughout with `.context()` for error context:
```rust
.with_context(|| format!("Failed to read config file: {}", path.display()))?
```

Diagnostics go to stderr through `stderrln!` (`src/output.rs`), which ignores write failures. `eprintln!` panics (exit 101) when stderr is a closed pipe, so `clippy.toml` disallows it, along with `print!` and `println!` (stdout goes through `write_stdout`).

### Git Integration

All git operations use `std::process::Command` with:
- `.output()` to capture stdout/stderr
- Status code checking
- UTF8 conversion with `String::from_utf8_lossy`

### zoxide Integration Timing

zoxide registration happens **after** hooks execute to ensure the worktree is fully set up (dependencies installed, etc.) before it appears in zoxide's database.

### Shell Completion

Uses `clap_complete` dynamic completion driven by the `COMPLETE` environment variable:
- Supported shells: Bash, Zsh, Fish
- `main.rs` calls `CompleteEnv::with_factory(Cli::command)` before parsing, with the adapters in `shell_completion.rs` that hide flag candidates until the current word starts with `-`
- Value candidates come from `ArgValueCompleter` functions in `cli.rs` (branches, refs, worktree names)
- `ofsht completion <shell>` (`commands/completion.rs`) only prints the setup line, such as `source <(COMPLETE=bash ofsht)`; invalid shell names return an error listing the supported shells

### Start Point for Worktree Creation

The `add` command accepts an optional `start_point` argument:
- Syntax: `ofsht add <branch> [start-point]`
- Start point can be: branch name, tag, commit hash, or relative commit (e.g., `HEAD~3`)
- If omitted, defaults to the HEAD of the worktree the command runs in; relative start points such as `HEAD~3` are read in that worktree too
- Examples:
  - `ofsht add feature` → creates from HEAD
  - `ofsht add feature develop` → creates from develop branch
  - `ofsht add feature v1.0.0` → creates from tag v1.0.0
  - `ofsht add feature origin/main` → creates from remote branch
- Implementation: Creates a new branch with `git branch -- <branch> [start-point]`, then runs `git worktree add <path> <branch>`; when that fails, the branch is deleted again unless a worktree holds it or it moved. An unborn repository keeps `git worktree add -b <branch> <path>`
- Error handling: Git validates the start point and returns errors for invalid refs

### Shell Integration (wtp-style)

**Architecture**: The `shell-init` subcommand generates shell-specific wrapper functions that intercept `cd`, `add`, `switch`, and `rm` subcommands for automatic directory changing.

**Technical Constraint**: Rust binaries cannot change the parent shell's current directory due to process isolation. The shell integration solves this by generating wrapper functions that:
1. Call the `ofsht` binary via `command ofsht` (to avoid infinite recursion)
2. Capture the output (path) to stdout
3. Execute `cd` in the shell process itself

**Implementation** (`commands/shell_init.rs`):
- `cmd_shell_init(shell: &str)` - Returns shell-specific wrapper script
- Templates stored in `templates/` directory
- Uses `include_str!()` macro to embed templates at compile time
- Supported shells: bash, zsh, fish

**Template Structure** (`templates/*.{sh,fish}`):
The wrappers find the subcommand after known global options (`--color VALUE`,
`--color=VALUE`, `-v`, `--verbose`) without changing the original arguments. Help
and version requests before `--` pass through to the binary. Only navigation
commands capture stdout and change directory; all other commands and unknown
leading options are left to clap. Arguments after `--` are positional data.

**Key Design Decisions**:
- **wtp-style wrapping**: All `ofsht` commands go through the wrapper function (not separate `ofsht_cd` / `ofsht_add` functions like zoxide)
- **POSIX compatibility**: Uses `command` keyword to call the binary, avoiding function shadowing issues
- **`cd --` usage**: Protects against paths starting with `-`
- **Empty check**: Verifies output before attempting `cd` to handle errors gracefully
- **Error propagation**: Preserves exit codes with `|| return $?`

**User Experience**:
```bash
# Setup (one-time)
eval "$(ofsht shell-init bash)"

# After setup, seamless navigation
ofsht add feature    # Creates and navigates
ofsht cd feature     # Navigates to existing worktree
ofsht switch other --in slot-1 # Reuses a clean linked worktree and navigates
ofsht rm .           # Removes current worktree and returns to main
ofsht rm feature     # Removes specified worktree (no directory change)
ofsht ls             # Normal operation (no directory change)
```

**Shell-Specific Differences**:
- **Bash/Zsh**: Nearly identical, uses `[[ ]]` conditionals and `local` variables
- **Fish**: Uses `test` command, `set -l` for local variables, `function...end` syntax

**Testing**: `tests/shell_wrappers.rs` executes generated wrappers in Bash, Zsh, and
Fish with isolated configuration. All three shells are provided by the Nix dev
shell. See docs/TEST.md for direct verification steps.

## CI/CD Workflows

### Release Workflow (`.github/workflows/release.yaml`)

The release workflow uses **release-plz** to automate Rust crate releases with GitHub App authentication.

**Architecture**:
1. **release-plz-pr** job: Creates/updates release PR with changelog
2. **release-plz-release** job: Publishes release when PR is merged to main
3. **build-binaries** job: Builds cross-platform binaries and attaches to release

**Authentication**:
- Uses GitHub App token instead of PAT for better security and control
- Both `release-plz-pr` and `release-plz-release` jobs generate short-lived tokens via `actions/create-github-app-token`
- Required secrets/vars:
  - `vars.OFSHT_APP_ID`: GitHub App ID
  - `secrets.OFSHT_APP_PRIVATE_KEY`: GitHub App private key
  - `secrets.CARGO_REGISTRY_TOKEN`: crates.io API token
- GitHub App permissions required:
  - Repository permissions → Contents: Read and write
  - Repository permissions → Pull requests: Read and write
  - Repository permissions → Metadata: Read-only (automatic)

**Critical Configuration**:
- **Action version consistency**: Both PR and release jobs MUST use the same `release-plz/action` version (currently `v0.5.118`)
  - Older versions (e.g., `v0.5.101`) have different Git authentication behavior and may fail
  - The action internally handles Git credential configuration when provided with a GitHub App token
- **Checkout settings**: Use `persist-credentials: false` for security (the action manages its own authentication)
- **SHA pinning**: All external actions are SHA-pinned for supply chain security

**Common Issues**:
- Git authentication failures: Ensure both jobs use the same action version and GitHub App token is properly configured
- Permission errors: Verify GitHub App has required permissions and is installed on the repository
- Release draft not created: Check `release-plz.toml` has `git_release_enable = true` and `git_release_draft = true`

**Testing CI Changes**:
- Use `gh` CLI to inspect workflow runs: `gh run view <run-id>`
- Check job logs: `gh run view <run-id> --job=<job-id>`
- Verify GitHub App installation: Settings → GitHub Apps → Installed GitHub Apps

### Commit Message Convention

This project uses [Conventional Commits](https://www.conventionalcommits.org/):
- `feat:` - New features
- `fix:` - Bug fixes
- `docs:` - Documentation changes
- `refactor:` - Code refactoring
- `test:` - Test additions/modifications
- `chore:` - Maintenance tasks
- `ci:` - CI/CD workflow changes
- `perf:` - Performance improvements

## Language Policy

### Documentation & Code
- All documentation files (README.md, CONTRIBUTING.md, docs/TEST.md, etc.) must be in English
- All code comments and docstrings must be in English
- All error messages and user-facing text must be in English
- All commit messages must be in English
- Use clear, concise technical writing matching this document's style

### Agent Interactions
- Match the user's language in conversations
- If user writes in Japanese, respond in Japanese
- If user writes in English, respond in English
- Keep code/documentation references in English regardless of conversation language
