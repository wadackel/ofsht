#![allow(clippy::literal_string_with_formatting_args)]
mod cli;
mod color;
mod commands;
mod config;
mod domain;
mod hooks;
mod integrations;
mod output;
mod path_utils;
mod repo_lock;
mod service;
mod shell_completion;
mod stdin;
mod text_width;

use anyhow::Result;
use clap::{CommandFactory, Parser};
use clap_complete::env::{CompleteEnv, Shells};
use output::{is_broken_stdout, stderrln};

// Use shared CLI definitions from cli module
use cli::{Cli, Commands};
use shell_completion::{FilteredBash, FilteredFish, FilteredZsh};

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) if is_broken_stdout(&error) => std::process::ExitCode::SUCCESS,
        Err(error) if error.is::<output::ReportedError>() => std::process::ExitCode::FAILURE,
        Err(error) => {
            stderrln!("Error: {error:?}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    // Handle dynamic completion via COMPLETE environment variable.
    // Custom shell adapters hide flag candidates unless the current word starts with `-`.
    CompleteEnv::with_factory(Cli::command)
        .shells(Shells(&[&FilteredBash, &FilteredZsh, &FilteredFish]))
        .complete();

    let cli = Cli::parse();

    // Resolve color mode from CLI flag and environment variables
    let color_mode = color::ColorMode::resolve(cli.color);

    match cli.command {
        Commands::Add {
            branch,
            start_point,
            tmux,
            no_tmux,
            detach,
        } => commands::add::cmd_new(
            branch.as_deref(),
            start_point.as_deref(),
            &commands::add::AddOptions {
                tmux,
                no_tmux,
                detach,
            },
            cli.verbose,
            color_mode,
        ),
        Commands::Switch { branch, worktree } => commands::switch::cmd_switch(
            branch.as_deref(),
            worktree.as_deref(),
            cli.verbose,
            color_mode,
        ),
        Commands::Create {
            branch,
            start_point,
            detach,
        } => commands::create::cmd_create(
            branch.as_deref(),
            start_point.as_deref(),
            detach,
            cli.verbose,
            color_mode,
        ),
        Commands::Ls {
            show_path,
            status,
            json,
        } => commands::list::cmd_list(show_path, status, json, color_mode),
        Commands::Rm {
            targets,
            keep_branch,
            force_branch,
            force,
            dry_run,
        } => {
            let branch_deletion = if keep_branch {
                commands::rm::BranchDeletion::Keep
            } else if force_branch {
                commands::rm::BranchDeletion::Force
            } else {
                commands::rm::BranchDeletion::Safe
            };
            let options = commands::rm::RmOptions {
                branch_deletion,
                force,
                dry_run,
                verbose: cli.verbose,
            };
            commands::rm::cmd_rm_many(&targets, &options, color_mode)
        }
        Commands::Cd { name } => commands::cd::cmd_goto(name.as_deref(), color_mode),
        Commands::Init {
            global,
            local,
            force,
        } => commands::init::cmd_init(global, local, force, color_mode),
        Commands::Completion { shell } => commands::completion::cmd_completion(&shell),
        Commands::ShellInit { shell } => commands::shell_init::cmd_shell_init(&shell),
        Commands::Open { pane, window } => commands::open::cmd_open(pane, window, color_mode),
        Commands::Sync {
            targets,
            overwrite,
            run,
            copy,
            link,
        } => commands::sync::cmd_sync(
            &targets,
            &commands::sync::SyncOptions { run, copy, link },
            cli.verbose,
            overwrite,
            color_mode,
        ),
    }
}

#[cfg(test)]
mod output_tests {
    #[test]
    fn only_stdout_broken_pipe_is_quiet() {
        use std::io::{Error, ErrorKind};
        let stdout = anyhow::Error::new(crate::output::StdoutError(Error::from(
            ErrorKind::BrokenPipe,
        )))
        .context("command output");
        assert!(super::is_broken_stdout(&stdout));
        assert!(!super::is_broken_stdout(
            &Error::from(ErrorKind::BrokenPipe).into()
        ));
        let denied = anyhow::Error::new(crate::output::StdoutError(Error::from(
            ErrorKind::PermissionDenied,
        )));
        assert!(!super::is_broken_stdout(&denied));
    }
}
