use crate::catalog::{OPERATIONS, Operation};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, CommandFactory, Parser};

#[derive(Parser)]
#[command(
    name = "ywiki",
    version,
    about,
    after_help = "Set WIKI_TOKEN and WIKI_ORG_ID for Yandex 360. Use --dry-run to preview offline.\nExamples: ywiki pages get --slug homepage --fields content\n          ywiki search --query 'release notes' --json"
)]
pub struct Cli {
    /// Emit one compact JSON object.
    #[arg(long, global = true)]
    pub json: bool,
    /// Include diagnostics on stderr.
    #[arg(short, long, global = true, conflicts_with = "quiet")]
    pub verbose: bool,
    /// Suppress diagnostics while keeping results and errors.
    #[arg(short, long, global = true)]
    pub quiet: bool,
    /// Validate and preview the request offline, without writing files.
    #[arg(long, id = "offline", global = true)]
    pub dry_run: bool,
}

const GROUPS: &[(&str, &str)] = &[
    ("pages", "Read and edit Wiki pages, history and links"),
    ("attachments", "List, attach, download and delete files"),
    ("resources", "Find files and grids on a page"),
    ("comments", "Manage discussions and replies"),
    ("grids", "Manage dynamic tables, rows, columns and cells"),
    ("spaces", "List spaces"),
    ("users", "Inspect the authenticated account"),
    ("access", "Manage permissions and invitations"),
    ("uploads", "Upload files in one or more parts"),
    ("operations", "Check asynchronous task status"),
    ("recovery", "Restore deleted pages"),
];

pub fn command() -> Command {
    let mut root = Cli::command().subcommand(
        Command::new("catalog").about("List REST commands, methods and routes offline"),
    );
    for op in OPERATIONS.iter().filter(|o| !o.command.contains(' ')) {
        root = root.subcommand(leaf(op.command, op));
    }
    for &(name, about) in GROUPS {
        let mut group = Command::new(name)
            .about(about)
            .subcommand_required(true)
            .arg_required_else_help(true);
        for op in OPERATIONS.iter() {
            if let Some((parent, child)) = op.command.split_once(' ')
                && parent == name
            {
                group = group.subcommand(leaf(child, op));
            }
        }
        root = root.subcommand(group);
    }
    root
}

fn leaf(name: &'static str, op: &Operation) -> Command {
    let mut cmd = Command::new(name).about(op.summary);
    let mut details = format!("{} {}\n{}", op.method, op.path, op.docs);
    for key in op.path_keys().chain(op.query.iter().copied()) {
        let flag = op.flag(key);
        let required = op.path_keys().any(|k| k == key) || op.required_query.contains(&key);
        let mut arg = Arg::new(key)
            .long(flag.clone())
            .required(required)
            .value_name(flag.to_uppercase());
        arg = match flag.as_str() {
            "grid-id" | "session-id" => arg.value_name("UUID"),
            "token" => arg
                .value_name("UUID")
                .help("Recovery token returned by pages delete"),
            "page-id" | "file-id" | "comment-id" | "revision-id" | "revision" => {
                arg.value_name("NUMBER")
            }
            "fields" => arg.help("Comma-separated extra response fields"),
            "slug" => arg.help("Relative Wiki path, e.g. team/project"),
            "url" => arg.help("Wiki attachment path, e.g. team/project/.files/report.pdf"),
            "cursor" => arg.help("Pagination cursor from a prior response"),
            "part-number" => arg.help("Part index from 1 to 10000"),
            "page-size" => arg.help(if op.command == "pages revisions" {
                "1 to 50"
            } else {
                "1 to 100"
            }),
            "server-dry-run" => arg
                .value_parser(["true", "false"])
                .help("Ask Wiki to validate a move remotely (requires --apply)"),
            "order-by" => match op.command {
                "pages grids" => arg.value_parser(["title", "created_at"]),
                "resources list" => arg.value_parser(["name_title", "created_at"]),
                "attachments list" => arg.value_parser(["name", "size", "created_at"]),
                _ => arg.value_parser(["created_at"]),
            },
            "order-direction" => arg.value_parser(["asc", "desc"]),
            "actuality" => arg.value_parser(["actual", "obsolete"]),
            "status-filter" => arg.value_parser(["resolved", "unresolved"]),
            "prevent-selflock" | "raise-on-redirect" | "is-silent" | "allow-merge"
            | "recursive" | "include-self" | "show-all" | "for-cluster" | "download"
            | "is-personal" => arg.value_parser(["true", "false"]),
            _ => arg,
        };
        cmd = cmd.arg(arg);
    }
    if !op.body.is_empty() {
        cmd = cmd
            .arg(
                Arg::new("data")
                    .long("data")
                    .value_name("JSON")
                    .help("Request body as a JSON object"),
            )
            .arg(
                Arg::new("data-file")
                    .long("data-file")
                    .value_name("PATH")
                    .help("Read UTF-8 JSON from a file or - for stdin"),
            );
        let mut input = ArgGroup::new("payload")
            .args(["data", "data-file"])
            .required(op.command != "access enable-invite");
        if op.command == "search" {
            cmd = cmd.arg(
                Arg::new("query")
                    .long("query")
                    .value_name("TEXT")
                    .help("Search text, use --data for filters and pagination"),
            );
            input = input.arg("query");
        }
        cmd = cmd.group(input);
        details.push_str(&format!("\nJSON fields: {}", op.body.join(", ")));
        if !op.required_body.is_empty() {
            details.push_str(&format!("\nRequired: {}", op.required_body.join(", ")));
        }
    }
    if op.upload {
        cmd = cmd.arg(
            Arg::new("input")
                .long("input")
                .required(true)
                .help("File containing the bytes of this part"),
        );
    }
    if op.download {
        cmd = cmd.arg(
            Arg::new("output")
                .long("output")
                .required(true)
                .help("New file to save the response to"),
        );
    }
    if op.write {
        cmd = cmd.arg(
            Arg::new("apply")
                .long("apply")
                .action(ArgAction::SetTrue)
                .conflicts_with("offline")
                .help("Send this change (required unless using --dry-run)"),
        );
    }
    match op.command {
        "pages append" => details.push_str("\nChoose exactly one of body, section or anchor."),
        "access grant" => details.push_str("\nChoose exactly one of user or group."),
        "grids suggest-column" => details.push_str("\nChoose exactly one of title or slug."),
        _ => {}
    }
    cmd.after_help(details)
}

pub(crate) fn selection(matches: &ArgMatches) -> Option<(&'static Operation, &ArgMatches)> {
    let (parent, sub) = matches.subcommand()?;
    if parent == "catalog" {
        return None;
    }
    let (name, args) = match sub.subcommand() {
        Some((child, args)) => (format!("{parent} {child}"), args),
        None => (parent.to_string(), sub),
    };
    Some((
        OPERATIONS
            .iter()
            .find(|op| op.command == name)
            .expect("catalog and parser disagree"),
        args,
    ))
}
