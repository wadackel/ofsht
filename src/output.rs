use std::fmt;
use std::io::{self, Write};

#[derive(Debug)]
pub struct StdoutError(pub io::Error);

impl fmt::Display for StdoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Failed to write stdout")
    }
}

impl std::error::Error for StdoutError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

#[derive(Debug)]
pub struct ReportedError;

impl fmt::Display for ReportedError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Error reported before cleanup")
    }
}

pub fn is_broken_stdout(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<StdoutError>()
        .is_some_and(|error| error.0.kind() == io::ErrorKind::BrokenPipe)
}

pub fn report_before_cleanup(error: anyhow::Error) -> anyhow::Error {
    if is_broken_stdout(&error) {
        return error;
    }
    // Caller-window cleanup can terminate this process before main receives the error.
    stderrln!("Error: {error:?}");
    error.context(ReportedError)
}

pub fn write_stdout(args: fmt::Arguments<'_>) -> anyhow::Result<()> {
    io::stdout()
        .lock()
        .write_fmt(args)
        .map_err(|error| StdoutError(error).into())
}

pub fn write_stderr_line(args: fmt::Arguments<'_>) {
    let mut line = args.to_string();
    line.push('\n');
    // Stderr is diagnostics only: a closed pipe must not change the exit code
    // or abort the work, which `eprintln!` does by panicking.
    let _ = io::stderr().lock().write_all(line.as_bytes());
}

/// Writes a diagnostic line to stderr and ignores a write failure.
macro_rules! stderrln {
    ($($arg:tt)*) => {
        $crate::output::write_stderr_line(format_args!($($arg)*))
    };
}

pub(crate) use stderrln;
