use anyhow::Context;
use clap::{FromArgMatches, error::ErrorKind};
use std::io;
use tracing::Level;
use yandex_wiki_cli_app::{
    cli::{self, Cli},
    error::AppError,
    run,
};

fn main() -> anyhow::Result<()> {
    let mut command = cli::command();
    let matches = command.get_matches_mut();
    let args = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    if !args.quiet {
        let level = if args.verbose {
            Level::DEBUG
        } else {
            Level::INFO
        };
        tracing_subscriber::fmt()
            .with_writer(io::stderr)
            .without_time()
            .with_target(false)
            .with_ansi(false)
            .with_max_level(level)
            .init();
    }
    match run(args, &matches, io::stdout().lock()) {
        Err(AppError::Usage(reason)) => command.error(ErrorKind::ValueValidation, reason).exit(),
        result => result.context("command failed"),
    }
}
