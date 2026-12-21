use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Operation {
    pub command: &'static str,
    pub summary: &'static str,
    pub method: &'static str,
    pub path: &'static str,
    pub docs: &'static str,
    #[serde(default)]
    pub query: Vec<&'static str>,
    #[serde(default)]
    pub required_query: Vec<&'static str>,
    #[serde(default)]
    pub body: Vec<&'static str>,
    #[serde(default)]
    pub required_body: Vec<&'static str>,
    #[serde(default)]
    pub upload: bool,
    #[serde(default)]
    pub download: bool,
    #[serde(default)]
    pub write: bool,
}

pub(crate) static OPERATIONS: LazyLock<Vec<Operation>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("operations.json"))
        .expect("invalid embedded operation catalog")
});

impl Operation {
    pub fn path_keys(&self) -> impl Iterator<Item = &'static str> {
        self.path
            .split('/')
            .filter_map(|s| s.strip_prefix('{')?.strip_suffix('}'))
    }

    pub fn flag(&self, key: &str) -> String {
        match key {
            "idx" if self.path.starts_with("/v1/grids/") => "grid-id".into(),
            "idx" if self.command == "recovery restore" => "token".into(),
            "idx" => "page-id".into(),
            "dry_run" => "server-dry-run".into(),
            key => key.replace('_', "-"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_known_reads_skip_apply() {
        for op in OPERATIONS.iter() {
            assert_eq!(
                op.write,
                op.method != "GET" && !matches!(op.command, "search" | "grids suggest-column"),
                "{}",
                op.command
            );
        }
    }
}
