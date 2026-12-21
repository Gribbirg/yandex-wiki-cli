use std::{fs, path::Path};

use clap::Command;

use yandex_wiki_cli_app::cli;

#[test]
fn skill_follows_public_commands() {
    let cli = cli::command();
    let root = Path::new("skills").join(cli.get_name());
    check_group(&cli, &root.join("SKILL.md"), cli.get_name(), "references");
}

fn check_group(group: &Command, page: &Path, prefix: &str, folder: &str) {
    let text = fs::read_to_string(page).unwrap_or_else(|e| panic!("{}: {e}", page.display()));
    let usage = format!("{prefix} ");
    for child in group.get_subcommands().filter(|c| !c.is_hide_set()) {
        let name = child.get_name();
        let listed = text.split('`').skip(1).step_by(2).any(|code| {
            let local = code.strip_prefix(&usage).unwrap_or(code);
            local.split_whitespace().next() == Some(name)
        });
        assert!(listed, "Missing {prefix} {name} in {}", page.display());

        if child.get_subcommands().any(|c| !c.is_hide_set()) {
            // Each group owns a page beside the directory for its children.
            let link = format!("{folder}/{name}.md");
            assert!(
                text.contains(&format!("]({link})")),
                "Missing {link} in {prefix}"
            );
            check_group(
                child,
                &page.parent().unwrap().join(link),
                &format!("{prefix} {name}"),
                name,
            );
        }
    }
}
