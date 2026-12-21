# ofsht Manual Testing Procedures

This document describes the procedures for manually verifying each feature of ofsht.

> [!NOTE]
> **Path Display Conventions:**
> - ofsht displays paths under the home directory using `~` notation
> - This document uses `/tmp` for testing, so examples show absolute paths
> - When testing under your home directory, paths will display as `~/demo-ofsht-worktrees/...`

## Prerequisites

- Rust and cargo installed
- Git 2.36 or later installed
- (Optional) zoxide installed

## Build

```bash
# Release build
cargo build --release

# Binary path after build
# target/release/ofsht
```

## Basic Functionality Verification

### 1. Prepare Test Repository

```bash
cd /tmp
rm -rf demo-ofsht
mkdir demo-ofsht
cd demo-ofsht
git init
git commit --allow-empty -m "Initial commit"
```

### 2. Create Worktree (`ofsht add`)

#### 2-1. Basic Creation (from the current worktree's HEAD)

```bash
# Create new worktree from the HEAD of the worktree you run it in
ofsht add feature-awesome

# Expected output:
# Created worktree at: /private/tmp/demo-ofsht-worktrees/feature-awesome
```

Verify created directory:

```bash
ls -la ../demo-ofsht-worktrees/feature-awesome
```

Invalid names and failed creation:

```bash
ofsht add ''               # Expected: Invalid branch name: ""
ofsht add -- -x            # Expected: Invalid branch name: "-x" (no git usage text)
ofsht add @                # Expected: Invalid branch name: "@"
mkdir -p ../demo-ofsht-worktrees/occupied && touch ../demo-ofsht-worktrees/occupied/file
ofsht add occupied         # Expected: git's "already exists" error
git branch --list occupied # prints nothing: the failed add left no branch
```

#### 2-2. Create with Start Point Branch

First, create a test branch:

```bash
cd /tmp/demo-ofsht
git checkout -b develop
echo "develop branch" > develop.txt
git add develop.txt
git commit -m "Add develop.txt"
git checkout main
```

Create worktree with start point:

```bash
# Create new feature branch from develop branch
ofsht add feature-from-develop develop

# Expected output:
# Created worktree at: /private/tmp/demo-ofsht-worktrees/feature-from-develop

# Verify: develop.txt should exist
ls ../demo-ofsht-worktrees/feature-from-develop/
cat ../demo-ofsht-worktrees/feature-from-develop/develop.txt
```

#### 2-3. Create from Remote Branch

```bash
# Assuming remote branch (use local branch as substitute for testing)
ofsht add feature-from-remote origin/main
# Expected: no upstream (the remote branch has another name)
git rev-parse --abbrev-ref feature-from-remote@{upstream}   # fails: no upstream configured
# Or from local branch:
ofsht add feature-from-local main
```

#### 2-3b. Create a Detached Worktree

```bash
ofsht create --detach slot-1 main
# Expected: ../demo-ofsht-worktrees/slot-1 on a detached HEAD at main, and no branch slot-1
git -C ../demo-ofsht-worktrees/slot-1 symbolic-ref -q HEAD || echo detached
git branch --list slot-1   # prints nothing
ofsht create --detach ''   # Expected: Invalid worktree name
```

#### 2-4. Create from Tag

```bash
# Create tag
cd /tmp/demo-ofsht
git tag v1.0.0
git checkout main

# Create worktree from tag
ofsht add release-prep v1.0.0

# Verify
cd ../demo-ofsht-worktrees/release-prep
git log --oneline -1
```

#### 2-5. Create from Relative Commit

```bash
# Create from 3 commits before HEAD
ofsht add feature-old-commit HEAD~3

# Or from specific commit hash
# ofsht add feature-specific abc123
```

#### 2-6. Error Case: Non-existent Branch

```bash
# Specify non-existent branch
ofsht add feature-invalid does-not-exist

# Expected behavior:
# Git error message is displayed
# Error: git worktree add failed: ...
```

#### 2-7. Execute from Within Worktree (Verify Repository Root Resolution)

```bash
# Move to first worktree
cd ../demo-ofsht-worktrees/feature-awesome

# Create new worktree from within this worktree
ofsht add feature-from-worktree

# Expected behavior:
# Relative path is resolved from main repository root, so
# created at ../demo-ofsht-worktrees/feature-from-worktree

# Verify
ls -la ../feature-from-worktree

# Return to main repository
cd /tmp/demo-ofsht
```

### 3. List Worktrees (`ofsht ls`)

```bash
ofsht ls

# Expected output:
# /private/tmp/demo-ofsht                            <commit> [main]
# /private/tmp/demo-ofsht-worktrees/feature-awesome  <commit> [feature-awesome]
```

### 4. Navigate to Worktree (`ofsht cd`)

```bash
# Get worktree path
ofsht cd feature-awesome

# Expected output:
# /private/tmp/demo-ofsht-worktrees/feature-awesome

# To actually navigate
cd $(ofsht cd feature-awesome)
pwd
```

#### 4-1. Worktree Names

```bash
cd /tmp/demo-ofsht

# A worktree whose directory name differs from its branch, and one outside worktree.dir
git worktree add -b feature/login ../demo-ofsht-worktrees/wt1
git worktree add -b fix/typo /private/tmp/demo-ofsht-outside/review

# Expected names: wt1 and review, regardless of the outside worktree
ofsht ls --show-path

# Each prints the worktree path
ofsht cd feature/login
ofsht cd wt1
ofsht cd review
ofsht cd /private/tmp/demo-ofsht-outside/review

# Prints the main worktree path
ofsht cd main
ofsht cd "$(git rev-parse --show-toplevel)"

# Expected: Error: Cannot remove main worktree
ofsht rm main

# Two worktrees outside worktree.dir with the same directory name
git worktree add -b fix/other /private/tmp/demo-ofsht-outside2/review

# Expected: Error: Ambiguous worktree name: review, followed by both paths
ofsht cd review

# A branch named after another worktree's directory
git -C /private/tmp/demo-ofsht-outside2/review switch -c wt1

# Expected: Error: Ambiguous worktree name: wt1, followed by both paths with their branches
ofsht rm wt1
git -C /private/tmp/demo-ofsht-outside2/review switch fix/other
git branch -D wt1

# Clean up
ofsht rm wt1 fix/typo fix/other
```

### 5. Remove Worktree (`ofsht rm`)

Create another worktree before removing:

```bash
# Create worktree for deletion
ofsht add test-delete

# Remove worktree
ofsht rm /private/tmp/demo-ofsht-worktrees/test-delete

# Expected output:
# Removed test-delete
#   Deleted branch: test-delete

# Verify
ofsht ls
```

#### 5-1. Branch Deletion Modes (`--keep-branch` / `--force-branch`)

```bash
# Unmerged branch is kept by default
ofsht add test-unmerged
(cd ../demo-ofsht-worktrees/test-unmerged && git commit --allow-empty -m "Unmerged work")
ofsht rm test-unmerged
# Expected output:
# Removed test-unmerged
#   Kept branch: test-unmerged (not fully merged; use --force-branch to delete)
git branch --list test-unmerged   # Expected: test-unmerged is listed

# --force-branch deletes the unmerged branch
ofsht add test-unmerged
ofsht rm --force-branch test-unmerged
# Expected output includes: Deleted branch: test-unmerged
git branch --list test-unmerged   # Expected: no output

# --keep-branch keeps even a merged branch
ofsht add test-keep
ofsht rm --keep-branch test-keep
# Expected: no "Deleted branch" line
git branch --list test-keep       # Expected: test-keep is listed
git branch -d test-keep

# Both flags together are rejected
ofsht rm --keep-branch --force-branch test-keep
# Expected: error "the argument '--keep-branch' cannot be used with '--force-branch'"
```

#### 5-2. Empty Parent Directories

```bash
ofsht add test-nest/a/b
ofsht add test-nest/keep
ofsht rm test-nest/a/b
ls ../demo-ofsht-worktrees/test-nest
# Expected: only keep (the empty a/ is removed, test-nest/ stays because keep is in it)

ofsht rm test-nest/keep
ls ../demo-ofsht-worktrees
# Expected: no test-nest; demo-ofsht-worktrees itself remains

ofsht add test-nest/dry
ofsht rm --dry-run test-nest/dry
ls ../demo-ofsht-worktrees/test-nest
# Expected: dry is still there
ofsht rm test-nest/dry
```

### 6. Remove Prunable Worktree

Test removing worktrees whose directories have been manually deleted (prunable state).
When a worktree directory is deleted manually, Git marks it as "prunable" and `ofsht rm` can still remove it:

```bash
# Create a worktree
ofsht add test-prunable

# Manually delete the worktree directory to make it prunable
rm -rf ../demo-ofsht-worktrees/test-prunable

# Verify it's shown as prunable (use --porcelain for clear output)
git worktree list --porcelain
# Expected: Shows a line containing "prunable" after the test-prunable entry

# Remove by branch name
ofsht rm test-prunable
# Expected output:
# Removed worktree: /path/to/demo-ofsht-worktrees/test-prunable
# Deleted branch: test-prunable

# Verify removal
git worktree list --porcelain | grep test-prunable
# Expected: No output (entry removed)
git branch --list test-prunable
# Expected: Empty (branch deleted)

# Test with absolute path
ofsht add test-prunable-abs
rm -rf ../demo-ofsht-worktrees/test-prunable-abs
# Get absolute path
ABS_PATH=$(cd ../demo-ofsht-worktrees && pwd)/test-prunable-abs
ofsht rm "$ABS_PATH"
# Expected output:
# Removed worktree: /path/to/demo-ofsht-worktrees/test-prunable-abs
# Deleted branch: test-prunable-abs

# Verify removal
git worktree list --porcelain | grep test-prunable-abs
# Expected: No output
git branch --list test-prunable-abs
# Expected: Empty

# Test with relative path
ofsht add test-prunable-rel
rm -rf ../demo-ofsht-worktrees/test-prunable-rel
ofsht rm ../demo-ofsht-worktrees/test-prunable-rel
# Expected output:
# Removed worktree: /path/to/demo-ofsht-worktrees/test-prunable-rel
# Deleted branch: test-prunable-rel

# Verify removal
git worktree list --porcelain | grep test-prunable-rel
# Expected: No output
git branch --list test-prunable-rel
# Expected: Empty

# Final verification - all prunable worktrees should be removed
git worktree list
# Expected: Only shows main worktree and any other active worktrees
```

## Navigation and Closed-Pipe Diagnostics

Before testing hooks, verify navigation errors in an isolated repository: remove a
linked worktree's directory without pruning, then run `ofsht cd <branch>` and
`ofsht cd <path>`. Both must fail with empty stdout and stale-registration guidance.
A free local branch should produce an `ofsht add` hint; an unknown name should list
available worktrees. Main-worktree removal and ambiguous names remain errors.

Pipe `ofsht ls` and `ofsht shell-init bash` into a consumer that exits early. There
must be no panic. The deterministic closed-reader tests in
`cargo test --test cli_diagnostics` also cover table output, navigation, completion
instructions, and mutation commands after their filesystem work succeeds.

## Pool Switch Verification

In a disposable repository, create a linked member and an unused branch. Run
`ofsht switch feature --in slot-1` and verify that the directory count is unchanged,
the selected member is on feature, and its previous branch still exists. Repeat
`ofsht switch feature` with local modifications and confirm it only returns the
existing path without hooks or fetches. Check generated Bash, Zsh and Fish wrappers
with help and leading global options.

Use fzf to select a clean member and verify its path and resulting branch. Escape
must return success with empty stdout and no ref/hook changes. Change the member's
HEAD while the picker is open and verify the switch refuses the stale selection.
Piped execution without `--in` must not launch the picker.

Verify refusals preserve dirty files, submodule changes, ignored-file collisions,
detached-only commits, locked/missing/foreign members and unfinished operations,
including clean sequencer-only states. Redirect a registered path to main or another
member and verify that neither is repurposed. Relative Git registration backlinks
must still work. A dirty member's refusal lists up to five `git status --short`
entries and the count of the rest. An unknown branch and an ignored-file collision
report that the worktree is unchanged; a failing `post-checkout`
hook reports that the checkout did not complete. With `core.ignorecase=true`,
`switch SLOT-3 --in <other>` navigates to the worktree that has `slot-3`.

Run four `ofsht switch feature --in slot-N` at once on clean detached members
(`for i in 1 2 3 4; do ofsht switch feature --in slot-$i & done; wait`): exactly one
member ends on feature and every run prints that member's path (a run that starts
after the checkout finds it without waiting for the lock).
Run three `ofsht rm` of the same worktree at once: one prints `Removed`, the
others print `Worktree not found`, and none prints `Kept branch`.
Run three `ofsht add feature` at once for a new branch: one prints the new path,
and the others refuse with `Branch feature is already checked out in feature`, after
`Waiting for another ofsht command` when they had to wait (not a `git branch failed` error).
`cargo test --test concurrency` holds the lock itself to make the competing change
at a fixed point.

`cargo test --test pool_switch` exercises local/remote branches, GitHub PR/issue
shims, fork provenance, caller-based issue commits, hook preservation/failure, and
PR materialization followed by checkout refusal. Later failures retain fetched or
advanced refs, report the phase, and emit no navigation path.

## Worktree State and JSON Verification

Use disposable repositories to pause both merge-backend and apply-backend rebases,
create a merge conflict, and start a bisect. Verify operation labels in
`ofsht ls --show-path` and the fzf list, and navigate by the original rebase branch.
An ambiguous branch/directory name must still fail. Removal safeguards must still
refuse a worktree with an operation in progress.

Compare `ofsht ls --status` and `ofsht ls --json --status` with Git for dirty files,
submodules, local upstream divergence, locked and missing worktrees. Recreate a
missing registered path as an unrelated repository and verify it remains unknown,
with null dirty/divergence fields. Check that plain piped `ls` retains its previous
output and that `ls --json` without `--status` leaves expensive status fields null.
The main row must show name `@` and its actual branch in both table and picker.

Create several worktrees with `ofsht add` in a repository with thousands of files and
time `ofsht ls --status` twice: the second run must be faster, and the run must not
need `--no-optional-locks`. Set `submodule.<name>.ignore=all`, change a file inside the
submodule, and check that `ofsht ls --status` agrees with `git status` (clean) while
`ofsht switch` still refuses to reuse that worktree.

Run `cargo test --test worktree_state` for real-Git and malformed-status regressions.
Linux also verifies JSON rejects non-UTF-8 paths rather than replacing their bytes.

## Shell Wrapper Verification

Load the generated wrapper in Bash, Zsh, and Fish. Run `ofsht cd --help`,
`ofsht add -h`, and `ofsht rm --help`; each must print help and keep the current
directory. Verify that `ofsht --color=never cd feature` and
`ofsht --color never --verbose cd feature` still navigate. In disposable
repositories, check automatic navigation after `add` and `rm .` as well.

Run `cargo test --test shell_wrappers` inside the Nix dev shell for all three
shells. The suite also checks spaces, stdin input, exit codes, and positional
arguments after `--`.

## Tmux Lifecycle Verification

For tmux lifecycle checks, use an isolated server/socket and disposable repositories.
Run `ofsht open` twice and verify the second run creates no duplicate windows or
panes. Force a partial split failure in a small terminal and compare the reported
opened count with the actual pane count; the command must exit nonzero.

Window cleanup requires global `integration.tmux.close_on_rm = true`. Verify that
only successfully removed worktrees' eligible single-pane windows disappear, while
default-off, dry-run, grouped sessions, shared callers, moved panes, and multi-pane
windows remain. Independent links in another session must survive. The current
window must close only after Git cleanup and navigation output. Automated tests in
`cargo test --test tmux_lifecycle` create and tear down only their own tmux servers.

## Hook Functionality Verification

Verify inheritance with a global `worktree.dir` and global run/copy/link actions.
A local file containing only a create run action must retain the global directory
and unspecified copy/link actions. Set one local action to `[]` and verify that
only that action is disabled; empty local sections inherit all their fields.
Repeat for delete actions.

With `dir = "~/pool/{repo}/{branch}"`, create a nested branch such as `topic/slot`,
switch that worktree to another branch, then resolve and remove it by `topic/slot`.
The path must be under home, no literal `~` folder may appear in the repository,
and normal safe cleanup should remove both merged non-default branches. Automated
coverage uses an isolated child-process home in `cargo test --test config_inheritance`.

### 1. Create Configuration File

```bash
cd /tmp/demo-ofsht

cat > .ofsht.toml << 'EOF'
[hooks.create]
run = ["echo 'Hello from create hook!'", "pwd"]
copy = []
link = []

[hooks.delete]
run = ["echo 'Goodbye from delete hook!'"]

[worktree]
dir = "../{repo}-worktrees/{branch}"
EOF
```

### 2. Verify Create Hook

```bash
ofsht --verbose add feature-with-hooks

# Expected output:
# Created worktree at: /private/tmp/demo-ofsht-worktrees/feature-with-hooks
# Executing create hooks...
# Hello from create hook!
# /private/tmp/demo-ofsht-worktrees/feature-with-hooks
```

### 3. Verify Copy and Link

Create separate files for the copy and link actions:

```bash
echo "test config" > .testrc
echo "linked config" > .testrc-link

cat > .ofsht.toml << 'EOF'
[hooks.create]
run = []
copy = [".testrc"]
link = [".testrc-link"]

[worktree]
dir = "../{repo}-worktrees/{branch}"
EOF

# Create worktree
ofsht add feature-copy-link

# Verify copied file
cat ../demo-ofsht-worktrees/feature-copy-link/.testrc

# Verify symlink
ls -la ../demo-ofsht-worktrees/feature-copy-link/.testrc-link
cat ../demo-ofsht-worktrees/feature-copy-link/.testrc-link
```

### 4. Verify Delete Hook

The previous step created untracked files in the worktree, so this example uses
`--force` to remove them along with the worktree.

```bash
cat > .ofsht.toml << 'EOF'
[hooks.delete]
run = ["echo 'Cleaning up...'", "ls -la"]
EOF

ofsht --verbose rm --force /private/tmp/demo-ofsht-worktrees/feature-copy-link

# Expected output:
# Executing delete hooks...
# Cleaning up...
# (directory listing)
# Removed worktree: /private/tmp/demo-ofsht-worktrees/feature-copy-link
# Deleted branch: feature-copy-link
```

### 5. Verify Hook Output, Environment, and Failure Status

```bash
cat > .ofsht.toml <<'EOF'
[hooks.create]
run = ["printf '%s\\n' \"$OFSHT_WORKTREE_NAME:$OFSHT_BRANCH\"", "printf out; printf err >&2; printf end", "false", "touch later-action-ran"]
EOF

ofsht --verbose add hook-failure > /tmp/ofsht-hook-stdout
echo "$?"  # 1
cat /tmp/ofsht-hook-stdout  # empty: shell navigation must not run
test -f ../demo-ofsht-worktrees/hook-failure/later-action-ran
```

Stderr includes `hook-failure:hook-failure`, `outerrend`, the failed command, and
the preserved worktree path. Remove `false` from the configuration, then run
`ofsht --verbose sync --run`; it should succeed. Switch the worktree to another
branch and repeat sync to verify `OFSHT_BRANCH` follows the current checkout.
After `git switch --detach`, the branch value should be empty.

### 6. Verify Glob Source Boundaries

In an isolated repository, configure `worktree.dir = ".pool/{branch}"` and
`hooks.create.copy = ["**/*.env"]`. Create one worktree, then place `private.env`
inside it and `main.env` in the main repository. Creating a second worktree must
copy only `main.env`; it must not contain `.pool/<first>/private.env`. Repeat with
`hooks.create.link` and with a worktree created manually outside `.pool`.

With `copy = ["**/HEAD"]`, metadata must be skipped and the destination `.git`
must remain a file. For directory patterns, verify that recursive copies exclude
nested worktrees, and that a directory link exposing such a worktree is skipped
with a warning. A directory containing only ordinary files should still copy or
link. Run `cargo test --test hook_globs` for symlink aliases, separate Git metadata,
cycles, ignored files, and literal-path compatibility.

## Sync Command Verification

### File Preservation

After copying a file into a worktree, edit the destination and run
`ofsht sync <target> --copy`. The edit must remain with a skip warning. Repeating
with `--overwrite` must copy the source content. Check both a single-file pattern
and a directory containing edited and missing files. Identical files stay unchanged.

For link actions, switch a worktree to a branch tracking the target path, modify
that file, and run `ofsht sync <target> --link`. It must skip the tracked path and
exit successfully without replacing the file. Staged deletions must stay deleted.
Untracked regular-file conflicts must still fail. Run
`cargo test --test sync_preservation` for these cases plus destination ancestor
symlinks, hard links, pathspec metacharacters, and tracking-query errors.

### Target Selection and Outcomes

With two linked worktrees, configure a run hook that appends to a marker file.
Run `ofsht sync <first> --run`: only the first marker should change. Run
`ofsht sync <first> <path-to-first> --run`: it should change once. From a
subdirectory of the first worktree, `ofsht sync . --run` should select it.

`ofsht sync <first> missing-name` and a main-worktree target must fail before
changing either marker. Plain `ofsht sync --run` should still run in both linked
worktrees. Use a failing hook for one member and remove another member's directory;
the output must distinguish `Failed`, `Skipped`, and `Synced`, never reporting
success for the failed or missing member. Repeat with `--color always` and
`--color never`; stdout stays empty. These cases are automated in
`cargo test --test sync_targets`.

### 1. Setup

```bash
cd /tmp/demo-ofsht

cat > .ofsht.toml << 'EOF'
[hooks.create]
run = ["echo 'sync hook ran'"]
copy = [".testrc"]
link = [".tool-versions"]

[worktree]
dir = "../{repo}-worktrees/{branch}"
EOF

# Create shared files outside of git tracking
echo "test config" > .testrc
echo "nodejs 20" > .tool-versions
echo ".testrc" >> .gitignore
echo ".tool-versions" >> .gitignore
git add .gitignore .ofsht.toml && git commit -m "add sync test config"

# Create worktrees (shared files don't exist in them yet)
ofsht add sync-test-a
ofsht add sync-test-b
```

### 2. Sync All Actions

```bash
cd /tmp/demo-ofsht
ofsht sync

# Expected: run, copy, and link actions execute for both worktrees
# Verify:
cat ../demo-ofsht-worktrees/sync-test-a/.testrc
# Expected: "test config"

ls -la ../demo-ofsht-worktrees/sync-test-a/.tool-versions
# Expected: symlink -> /tmp/demo-ofsht/.tool-versions
```

### 3. Idempotency

```bash
ofsht sync

# Expected: symlinks show "Symlink already exists", no errors, exit 0
```

### 4. Flag Filtering

```bash
# Only symlinks
ofsht sync --link
# Expected: only symlink operations, no run/copy log lines

# Only run + copy
ofsht sync --run --copy
# Expected: run and copy only, no symlink log lines
```

### 5. Run from Worktree

```bash
cd ../demo-ofsht-worktrees/sync-test-a
ofsht sync

# Expected: applies to ALL non-main worktrees (including sync-test-a itself)
cd /tmp/demo-ofsht
```

### 6. No Worktrees

```bash
ofsht rm sync-test-a
ofsht rm sync-test-b
ofsht sync

# Expected: "No non-main worktrees found. Nothing to sync." exit 0
```

## zoxide Integration Verification

### Verify Prerequisites

```bash
# Check if zoxide is installed
zoxide --version

# If not installed:
# macOS: brew install zoxide
# Linux: curl -sS https://raw.githubusercontent.com/ajeetdsouza/zoxide/main/install.sh | bash
```

### 1. Verify with zoxide Enabled (Default)

```bash
cd /tmp/demo-ofsht

# Remove config file (use default settings)
rm -f .ofsht.toml

# Create worktree
ofsht add feature-with-zoxide

# Verify registration in zoxide
zoxide query feature-with-zoxide

# Expected output:
# /private/tmp/demo-ofsht-worktrees/feature-with-zoxide
```

### 2. Verify with zoxide Disabled

```bash
# Create config file to disable zoxide
cat > .ofsht.toml << 'EOF'
[zoxide]
enabled = false
EOF

# Create worktree
ofsht add feature-no-zoxide

# Verify not registered in zoxide
zoxide query feature-no-zoxide 2>&1 || echo "✅ Not registered in zoxide (as expected)"

# Expected output:
# zoxide: no match found
# ✅ Not registered in zoxide (as expected)
```

### 3. Practical Workflow with zoxide

```bash
# Remove config file (re-enable zoxide)
rm -f .ofsht.toml

# Create new worktree
ofsht add feature-user-auth

# Navigate quickly with zoxide
z feature-user-auth
pwd

# Expected output:
# /private/tmp/demo-ofsht-worktrees/feature-user-auth
```

## Path Template Customization Verification

### Configure Custom Path Template

```bash
cd /tmp/demo-ofsht

cat > .ofsht.toml << 'EOF'
[worktree]
dir = "/tmp/custom-worktrees/{repo}/{branch}"
EOF

# Create worktree with custom path
ofsht add feature-custom-path

# Verify
ls -la /tmp/custom-worktrees/demo-ofsht/feature-custom-path
ofsht ls

# Cleanup
rm -rf /tmp/custom-worktrees
```

## Global Configuration Verification

### Create Global Configuration File

```bash
# Create global config directory
mkdir -p ~/.config/ofsht

cat > ~/.config/ofsht/config.toml << 'EOF'
[worktree]
dir = "~/worktrees/{repo}/{branch}"

[zoxide]
enabled = true

[hooks.create]
run = ["echo 'Global hook executed!'"]
EOF
```

### Verify Local Configuration Priority

```bash
cd /tmp/demo-ofsht

# Without local config, global config is used
rm -f .ofsht.toml
ofsht add feature-global

# Expected output includes "Global hook executed!"

# Create local config
cat > .ofsht.toml << 'EOF'
[hooks.create]
run = ["echo 'Local hook executed!'"]
EOF

# Local config takes priority
ofsht add feature-local

# Expected output includes "Local hook executed!"
# "Global hook executed!" is not executed
```

## Cleanup

After verification is complete, clean up test directories:

```bash
# Remove test directories
rm -rf /tmp/demo-ofsht
rm -rf /tmp/demo-ofsht-worktrees
rm -rf /tmp/demo-ofsht-outside /tmp/demo-ofsht-outside2
rm -rf ~/demo-ofsht-worktrees

# Remove global config (if needed)
rm -rf ~/.config/ofsht
```

## Troubleshooting

### Worktree Creation Fails

```bash
# Verify it's a Git repository
git status

# Check if branch already exists
git branch -a
```

### Not Registered in zoxide

```bash
# Check if zoxide is installed
which zoxide

# Verify zoxide is enabled in config file
cat .ofsht.toml
```

### Hooks Not Executing

```bash
# Verify config file syntax
cat .ofsht.toml

# Check if command exists in PATH
which <command>
```

## Open Command Verification (tmux)

### Prerequisites

- Must be running inside a tmux session
- At least one non-main worktree exists

### 1. Window Mode (default)

```bash
cd /tmp/demo-ofsht

# Create a few worktrees
ofsht add feature-a
ofsht add feature-b

# Open all worktrees as tmux windows
ofsht open

# Expected:
# - New tmux windows created for worktrees you're not currently in
# - Current worktree is skipped
# - stderr: "Opened N worktree(s) as windows (skipped current: ...)"
```

### 2. Pane Mode

```bash
ofsht open --pane

# Expected:
# - Panes split in current window for each worktree (excluding current)
# - Layout automatically set to "tiled"
# - stderr: "Opened N worktree(s) as panes (skipped current: ...)"
```

### 3. Outside tmux

```bash
# Run outside of tmux
ofsht open

# Expected:
# Error: tmux integration requires running inside a tmux session; try again from a tmux pane
# (no --no-tmux hint: `open` does not accept that flag)
```

### 4. No Worktrees to Open

```bash
# When you only have the main worktree and you're in it
ofsht rm feature-a
ofsht rm feature-b
ofsht open

# Expected:
# "No worktrees to open (all worktrees are already in the current session)."
```

## Stdin Input Verification

From a test repository, run `ofsht cd < /dev/null` and `ofsht rm < /dev/null`.
Both must exit nonzero promptly without invoking fzf. Repeat with blank piped
lines. Explicit targets and nonempty piped targets must still work.

In an interactive terminal, create a worktree under a directory containing a
space and add an untracked marker file there. Run `ofsht cd`, highlight it, and
verify the preview shows branch/status and the marker above the recent commits.
Enter must select the exact path; Escape must return without navigating. Verify
multi-selection in `ofsht rm` using disposable worktrees.

`ofsht` reads positional arguments from stdin when stdin is piped or redirected (auto-detected via TTY check). CLI arguments always take priority. Verify each command from a fresh test repository.

### 1. Setup

```bash
cd /tmp
rm -rf demo-stdin
mkdir demo-stdin
cd demo-stdin
git init
git commit --allow-empty -m "Initial commit"
```

### 2. `add` Reads Branch From Stdin

```bash
echo "stdin-feat" | ofsht add

# Expected:
# - Worktree created at ../demo-stdin-worktrees/stdin-feat
# - "Added stdin-feat" on stderr
ls -la ../demo-stdin-worktrees/stdin-feat
```

### 3. `cd` Reads Name From Stdin

```bash
echo "stdin-feat" | ofsht cd

# Expected:
# - Absolute path of stdin-feat worktree printed to stdout
```

### 4. `rm` Reads Multiple Targets From Stdin

```bash
ofsht add stdin-rm-a
ofsht add stdin-rm-b

printf 'stdin-rm-a\nstdin-rm-b\n' | ofsht rm

# Expected:
# - Both worktrees removed
# - "Removed stdin-rm-a" and "Removed stdin-rm-b" on stderr
ls ../demo-stdin-worktrees/  # neither directory should remain
```

### 5. CLI Argument Wins Over Stdin

```bash
echo "stdin-name" | ofsht add explicit-name

# Expected:
# - Worktree "explicit-name" created (stdin "stdin-name" ignored)
ls -la ../demo-stdin-worktrees/explicit-name
[ ! -d ../demo-stdin-worktrees/stdin-name ] && echo "OK: stdin-name not created"
```

### 6. Empty Stdin Errors For `add` / `create`

```bash
ofsht add < /dev/null

# Expected:
# - Non-zero exit
# - Error: "branch name required (provide as argument or via stdin)"
```

### 7. Interactive TTY Falls Back To Existing Behavior

```bash
# In an interactive shell (no piping):
ofsht cd      # launches fzf as before (if fzf is installed and enabled)
ofsht rm      # launches fzf as before
ofsht add     # exits with "branch name required"
```

## fzf Options Cannot Skip The Picker

Run inside a tmux session on a private server (`tmux -L ofsht-test`) with a repository
that has a linked worktree named `slot-1`.

```bash
FZF_DEFAULT_OPTS='--select-1 --query=^slot-1' ofsht cd
FZF_DEFAULT_OPTS=--multi ofsht cd

# Expected:
# - The picker is shown for both; --select-1 does not select the single match
# - With --multi, Tab does not mark several items

# In ~/.config/ofsht/config.toml: [integration.fzf] options = ["--filter=slot-"]
ofsht rm

# Expected:
# - Config error naming `--filter=slot-` in [integration.fzf] options; nothing removed
```

## AgentSkill Package Verification

The `ofsht` AgentSkill lives at `skills/ofsht/SKILL.md` and is distributed through the GitHub CLI `gh skill` preview feature.

### Validate AgentSkill Metadata

```bash
gh skill publish --dry-run

# Expected:
# - Exit code 0
# - The `ofsht` skill is discovered
# - No validation errors for `skills/ofsht/SKILL.md`
```

Warnings about recommended publishing metadata, such as `license` or tag protection, do not fail local package validation.

### Verify Local Install Smoke Test

Install into a temporary directory so the test does not modify user or project agent directories:

```bash
tmp=$(mktemp -d)
gh skill install . ofsht --from-local --dir "$tmp" --force
test -f "$tmp/ofsht/SKILL.md"

# Expected:
# - Exit code 0
# - "$tmp/ofsht/SKILL.md" exists
```

## Summary

This document verified the following features:

- ✅ Basic operations (add, ls, cd, rm)
- ✅ Pool switching (existing checkout, clean-member selection, GitHub references, preservation and shell navigation)
- ✅ Worktree names (branch, name below worktree.dir, outside directory name, path)
- ✅ Branch deletion modes for rm (safe default, `--keep-branch`, `--force-branch`)
- ✅ rm removes the empty parent directories of a nested worktree, never the worktree root
- ✅ Concurrent add, create, switch and rm runs take turns through the repository lock
- ✅ Hook functionality (create, delete)
- ✅ File copying and symlink creation
- ✅ Sync command (sync hook operations to existing worktrees)
- ✅ Open command (open all worktrees in tmux)
- ✅ zoxide integration
- ✅ Stdin input (auto-detected when piped; CLI arg priority; per-command line semantics)
- ✅ Path template customization
- ✅ Local/global configuration
- ✅ fzf options that skip the picker (`--select-1`, `--multi`, `--filter`)
- ✅ AgentSkill package validation and local install smoke test

All features can be verified to work as expected.
