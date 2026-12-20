//! Worktree-list table formatting
//!
//! Display layer for `ofsht ls`: produces ANSI-aware aligned columns with
//! human-friendly commit-time strings. Sole consumer is `commands/list.rs`.

use chrono::{DateTime, Utc};
use chrono_humanize::{Accuracy, HumanTime, Tense};

use crate::color;
use crate::domain::worktree::WorktreeEntry;
use crate::path_utils::display_path;
use crate::text_width::{display_width, padding_to};

/// Worktree display information including commit time
struct WorktreeDisplay {
    path: Option<String>,
    hash: String,
    name: Option<String>,
    branch: String,
    timestamp: String,
    is_active: bool,
}

/// Commit age as shown in the time column
///
/// `chrono-humanize` collapses anything up to 10 seconds into "now", which reads
/// as "now ago" once the past tense is appended.
fn format_commit_age(age: chrono::Duration) -> String {
    if age.num_seconds().abs() <= 10 {
        "just now".to_string()
    } else {
        HumanTime::from(age).to_text_en(Accuracy::Rough, Tense::Past)
    }
}

/// Format worktree entries as a table with aligned columns
///
/// Returns formatted lines ready for display
/// If `show_path` is false and `names` is None: hash • branch • time
/// If `show_path` is false and `names` is Some: hash • name • branch • time
/// If `show_path` is true: path • hash • name • branch • time
///
/// `names` follows the order of `entries`; the main worktree is named `@`.
///
/// # Panics
/// Panics if entries and `commit_times` have different lengths
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn format_worktree_table(
    entries: &[WorktreeEntry],
    commit_times: &[Option<DateTime<Utc>>],
    show_path: bool,
    color_mode: color::ColorMode,
    names: Option<&[String]>,
) -> Vec<String> {
    assert_eq!(
        entries.len(),
        commit_times.len(),
        "Entries and commit times must have same length"
    );

    let now = Utc::now();
    let mut displays: Vec<WorktreeDisplay> = Vec::new();

    // Build display data
    for (index, (entry, commit_time)) in entries.iter().zip(commit_times.iter()).enumerate() {
        let path = if show_path {
            Some(display_path(&std::path::PathBuf::from(&entry.path)))
        } else {
            None
        };
        let hash = entry.hash.as_ref().map_or_else(
            || "(unknown)".to_string(),
            |hash| hash.chars().take(8).collect::<String>(),
        );

        let name = names.and_then(|names| names.get(index).cloned());
        let branch = entry.branch_label();
        let mut timestamp = commit_time.as_ref().map_or_else(
            || "–".to_string(),
            |dt| format_commit_age(now.signed_duration_since(*dt)),
        );

        let markers = entry.state.markers();
        if !markers.is_empty() {
            timestamp.push_str("  ");
            timestamp.push_str(&markers);
        }

        displays.push(WorktreeDisplay {
            path,
            hash,
            name,
            branch,
            timestamp,
            is_active: entry.is_active,
        });
    }

    // Calculate column widths
    let max_path_width = if show_path {
        displays
            .iter()
            .filter_map(|d| d.path.as_deref().map(display_width))
            .max()
            .unwrap_or(0)
    } else {
        0
    };
    let max_hash_width = displays
        .iter()
        .map(|d| display_width(&d.hash))
        .max()
        .unwrap_or(0);
    let max_name_width = displays
        .iter()
        .filter_map(|d| d.name.as_deref().map(display_width))
        .max()
        .unwrap_or(0);
    let max_branch_width = displays
        .iter()
        .map(|d| display_width(&d.branch))
        .max()
        .unwrap_or(0);

    // Format lines with padding and colors
    displays
        .iter()
        .enumerate()
        .map(|(index, d)| {
            // Create active marker
            let marker = if d.is_active {
                color_mode.colorize_active_marker("*")
            } else {
                " ".to_string()
            };

            // Apply colors to each component
            let colored_branch = if index == 0 {
                color_mode.colorize_main_worktree(&d.branch)
            } else if d.branch == "[detached]" {
                // Detached HEAD in yellow
                color_mode.colorize_detached(&d.branch)
            } else {
                // Regular branch in cyan
                color_mode.colorize_branch(&d.branch)
            };
            let colored_timestamp = color_mode.colorize_secondary(&d.timestamp);

            // Manual padding (format! doesn't work correctly with ANSI codes)
            let hash_padding = padding_to(&d.hash, max_hash_width);
            let branch_padding = padding_to(&d.branch, max_branch_width);

            if show_path {
                let colored_path = d.path.as_ref().unwrap();
                let path_padding =
                    padding_to(colored_path, max_path_width);

                // Format name with padding
                let name_str = d.name.as_deref().unwrap_or("");
                let name_padding =
                    padding_to(name_str, max_name_width);

                format!("{marker} {colored_path}{path_padding}  {}{hash_padding}  {name_str}{name_padding}  {colored_branch}{branch_padding}  {colored_timestamp}", d.hash)
            } else if max_name_width > 0 {
                let name_str = d.name.as_deref().unwrap_or("");
                let name_padding =
                    padding_to(name_str, max_name_width);

                format!("{marker} {}{hash_padding}  {name_str}{name_padding}  {colored_branch}{branch_padding}  {colored_timestamp}", d.hash)
            } else {
                // Original format without the name column
                format!("{marker} {}{hash_padding}  {colored_branch}{branch_padding}  {colored_timestamp}", d.hash)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::worktree_state::WorktreeState;

    #[test]
    fn commit_age_under_ten_seconds_reads_just_now() {
        for secs in [0, 3, 10] {
            assert_eq!(
                format_commit_age(chrono::Duration::seconds(secs)),
                "just now"
            );
        }
    }

    #[test]
    fn commit_age_past_ten_seconds_keeps_ago_form() {
        assert_eq!(
            format_commit_age(chrono::Duration::seconds(11)),
            "11 seconds ago"
        );
        assert_eq!(format_commit_age(chrono::Duration::hours(3)), "3 hours ago");
    }

    #[test]
    fn table_columns_align_by_display_width_with_wide_names() {
        let entry = |path: &str, branch: &str| WorktreeEntry {
            path: path.to_string(),
            branch: Some(branch.to_string()),
            hash: Some("a1b2c3d4".to_string()),
            is_active: false,
            state: WorktreeState::default(),
        };
        let entries = vec![
            entry("/p/main", "main"),
            entry("/p/テスト", "feat/テスト"),
            entry("/p/slot-1", "slot-1"),
        ];
        let names = vec![
            "@".to_string(),
            "feat/テスト".to_string(),
            "slot-1".to_string(),
        ];
        let commit_times = vec![None, None, None];

        for show_path in [false, true] {
            let lines = format_worktree_table(
                &entries,
                &commit_times,
                show_path,
                crate::color::ColorMode::Never,
                Some(&names),
            );
            // Characters before the time column, counted as terminal columns:
            // each wide character takes two, so bytes would give a different count.
            let columns: Vec<usize> = lines
                .iter()
                .map(|l| {
                    let before = &l[..l.find('–').unwrap()];
                    before
                        .chars()
                        .map(|c| if c.is_ascii() { 1 } else { 2 })
                        .sum()
                })
                .collect();
            assert!(
                columns.windows(2).all(|w| w[0] == w[1]),
                "show_path={show_path}: {lines:#?}"
            );
        }
    }

    #[test]
    fn test_format_worktree_table_default_no_path() {
        let entries = vec![WorktreeEntry {
            path: "/path/to/main".to_string(),
            branch: Some("main".to_string()),
            hash: Some("a1b2c3d4".to_string()),
            is_active: false,
            state: WorktreeState::default(),
        }];
        let commit_times = vec![Some(
            DateTime::from_timestamp(Utc::now().timestamp() - 3600, 0).unwrap(),
        )];

        let result = format_worktree_table(
            &entries,
            &commit_times,
            false,
            crate::color::ColorMode::Never,
            None,
        );
        assert_eq!(result.len(), 1);
        // Line should contain hash, branch, and timestamp (no path)
        assert!(!result[0].contains("/path/to/main"));
        assert!(result[0].contains("[main]"));
        assert!(result[0].contains("a1b2c3d4"));
    }

    #[test]
    fn test_format_worktree_table_with_path() {
        let entries = vec![WorktreeEntry {
            path: "/path/to/main".to_string(),
            branch: Some("main".to_string()),
            hash: Some("a1b2c3d4".to_string()),
            is_active: false,
            state: WorktreeState::default(),
        }];
        let commit_times = vec![Some(
            DateTime::from_timestamp(Utc::now().timestamp() - 3600, 0).unwrap(),
        )];

        let result = format_worktree_table(
            &entries,
            &commit_times,
            true,
            crate::color::ColorMode::Never,
            None,
        );
        assert_eq!(result.len(), 1);
        // Line should contain path, hash, branch, and timestamp
        assert!(result[0].contains("/path/to/main"));
        assert!(result[0].contains("[main]"));
        assert!(result[0].contains("a1b2c3d4"));
    }

    #[test]
    fn test_format_worktree_table_multiple_entries() {
        let entries = vec![
            WorktreeEntry {
                path: "/path/to/main".to_string(),
                branch: Some("main".to_string()),
                hash: Some("a1b2c3d4".to_string()),
                is_active: false,
                state: WorktreeState::default(),
            },
            WorktreeEntry {
                path: "/path/to/feature-branch".to_string(),
                branch: Some("feature".to_string()),
                hash: Some("e5f6g7h8".to_string()),
                is_active: false,
                state: WorktreeState::default(),
            },
        ];
        let commit_times = vec![
            Some(DateTime::from_timestamp(Utc::now().timestamp() - 3600, 0).unwrap()),
            None,
        ];

        let result = format_worktree_table(
            &entries,
            &commit_times,
            false,
            crate::color::ColorMode::Never,
            None,
        );
        assert_eq!(result.len(), 2);
        // Both lines should have same structure (no paths)
        assert!(!result[0].contains("/path/to/main"));
        assert!(result[0].contains("[main]"));
        assert!(result[0].contains("a1b2c3d4"));
        assert!(!result[1].contains("/path/to/feature-branch"));
        assert!(result[1].contains("[feature]"));
        assert!(result[1].contains("e5f6g7h8"));
        assert!(result[1].contains("–")); // No commit time
    }

    #[test]
    fn test_format_worktree_table_column_alignment() {
        let entries = vec![
            WorktreeEntry {
                path: "/short".to_string(),
                branch: Some("a".to_string()),
                hash: Some("12345678".to_string()),
                is_active: false,
                state: WorktreeState::default(),
            },
            WorktreeEntry {
                path: "/very/long/path/to/worktree".to_string(),
                branch: Some("feature-branch".to_string()),
                hash: Some("abcdefgh".to_string()),
                is_active: false,
                state: WorktreeState::default(),
            },
        ];
        let commit_times = vec![None, None];

        let result = format_worktree_table(
            &entries,
            &commit_times,
            true,
            crate::color::ColorMode::Never,
            None,
        );
        assert_eq!(result.len(), 2);

        // Verify that both lines contain the expected content
        assert!(result[0].contains("/short"));
        assert!(result[0].contains("[a]"));
        assert!(result[0].contains("12345678"));
        assert!(result[1].contains("/very/long/path/to/worktree"));
        assert!(result[1].contains("[feature-branch]"));
        assert!(result[1].contains("abcdefgh"));

        // Both lines should end with the same timestamp placeholder
        assert!(result[0].ends_with("–"));
        assert!(result[1].ends_with("–"));
    }

    #[test]
    fn test_format_worktree_table_detached_head() {
        let entries = vec![WorktreeEntry {
            path: "/path/to/detached".to_string(),
            branch: None,
            hash: Some("deadbeef".to_string()),
            is_active: false,
            state: WorktreeState::default(),
        }];
        let commit_times = vec![None];

        let result = format_worktree_table(
            &entries,
            &commit_times,
            false,
            crate::color::ColorMode::Never,
            None,
        );
        assert_eq!(result.len(), 1);
        assert!(result[0].contains("[detached]"));
        assert!(result[0].contains("deadbeef"));
        assert!(result[0].contains("–"));
    }

    #[test]
    fn test_format_worktree_table_active_marker() {
        let entries = vec![
            WorktreeEntry {
                path: "/path/to/main".to_string(),
                branch: Some("main".to_string()),
                hash: Some("a1b2c3d4".to_string()),
                is_active: false,
                state: WorktreeState::default(),
            },
            WorktreeEntry {
                path: "/path/to/feature".to_string(),
                branch: Some("feature".to_string()),
                hash: Some("e5f6g7h8".to_string()),
                is_active: true,
                state: WorktreeState::default(),
            },
        ];
        let commit_times = vec![None, None];

        let result = format_worktree_table(
            &entries,
            &commit_times,
            false,
            crate::color::ColorMode::Never,
            None,
        );
        assert_eq!(result.len(), 2);
        // First entry (inactive) should have space prefix
        assert!(result[0].starts_with("  "));
        // Second entry (active) should have * prefix
        assert!(result[1].starts_with("* "));
        assert!(result[1].contains("[feature]"));
    }

    #[test]
    fn test_format_worktree_table_active_marker_with_path() {
        let entries = vec![
            WorktreeEntry {
                path: "/path/to/main".to_string(),
                branch: Some("main".to_string()),
                hash: Some("a1b2c3d4".to_string()),
                is_active: false,
                state: WorktreeState::default(),
            },
            WorktreeEntry {
                path: "/path/to/feature".to_string(),
                branch: Some("feature".to_string()),
                hash: Some("e5f6g7h8".to_string()),
                is_active: true,
                state: WorktreeState::default(),
            },
        ];
        let commit_times = vec![None, None];

        let result = format_worktree_table(
            &entries,
            &commit_times,
            true,
            crate::color::ColorMode::Never,
            None,
        );
        assert_eq!(result.len(), 2);
        // Both entries should have marker prefix (space or *)
        assert!(result[0].starts_with("  "));
        assert!(result[1].starts_with("* "));
    }

    #[test]
    fn test_format_worktree_table_with_names() {
        let entries = vec![
            WorktreeEntry {
                path: "/Users/test/repo-worktrees/main".to_string(),
                branch: Some("main".to_string()),
                hash: Some("a1b2c3d4".to_string()),
                is_active: false,
                state: WorktreeState::default(),
            },
            WorktreeEntry {
                path: "/Users/test/repo-worktrees/feature".to_string(),
                branch: Some("feature".to_string()),
                hash: Some("e5f6g7h8".to_string()),
                is_active: false,
                state: WorktreeState::default(),
            },
            WorktreeEntry {
                path: "/Users/test/repo-worktrees/docs/tweak".to_string(),
                branch: Some("docs/tweak".to_string()),
                hash: Some("i9j0k1l2".to_string()),
                is_active: true,
                state: WorktreeState::default(),
            },
        ];
        let commit_times = vec![None, None, None];

        let names = ["@", "feature", "docs/tweak"].map(String::from);

        let result = format_worktree_table(
            &entries,
            &commit_times,
            false,
            crate::color::ColorMode::Never,
            Some(&names),
        );

        assert_eq!(result.len(), 3);

        let main_line = &result[0];
        assert!(main_line.contains("a1b2c3d4"));
        assert!(main_line.contains("[main]"));

        // Feature worktree should show "feature" as name
        // Format: "  e5f6g7h8  feature  [feature]  unknown"
        let feature_line = &result[1];
        assert!(feature_line.contains("e5f6g7h8"));
        assert!(feature_line.contains("feature"));
        assert!(feature_line.contains("[feature]"));

        // Nested worktree should show "docs/tweak" as name
        // Format: "* i9j0k1l2  docs/tweak  [docs/tweak]  unknown"
        let nested_line = &result[2];
        assert!(nested_line.contains("i9j0k1l2"));
        assert!(nested_line.contains("docs/tweak"));
        assert!(nested_line.contains("[docs/tweak]"));
        assert!(nested_line.starts_with("* ")); // Active marker
    }

    #[test]
    fn test_format_worktree_table_main_only_retains_name_column() {
        let entries = vec![WorktreeEntry {
            path: "/path/to/main".to_string(),
            branch: Some("main".to_string()),
            hash: Some("a1b2c3d4".to_string()),
            is_active: false,
            state: WorktreeState::default(),
        }];
        let commit_times = vec![None];
        let names = ["@".to_string()];

        let with_names = format_worktree_table(
            &entries,
            &commit_times,
            false,
            crate::color::ColorMode::Never,
            Some(&names),
        );
        let without_names = format_worktree_table(
            &entries,
            &commit_times,
            false,
            crate::color::ColorMode::Never,
            None,
        );

        assert_eq!(with_names, ["  a1b2c3d4  @  [main]  –"]);
        assert_eq!(without_names, ["  a1b2c3d4  [main]  –"]);
    }
}
