# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.2] - 2026-12-22

### CI/CD

- Install upstream Nix so the Nix store cache can be restored ([#238](https://github.com/wadackel/ofsht/pull/238))


### Documentation

- State the Git 2.36 minimum and name it when worktree list -z is rejected ([#241](https://github.com/wadackel/ofsht/pull/241))

- Describe dynamic shell completion in AGENTS.md ([#223](https://github.com/wadackel/ofsht/pull/223))


### Fixed

- Ignore write failures on stderr instead of panicking ([#245](https://github.com/wadackel/ofsht/pull/245))

- Take the repository lock in add and create ([#244](https://github.com/wadackel/ofsht/pull/244))

- Serialize concurrent switch and rm with a repository lock ([#239](https://github.com/wadackel/ofsht/pull/239))

- Validate add/create branch names and drop the branch a failed add created ([#230](https://github.com/wadackel/ofsht/pull/230))

- Remove the empty parent directories of a nested worktree in rm ([#237](https://github.com/wadackel/ofsht/pull/237))

- Name am, rebase-held branches and absent branches correctly in rm ([#236](https://github.com/wadackel/ofsht/pull/236))

- Tell switch refusals apart and name what blocks a switch ([#235](https://github.com/wadackel/ofsht/pull/235))

- Stop the fzf stub tests from swapping PATH under parallel tests ([#234](https://github.com/wadackel/ofsht/pull/234))

- Read worktree paths containing a newline whole ([#233](https://github.com/wadackel/ofsht/pull/233))

- Detect installed tmux in init and drop the --no-tmux hint from open ([#231](https://github.com/wadackel/ofsht/pull/231))

- Reject unknown config keys and invalid worktree.dir values ([#229](https://github.com/wadackel/ofsht/pull/229))

- Align ls and fzf columns by display width and say 'just now' for fresh commits ([#228](https://github.com/wadackel/ofsht/pull/228))

- Skip dangling symlinks when copying a directory ([#227](https://github.com/wadackel/ofsht/pull/227))

- Order worktree completion like ls and drop @ where main is refused ([#224](https://github.com/wadackel/ofsht/pull/224))

- Keep fzf pickers interactive despite user fzf options ([#225](https://github.com/wadackel/ofsht/pull/225))

- Silence toolchain override warning in just install ([#196](https://github.com/wadackel/ofsht/pull/196))

- List worktrees in natural order ([#195](https://github.com/wadackel/ofsht/pull/195))


### Miscellaneous

- Release v0.8.2 ([#194](https://github.com/wadackel/ofsht/pull/194))

- Release v0.8.1 ([#193](https://github.com/wadackel/ofsht/pull/193))


### Performance

- Inspect only the worktrees cd and switch read ([#232](https://github.com/wadackel/ofsht/pull/232))

- Speed up worktree status inspection ([#226](https://github.com/wadackel/ofsht/pull/226))


### Testing

- Wait for tmux panes to reach their directory before reading it ([#243](https://github.com/wadackel/ofsht/pull/243))

- Run completion tests in a temporary repository ([#242](https://github.com/wadackel/ofsht/pull/242))


## [0.8.2] - 2026-12-21

### CI/CD

- Install upstream Nix so the Nix store cache can be restored ([#238](https://github.com/wadackel/ofsht/pull/238))


### Documentation

- State the Git 2.36 minimum and name it when worktree list -z is rejected ([#241](https://github.com/wadackel/ofsht/pull/241))

- Describe dynamic shell completion in AGENTS.md ([#223](https://github.com/wadackel/ofsht/pull/223))


### Fixed

- Ignore write failures on stderr instead of panicking ([#245](https://github.com/wadackel/ofsht/pull/245))

- Take the repository lock in add and create ([#244](https://github.com/wadackel/ofsht/pull/244))

- Serialize concurrent switch and rm with a repository lock ([#239](https://github.com/wadackel/ofsht/pull/239))

- Validate add/create branch names and drop the branch a failed add created ([#230](https://github.com/wadackel/ofsht/pull/230))

- Remove the empty parent directories of a nested worktree in rm ([#237](https://github.com/wadackel/ofsht/pull/237))

- Name am, rebase-held branches and absent branches correctly in rm ([#236](https://github.com/wadackel/ofsht/pull/236))

- Tell switch refusals apart and name what blocks a switch ([#235](https://github.com/wadackel/ofsht/pull/235))

- Stop the fzf stub tests from swapping PATH under parallel tests ([#234](https://github.com/wadackel/ofsht/pull/234))

- Read worktree paths containing a newline whole ([#233](https://github.com/wadackel/ofsht/pull/233))

- Detect installed tmux in init and drop the --no-tmux hint from open ([#231](https://github.com/wadackel/ofsht/pull/231))

- Reject unknown config keys and invalid worktree.dir values ([#229](https://github.com/wadackel/ofsht/pull/229))

- Align ls and fzf columns by display width and say 'just now' for fresh commits ([#228](https://github.com/wadackel/ofsht/pull/228))

- Skip dangling symlinks when copying a directory ([#227](https://github.com/wadackel/ofsht/pull/227))

- Order worktree completion like ls and drop @ where main is refused ([#224](https://github.com/wadackel/ofsht/pull/224))

- Keep fzf pickers interactive despite user fzf options ([#225](https://github.com/wadackel/ofsht/pull/225))

- Silence toolchain override warning in just install ([#196](https://github.com/wadackel/ofsht/pull/196))

- List worktrees in natural order ([#195](https://github.com/wadackel/ofsht/pull/195))


### Miscellaneous

- Release v0.8.1 ([#193](https://github.com/wadackel/ofsht/pull/193))


### Performance

- Inspect only the worktrees cd and switch read ([#232](https://github.com/wadackel/ofsht/pull/232))

- Speed up worktree status inspection ([#226](https://github.com/wadackel/ofsht/pull/226))


### Testing

- Wait for tmux panes to reach their directory before reading it ([#243](https://github.com/wadackel/ofsht/pull/243))

- Run completion tests in a temporary repository ([#242](https://github.com/wadackel/ofsht/pull/242))


## [0.8.1] - 2026-11-04

### Added

- Switch branches in reusable worktrees ([#191](https://github.com/wadackel/ofsht/pull/191))

- Expose worktree state and structured listings ([#190](https://github.com/wadackel/ofsht/pull/190))

- Target sync operations and report actual outcomes ([#182](https://github.com/wadackel/ofsht/pull/182))

- Add --detach to create a worktree without a branch ([#178](https://github.com/wadackel/ofsht/pull/178))

- Add rm --dry-run to show the removal plan without changing anything ([#173](https://github.com/wadackel/ofsht/pull/173))

- Delete branches safely by default and add branch flags ([#116](https://github.com/wadackel/ofsht/pull/116))


### CI/CD

- Fix zizmor findings and add zizmor check to CI ([#114](https://github.com/wadackel/ofsht/pull/114))


### Dependencies

- Refresh Cargo lockfile ([#192](https://github.com/wadackel/ofsht/pull/192))


### Documentation

- Align configuration examples with the parser ([#183](https://github.com/wadackel/ofsht/pull/183))

- Drop the CLAUDE.md symlink in favor of AGENTS.md ([#115](https://github.com/wadackel/ofsht/pull/115))


### Fixed

- Preserve help and global options in shell wrappers ([#189](https://github.com/wadackel/ofsht/pull/189))

- Scope tmux opening and worktree cleanup ([#188](https://github.com/wadackel/ofsht/pull/188))

- Inherit configuration fields and expand home templates ([#187](https://github.com/wadackel/ofsht/pull/187))

- Improve missing-worktree hints and handle closed output pipes ([#186](https://github.com/wadackel/ofsht/pull/186))

- Preserve picker paths and reject empty noninteractive input ([#185](https://github.com/wadackel/ofsht/pull/185))

- Preserve worktree files when syncing hooks ([#184](https://github.com/wadackel/ofsht/pull/184))

- Exclude metadata and other worktrees from hook globs ([#181](https://github.com/wadackel/ofsht/pull/181))

- Expose hook context and propagate setup failures ([#180](https://github.com/wadackel/ofsht/pull/180))

- Refresh and reuse pull request branches safely ([#179](https://github.com/wadackel/ofsht/pull/179))

- Do not make a differently named remote start point the upstream ([#177](https://github.com/wadackel/ofsht/pull/177))

- Start a new branch from the worktree the command runs in ([#176](https://github.com/wadackel/ofsht/pull/176))

- Refuse to create a worktree inside, around, or on top of another ([#175](https://github.com/wadackel/ofsht/pull/175))

- Point add to the worktree that already has the branch checked out ([#174](https://github.com/wadackel/ofsht/pull/174))

- Refuse to remove worktrees with unreachable commits or an operation in progress ([#172](https://github.com/wadackel/ofsht/pull/172))

- Match add branch names against local branches only ([#171](https://github.com/wadackel/ofsht/pull/171))

- Check every rm target before any hook runs and add --force ([#170](https://github.com/wadackel/ofsht/pull/170))

- Keep the default branch and clean up the creation branch in rm ([#169](https://github.com/wadackel/ofsht/pull/169))

- Locate the main worktree by repository layout ([#168](https://github.com/wadackel/ofsht/pull/168))

- Detect the current worktree with git rev-parse --show-toplevel ([#167](https://github.com/wadackel/ofsht/pull/167))

- Reject names that match several worktrees and resolve cd to the main path ([#166](https://github.com/wadackel/ofsht/pull/166))

- Resolve worktree names from worktree.dir and restore cd main ([#118](https://github.com/wadackel/ofsht/pull/118))


### Miscellaneous

- Release v0.8.1 ([#113](https://github.com/wadackel/ofsht/pull/113))

- Lock workflow actions with actions.lock ([#117](https://github.com/wadackel/ofsht/pull/117))


## [0.8.1] - 2026-11-04

### Added

- Switch branches in reusable worktrees ([#191](https://github.com/wadackel/ofsht/pull/191))

- Expose worktree state and structured listings ([#190](https://github.com/wadackel/ofsht/pull/190))

- Target sync operations and report actual outcomes ([#182](https://github.com/wadackel/ofsht/pull/182))

- Add --detach to create a worktree without a branch ([#178](https://github.com/wadackel/ofsht/pull/178))

- Add rm --dry-run to show the removal plan without changing anything ([#173](https://github.com/wadackel/ofsht/pull/173))

- Delete branches safely by default and add branch flags ([#116](https://github.com/wadackel/ofsht/pull/116))


### CI/CD

- Fix zizmor findings and add zizmor check to CI ([#114](https://github.com/wadackel/ofsht/pull/114))


### Dependencies

- Refresh Cargo lockfile ([#192](https://github.com/wadackel/ofsht/pull/192))


### Documentation

- Align configuration examples with the parser ([#183](https://github.com/wadackel/ofsht/pull/183))

- Drop the CLAUDE.md symlink in favor of AGENTS.md ([#115](https://github.com/wadackel/ofsht/pull/115))


### Fixed

- Preserve help and global options in shell wrappers ([#189](https://github.com/wadackel/ofsht/pull/189))

- Scope tmux opening and worktree cleanup ([#188](https://github.com/wadackel/ofsht/pull/188))

- Inherit configuration fields and expand home templates ([#187](https://github.com/wadackel/ofsht/pull/187))

- Improve missing-worktree hints and handle closed output pipes ([#186](https://github.com/wadackel/ofsht/pull/186))

- Preserve picker paths and reject empty noninteractive input ([#185](https://github.com/wadackel/ofsht/pull/185))

- Preserve worktree files when syncing hooks ([#184](https://github.com/wadackel/ofsht/pull/184))

- Exclude metadata and other worktrees from hook globs ([#181](https://github.com/wadackel/ofsht/pull/181))

- Expose hook context and propagate setup failures ([#180](https://github.com/wadackel/ofsht/pull/180))

- Refresh and reuse pull request branches safely ([#179](https://github.com/wadackel/ofsht/pull/179))

- Do not make a differently named remote start point the upstream ([#177](https://github.com/wadackel/ofsht/pull/177))

- Start a new branch from the worktree the command runs in ([#176](https://github.com/wadackel/ofsht/pull/176))

- Refuse to create a worktree inside, around, or on top of another ([#175](https://github.com/wadackel/ofsht/pull/175))

- Point add to the worktree that already has the branch checked out ([#174](https://github.com/wadackel/ofsht/pull/174))

- Refuse to remove worktrees with unreachable commits or an operation in progress ([#172](https://github.com/wadackel/ofsht/pull/172))

- Match add branch names against local branches only ([#171](https://github.com/wadackel/ofsht/pull/171))

- Check every rm target before any hook runs and add --force ([#170](https://github.com/wadackel/ofsht/pull/170))

- Keep the default branch and clean up the creation branch in rm ([#169](https://github.com/wadackel/ofsht/pull/169))

- Locate the main worktree by repository layout ([#168](https://github.com/wadackel/ofsht/pull/168))

- Detect the current worktree with git rev-parse --show-toplevel ([#167](https://github.com/wadackel/ofsht/pull/167))

- Reject names that match several worktrees and resolve cd to the main path ([#166](https://github.com/wadackel/ofsht/pull/166))

- Resolve worktree names from worktree.dir and restore cd main ([#118](https://github.com/wadackel/ofsht/pull/118))


### Miscellaneous

- Lock workflow actions with actions.lock ([#117](https://github.com/wadackel/ofsht/pull/117))


## [0.8.0] - 2026-05-05

### Build

- Replace mise with nix dev shell ([#110](https://github.com/wadackel/ofsht/pull/110))


### Changed

- Resolve remaining dead-code abstractions and Step 1/9 follow-ups (Step 10) ([#109](https://github.com/wadackel/ofsht/pull/109))

- Split parse-only DTOs and surface parse errors ([#108](https://github.com/wadackel/ofsht/pull/108))

- Introduce OpenMode and route shellouts through TmuxLauncher ([#107](https://github.com/wadackel/ofsht/pull/107))

- Introduce CommandContext to consolidate handler boilerplate ([#106](https://github.com/wadackel/ofsht/pull/106))

- Unify add and create worktree creation flows ([#105](https://github.com/wadackel/ofsht/pull/105))

- Split path utils and table formatter into dedicated modules ([#104](https://github.com/wadackel/ofsht/pull/104))

- Split hooks.rs into hooks/ submodule ([#103](https://github.com/wadackel/ofsht/pull/103))

- Route all git ops through GitClient and connect WorktreeService ([#102](https://github.com/wadackel/ofsht/pull/102))

- Unify worktree porcelain parsers into WorktreeList ([#101](https://github.com/wadackel/ofsht/pull/101))

- Redistribute 48 tests from main.rs to owning modules ([#100](https://github.com/wadackel/ofsht/pull/100))


### Documentation

- Add ofsht AgentSkill ([#112](https://github.com/wadackel/ofsht/pull/112))

- Move agent instructions to AGENTS


## [0.7.0] - 2026-05-03

### Added

- Read positional arguments from stdin when piped ([#98](https://github.com/wadackel/ofsht/pull/98))


## [0.6.2] - 2026-04-24

### Added

- Hide flag candidates until the user types `-` ([#87](https://github.com/wadackel/ofsht/pull/87))


### Dependencies

- Update cargo dependencies (patch & minor) ([#81](https://github.com/wadackel/ofsht/pull/81))

- Update github-actions (official) ([#86](https://github.com/wadackel/ofsht/pull/86))


### Fixed

- Update rust crate toml to v1 ([#83](https://github.com/wadackel/ofsht/pull/83))

- Update rust crate dirs to v6 ([#82](https://github.com/wadackel/ofsht/pull/82))


## [0.6.1] - 2026-04-03

### Dependencies

- Update github-actions (third-party) ([#79](https://github.com/wadackel/ofsht/pull/79))

- Pin dependencies ([#80](https://github.com/wadackel/ofsht/pull/80))


### Fixed

- Add relative path resolution for worktree directory names ([#84](https://github.com/wadackel/ofsht/pull/84))


## [0.6.0] - 2026-03-22

### Added

- Unify rm/sync/create TUI with shared MultiProgress ([#76](https://github.com/wadackel/ofsht/pull/76))


### Changed

- Standardize output indent hierarchy and add create/add spinners ([#77](https://github.com/wadackel/ofsht/pull/77))


## [0.5.2] - 2026-03-20

### Fixed

- Add actions write permission for homebrew tap workflow dispatch ([#74](https://github.com/wadackel/ofsht/pull/74))


## [0.5.1] - 2026-03-20

### CI/CD

- Auto-merge homebrew tap PR after release ([#70](https://github.com/wadackel/ofsht/pull/70))


### Documentation

- Regenerate quick-start demo GIF ([#71](https://github.com/wadackel/ofsht/pull/71))


### Fixed

- Resolve pure GitHub issues in `add` command ([#72](https://github.com/wadackel/ofsht/pull/72))


## [0.5.0] - 2026-03-20

### Added

- Unify hook output style and fix spinner rendering ([#67](https://github.com/wadackel/ofsht/pull/67))

- Make hook execution non-blocking for add/rm/create commands ([#66](https://github.com/wadackel/ofsht/pull/66))


### Dependencies

- Update actions/cache action to v5.0.4 ([#62](https://github.com/wadackel/ofsht/pull/62))

- Update actions/create-github-app-token action to v3 ([#63](https://github.com/wadackel/ofsht/pull/63))

- Update jdx/mise-action action to v4 ([#61](https://github.com/wadackel/ofsht/pull/61))


### Miscellaneous

- Update SHA-pinned version comment to v3.0.0 ([#68](https://github.com/wadackel/ofsht/pull/68))


## [0.4.1] - 2026-03-18

### Dependencies

- Update actions/download-artifact action to v8.0.1 ([#60](https://github.com/wadackel/ofsht/pull/60))


### Fixed

- Prevent SIGKILL of hook commands by avoiding piped stdio ([#64](https://github.com/wadackel/ofsht/pull/64))


## [0.4.0] - 2026-03-09

### Added

- Add `ofsht open` command to open all worktrees in tmux ([#58](https://github.com/wadackel/ofsht/pull/58))


### Documentation

- Add fzf display format details to CLAUDE.md ([#57](https://github.com/wadackel/ofsht/pull/57))


## [0.3.1] - 2026-03-08

### Added

- Enhance worktree display with name column and aligned formatting ([#55](https://github.com/wadackel/ofsht/pull/55))


### Dependencies

- Update github-actions (third-party) ([#50](https://github.com/wadackel/ofsht/pull/50))

- Update github-actions (official) (major) ([#49](https://github.com/wadackel/ofsht/pull/49))


### Miscellaneous

- Release v0.3.0 ([#53](https://github.com/wadackel/ofsht/pull/53))


## [0.3.0] - 2026-03-05

### Added

- Add ofsht sync command to re-apply hooks to existing worktrees ([#51](https://github.com/wadackel/ofsht/pull/51))


### Documentation

- Add subcommand checklist and CLI argument convention to CLAUDE.md ([#52](https://github.com/wadackel/ofsht/pull/52))


### Miscellaneous

- Release v0.3.0 ([#48](https://github.com/wadackel/ofsht/pull/48))

- Release v0.2.1 ([#47](https://github.com/wadackel/ofsht/pull/47))


## [0.3.0] - 2026-03-05

### Added

- Add ofsht sync command to re-apply hooks to existing worktrees ([#51](https://github.com/wadackel/ofsht/pull/51))


### Documentation

- Add subcommand checklist and CLI argument convention to CLAUDE.md ([#52](https://github.com/wadackel/ofsht/pull/52))


### Miscellaneous

- Release v0.2.1 ([#47](https://github.com/wadackel/ofsht/pull/47))


## [0.2.1] - 2026-02-20

### Dependencies

- Update release-plz/action action to v0.5.127 ([#44](https://github.com/wadackel/ofsht/pull/44))

- Update github-actions (official) ([#41](https://github.com/wadackel/ofsht/pull/41))

- Update github-actions (third-party) ([#42](https://github.com/wadackel/ofsht/pull/42))


### Fixed

- Update cargo dependencies (patch & minor) ([#46](https://github.com/wadackel/ofsht/pull/46))

- Prevent glob * from matching across path separators in hook symlink/copy ([#45](https://github.com/wadackel/ofsht/pull/45))


### Miscellaneous

- Release v0.2.1 ([#43](https://github.com/wadackel/ofsht/pull/43))


## [0.2.1] - 2026-02-20

### Dependencies

- Update release-plz/action action to v0.5.127 ([#44](https://github.com/wadackel/ofsht/pull/44))

- Update github-actions (official) ([#41](https://github.com/wadackel/ofsht/pull/41))

- Update github-actions (third-party) ([#42](https://github.com/wadackel/ofsht/pull/42))


### Fixed

- Update cargo dependencies (patch & minor) ([#46](https://github.com/wadackel/ofsht/pull/46))

- Prevent glob * from matching across path separators in hook symlink/copy ([#45](https://github.com/wadackel/ofsht/pull/45))


## [0.2.0] - 2025-12-14

### Added

- Add relative path support for ls/cd/completion ([#38](https://github.com/wadackel/ofsht/pull/38))


### Dependencies

- Update github-actions (official) (major) ([#36](https://github.com/wadackel/ofsht/pull/36))

- Update release-plz/action action to v0.5.120 ([#34](https://github.com/wadackel/ofsht/pull/34))

- Update github-actions (official) ([#32](https://github.com/wadackel/ofsht/pull/32))

- Update github-actions (official) (major) ([#28](https://github.com/wadackel/ofsht/pull/28))

- Update dependency ubuntu to v24 ([#29](https://github.com/wadackel/ofsht/pull/29))

- Update github-actions (third-party) ([#25](https://github.com/wadackel/ofsht/pull/25))

- Update actions/upload-artifact action to v4.6.2 ([#24](https://github.com/wadackel/ofsht/pull/24))


### Documentation

- Update quick-start demo animation ([#39](https://github.com/wadackel/ofsht/pull/39))

- Update Homebrew tap authentication documentation ([#30](https://github.com/wadackel/ofsht/pull/30))


### Fixed

- Resolve tilde path expansion issue in shell integration ([#37](https://github.com/wadackel/ofsht/pull/37))


## [0.1.11] - 2025-11-29

### CI/CD

- Migrate to crates.io Trusted Publishing (OIDC) ([#27](https://github.com/wadackel/ofsht/pull/27))


### Miscellaneous

- Migrate Renovate config to JSON5 format with enhanced security ([#22](https://github.com/wadackel/ofsht/pull/22))


## [0.1.10] - 2025-11-24

### CI/CD

- Fix workflow run detection in Homebrew tap update job ([#20](https://github.com/wadackel/ofsht/pull/20))


## [0.1.9] - 2025-11-24

### CI/CD

- Resolve release-plz authentication failure with GitHub App token ([#18](https://github.com/wadackel/ofsht/pull/18))


## [0.1.8] - 2025-11-24

### Changed

- Implement environment-aware config template generation ([#17](https://github.com/wadackel/ofsht/pull/17))

- Replace third-party rust-toolchain action with composite action ([#14](https://github.com/wadackel/ofsht/pull/14))


### Documentation

- Add emojis to Features section for better visual clarity ([#16](https://github.com/wadackel/ofsht/pull/16))

- Add mise installation support via ubi backend ([#15](https://github.com/wadackel/ofsht/pull/15))


### Fixed

- Correct commit_parsers to avoid false breaking changes

- Restore global git credentials (required for this environment)

- Add global git credentials for release-plz operations

- Configure global git credentials for release-plz

- Enable persist-credentials for release-plz git operations

- Configure git credentials for release-plz push

- Update release-plz/action to v0.5.101 for GitHub App support

- Use GitHub App token for release PR creation


### Miscellaneous

- Test minimal configuration matching official release-plz

- Add explicit permissions to GitHub App token generation

- Align release-plz workflow with official best practices

- Set persist-credentials to false for security best practice

- Enable persist-credentials for release-plz git operations

- Migrate from PAT to GitHub App authentication ([#10](https://github.com/wadackel/ofsht/pull/10))


## [0.1.7] - 2025-11-23

### Breaking Changes

- Update workflow filename reference to update.yaml


## [0.1.6] - 2025-11-23

### Breaking Changes

- Update workflow filename to update-formula.yaml


## [0.1.5] - 2025-11-23

### Breaking Changes

- Enable crates.io installation instructions

- Update Homebrew installation and release documentation

- Monitor Homebrew tap workflow completion

- Add Homebrew tap auto-update on release


## [0.1.4] - 2025-11-23

### Breaking Changes

- Add --repo flag to gh release commands


## [0.1.3] - 2025-11-23

### Breaking Changes

- Use correct output name for release-plz releases


## [0.1.2] - 2025-11-23

### Breaking Changes

- Make badges clickable with relevant links

- Add continue-on-error to cache steps for macOS compatibility


## [0.1.1] - 2025-11-23

### Breaking Changes

- Extract tag from release-plz output instead of git describe


### Changed
- **BREAKING**: Replaced Makefile with justfile for task running
  - **Migration**:
    - Install mise: `brew install mise` (or see [mise installation guide](https://mise.jdx.dev/getting-started.html))
    - Install just: `mise install` (version pinned to 1.43.1 in mise.toml)
    - Use `just check` instead of `make check`
    - See `just --list` for all available commands
  - **Rationale**: Better cross-platform support, improved UX, and local/CI environment parity

### Added
- mise configuration for reproducible development environments
- Dependabot for automated dependency updates of GitHub Actions and Cargo
- Separate fast (`just test`) and CI-equivalent (`just test-ci`) commands
- Support for removing prunable worktrees (directories manually deleted)
  - `ofsht rm` can now remove worktrees even if their directories no longer exist
  - Works with branch names, absolute paths, and relative paths
  - Git marks these as "prunable" and ofsht handles them gracefully

### Security
- GitHub Actions now use SHA-pinned mise-action with fixed mise version (2025.11.5)
- Removed unnecessary `checks: write` permission from CI workflow

## [0.2.0] - TBD

### Changed - BREAKING CHANGES

#### Configuration File Structure Change
- **Breaking**: Configuration file structure has been updated for better clarity
  - **Changes**:
    - `[defaults]` section renamed to `[worktree]`
    - `[zoxide]` configuration is now `[integration.zoxide]` and only available in global config (`~/.config/ofsht/config.toml`)
    - `hooks.delete.copy` removed (use case was unclear)
  - **Migration**: Update your config files:
    ```toml
    # Before (v0.1.x)
    [defaults]
    dir = "../{repo}-worktrees/{branch}"

    [zoxide]
    enabled = true

    # After (v0.2.0)
    [worktree]
    dir = "../{repo}-worktrees/{branch}"

    # Integration config only in global config (~/.config/ofsht/config.toml)
    [integration.zoxide]
    enabled = true
    ```
  - **Reason**: More semantic naming and proper separation of global vs local settings

#### Default Path Template Change
- **Breaking**: Default path template changed from `../worktrees/{repo}/{branch}` to `../{repo}-worktrees/{branch}`
  - **Migration**: If you rely on the default template without a config file, update your `.ofsht.toml`:
    ```toml
    [worktree]
    dir = "../worktrees/{repo}/{branch}"  # Old behavior
    ```
  - **Reason**: Shorter paths with repository name more prominent

#### Relative Path Resolution
- **Breaking**: Relative paths are now resolved from the main repository root instead of the current working directory
  - **Previous behavior**: When running `ofsht add` from within a worktree, relative paths would be resolved from that worktree's location
  - **New behavior**: Relative paths are always resolved from the main repository root, regardless of where the command is executed
  - **Migration**: If you have custom path templates using relative paths, they will now be resolved from the main repo root
  - **Reason**: More predictable behavior when working from within worktrees

#### XDG Config Directory
- **Breaking**: Global config location now follows XDG Base Directory specification on all platforms
  - **Previous behavior**:
    - macOS: `~/Library/Application Support/ofsht/config.toml`
    - Linux: `~/.config/ofsht/config.toml`
  - **New behavior**: All platforms respect `XDG_CONFIG_HOME`
    - If `$XDG_CONFIG_HOME` is set (and absolute): `$XDG_CONFIG_HOME/ofsht/config.toml`
    - Otherwise: `~/.config/ofsht/config.toml`
  - **Migration for macOS users**:
    ```bash
    # If you have a global config, move it to the new location:
    mkdir -p ~/.config/ofsht
    mv ~/Library/Application\ Support/ofsht/config.toml ~/.config/ofsht/config.toml
    ```
  - **Reason**: Consistent configuration location across all platforms

#### `add` Command Behavior Change
- **Breaking**: `ofsht add` now prints absolute path to STDOUT for shell wrapper integration
  - **Previous behavior**: Printed "Created worktree at: ..." to STDOUT
  - **New behavior**: Prints only the absolute worktree path to STDOUT
  - Progress messages and hook output now go to STDERR
  - **Migration**: If you were parsing the output of `ofsht add`, update to parse the absolute path only
  - **Reason**: Enables automatic navigation with shell wrapper (see README for examples)

#### Shell Completion Command Rename
- **Breaking**: `completions` command renamed to `completion` (singular form)
  - **Previous behavior**: `ofsht completions bash`
  - **New behavior**: `ofsht completion bash`
  - **Migration**: Update scripts and documentation to use `ofsht completion` instead of `ofsht completions`
  - **Reason**: Better naming consistency with other CLI tools

### Added

- **`create` command**: New command to create worktrees without automatic navigation
  - `ofsht create <branch>` creates a worktree and keeps you in the current directory
  - Provides user-friendly messages to STDERR
  - Useful when you don't want to navigate immediately
  - `ofsht add <branch>` now outputs path for shell integration
- Integration tests for repository root detection
- Improved error messages when not in a git repository
- Support for bare repositories
- Home-relative path display with `~` for improved readability
  - `ofsht create` now shows `~/repo-worktrees/branch` instead of `/Users/user/repo-worktrees/branch`
  - Hook messages (copy, symlink) also use `~` notation
  - `ofsht ls` and `ofsht cd` remain unchanged (git output and shell compatibility)
- Shell wrapper examples for automatic navigation (Bash, Zsh, Fish)

### Technical Details

- Uses `git rev-parse --git-common-dir` to find main repository (requires Git ≥ 2.5, 2015)
- Path canonicalization for reliable symbolic link handling
- Enhanced test coverage with `assert_cmd` and `assert_fs`
- Introduced trait-based architecture for testability:
  - `GitClient` trait for git operations
  - `HookExecutor` trait for hook execution
  - `ZoxideClient` trait for zoxide integration
- Added `WorktreeService` for coordinated operations with dependency injection
- Separated STDOUT (machine-readable data) and STDERR (human-readable messages)
- Comprehensive unit tests with mock implementations

## [0.1.0] - Initial Release

### Added

- Basic worktree management commands: `add`, `ls`, `cd`, `rm`
- Hook system for worktree creation and deletion
  - Run commands
  - Copy files
  - Create symbolic links
- zoxide integration for quick navigation
- Shell completion generation (Bash, Zsh, Fish)
- Support for custom start points when creating worktrees
- Two-tier configuration system (local `.ofsht.toml` and global config)
- Path template system with `{repo}` and `{branch}` variables

[Unreleased]: https://github.com/wadackel/ofsht/compare/v0.1.0...HEAD
[0.2.0]: https://github.com/wadackel/ofsht/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/wadackel/ofsht/releases/tag/v0.1.0
