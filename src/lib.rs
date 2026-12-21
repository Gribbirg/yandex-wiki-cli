mod catalog;
pub mod cli;
pub mod error;
mod output;
mod request;
mod transport;

use catalog::OPERATIONS;
use clap::ArgMatches;
use cli::Cli;
use error::AppError;
use request::Request;
use serde_json::json;
use std::{io::Write, path::Path};

pub fn run(args: Cli, matches: &ArgMatches, mut writer: impl Write) -> Result<(), AppError> {
    tracing::debug!(dry_run = args.dry_run, "running command");
    if let Some((op, params)) = cli::selection(matches) {
        let request = Request::prepare(op, params, args.dry_run)?;
        let output = if op.download {
            params.get_one::<String>("output").map(Path::new)
        } else {
            None
        };
        if let Some(path) = output
            && path.try_exists()?
        {
            return Err(AppError::Usage("--output must name a new file".into()));
        }
        let value = if args.dry_run {
            request.preview(op, output)
        } else {
            transport::send(&request, output)?
        };
        output::write(writer, &value, args.json)?;
    } else if matches.subcommand_name() == Some("catalog") {
        if args.json {
            output::write(writer, &json!({"operations":&*OPERATIONS}), true)?;
        } else {
            for op in OPERATIONS.iter() {
                writeln!(writer, "{:<30} {:<6} {}", op.command, op.method, op.path)?;
            }
        }
    } else {
        let version = env!("CARGO_PKG_VERSION");
        if args.json {
            output::write(
                writer,
                &json!({"name":"ywiki","version":version,"dry_run":args.dry_run}),
                true,
            )?;
        } else {
            let prefix = if args.dry_run { "[dry-run] " } else { "" };
            writeln!(writer, "{prefix}ywiki {version}")?;
        }
    }
    Ok(())
}
