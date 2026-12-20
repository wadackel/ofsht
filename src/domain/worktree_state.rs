use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Rebase,
    Merge,
    Bisect,
    Am,
    CherryPick,
    Revert,
}

impl Operation {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rebase => "rebasing",
            Self::Merge => "merging",
            Self::Bisect => "bisecting",
            Self::Am => "applying patches",
            Self::CherryPick => "cherry-picking",
            Self::Revert => "reverting",
        }
    }
}

/// The first few entries of `git status --short` for a dirty worktree, and how many there are
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirtyPaths {
    pub first: Vec<String>,
    pub total: usize,
}

impl DirtyPaths {
    pub const SHOWN: usize = 5;

    /// Count an entry, rendering it only while the shown list has room
    pub fn push_with(&mut self, entry: impl FnOnce() -> String) {
        if self.first.len() < Self::SHOWN {
            self.first.push(entry());
        }
        self.total += 1;
    }

    /// One line per shown entry, then the number left out
    #[must_use]
    pub fn summary(&self) -> String {
        let mut lines: Vec<String> = self
            .first
            .iter()
            .map(|entry| format!("  {entry}"))
            .collect();
        if self.total > self.first.len() {
            lines.push(format!("  ... and {} more", self.total - self.first.len()));
        }
        lines.join("\n")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorktreeState {
    pub locked: Option<String>,
    pub prunable: Option<String>,
    pub operation: Option<Operation>,
    pub operation_branch: Option<String>,
    pub missing: bool,
    pub dirty: Option<bool>,
    pub dirty_paths: DirtyPaths,
    pub upstream: Option<String>,
    pub ahead: Option<u64>,
    pub behind: Option<u64>,
    pub error: Option<String>,
}

impl WorktreeState {
    #[must_use]
    pub fn markers(&self) -> String {
        let mut markers = Vec::new();
        if self.locked.is_some() {
            markers.push("locked".to_string());
        }
        if self.prunable.is_some() {
            markers.push("prunable".to_string());
        }
        if self.missing {
            markers.push("missing".to_string());
        }
        if let Some(dirty) = self.dirty {
            markers.push(if dirty { "dirty" } else { "clean" }.to_string());
        }
        if let Some(ahead) = self.ahead.filter(|n| *n > 0) {
            markers.push(format!("+{ahead}"));
        }
        if let Some(behind) = self.behind.filter(|n| *n > 0) {
            markers.push(format!("-{behind}"));
        }
        if self.error.is_some() {
            markers.push("unknown".to_string());
        }
        markers.join(" ")
    }
}
