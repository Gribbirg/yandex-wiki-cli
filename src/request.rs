use crate::{
    catalog::Operation,
    error::AppError::{self, Usage},
};
use clap::ArgMatches;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub(crate) enum Body {
    Empty,
    Json(Value),
    Binary(PathBuf),
}

pub(crate) struct Request {
    pub method: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub body: Body,
    pub download: bool,
}

fn uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

fn validate(op: &Operation, key: &str, s: &str) -> Result<(), AppError> {
    let flag = op.flag(key);
    let number = s.parse::<u64>().ok();
    let valid = match flag.as_str() {
        "grid-id" | "session-id" | "token" => uuid(s),
        "page-id" | "comment-id" | "file-id" | "revision-id" | "revision" => number.is_some(),
        "part-number" => matches!(number, Some(1..=10000)),
        "page-size" if op.command == "pages revisions" => matches!(number, Some(1..=50)),
        "page-size" => matches!(number, Some(1..=100)),
        "slug" => !s.trim().is_empty() && !s.contains("://"),
        _ => !s.trim().is_empty(),
    };
    if !valid || (op.path_keys().any(|k| k == key) && matches!(s, "." | "..")) {
        return Err(Usage(format!(
            "invalid --{flag} for {} (see --help)",
            op.command
        )));
    }
    Ok(())
}

impl Request {
    pub fn prepare(op: &Operation, args: &ArgMatches, dry_run: bool) -> Result<Self, AppError> {
        if op.write && dry_run && args.get_flag("apply") {
            return Err(Usage("choose either --apply or --dry-run".into()));
        }
        if op.write && !dry_run && !args.get_flag("apply") {
            return Err(Usage(format!(
                "{} requires --apply to send changes or --dry-run to preview",
                op.command
            )));
        }
        let mut path = op.path.to_string();
        for key in op.path_keys() {
            let value = args.get_one::<String>(key).expect("required path argument");
            validate(op, key, value)?;
            let encoded = utf8_percent_encode(value, SEGMENT);
            path = path.replace(&format!("{{{key}}}"), &encoded.to_string());
        }
        let mut query = vec![];
        for &key in &op.query {
            if let Some(value) = args.get_one::<String>(key) {
                validate(op, key, value)?;
                query.push((key.to_owned(), value.clone()));
            }
        }
        let body = if op.upload {
            let path = PathBuf::from(args.get_one::<String>("input").unwrap());
            if !path.is_file() {
                return Err(Usage("--input must name an existing file".into()));
            }
            Body::Binary(path)
        } else if op.body.is_empty() {
            Body::Empty
        } else {
            read_body(op, args)?
        };
        Ok(Self {
            method: op.method.to_owned(),
            path,
            query,
            body,
            download: op.download,
        })
    }

    pub fn preview(&self, op: &Operation, output: Option<&Path>) -> Value {
        let path = if op.command == "recovery restore" {
            op.path.replace("{idx}", "[REDACTED]")
        } else {
            self.path.clone()
        };
        let query: BTreeMap<_, _> = self.query.iter().map(|(key, value)| (key, value)).collect();
        let body = match &self.body {
            Body::Empty => Value::Null,
            Body::Json(value) => value.clone(),
            Body::Binary(path) => json!({"input":path}),
        };
        json!({"dry_run":true,"method":self.method,"path":path,"query":query,"body":body,"output":output})
    }
}

fn read_body(op: &Operation, args: &ArgMatches) -> Result<Body, AppError> {
    let input = if let Some(value) = args.get_one::<String>("data") {
        value.to_owned()
    } else if let Some(file) = args.get_one::<String>("data-file") {
        if file == "-" {
            io::read_to_string(io::stdin().lock())?
        } else {
            fs::read_to_string(file)?
        }
    } else if op.command == "search" {
        let query = args.get_one::<String>("query").unwrap();
        if query.trim().is_empty() {
            return Err(Usage("empty --query".into()));
        }
        return Ok(Body::Json(json!({"query":query})));
    } else {
        return Ok(Body::Empty);
    };
    let value: Value = serde_json::from_str(input.trim_start_matches('\u{feff}'))
        .map_err(|e| Usage(format!("invalid JSON body: {e}")))?;
    if op.command == "access enable-invite" && value.is_null() {
        return Ok(Body::Json(value));
    }
    let fields = value
        .as_object()
        .ok_or_else(|| Usage("expected a JSON object".into()))?;
    for &key in &op.required_body {
        let v = &value[key];
        let valid = match key {
            "file_size" | "position" => v.is_u64(),
            "operations" | "upload_sessions" | "rows" | "row_ids" | "columns" | "column_slugs"
            | "cells" => v.is_array(),
            "page" => v.is_object(),
            _ => v.is_string(),
        };
        if !valid {
            return Err(Usage(format!("missing or invalid JSON field: {key}")));
        }
    }
    let choice: &[&str] = match op.command {
        "pages append" => &["body", "section", "anchor"],
        "grids suggest-column" => &["slug", "title"],
        "access grant" => &["user", "group"],
        _ => &[],
    };
    if !choice.is_empty() && choice.iter().filter(|&&key| !value[key].is_null()).count() != 1 {
        return Err(Usage(format!(
            "specify exactly one of {}",
            choice.join(", ")
        )));
    }
    if op.command == "search" {
        if value["query"].as_str().is_none_or(|v| v.trim().is_empty()) {
            return Err(Usage("empty search query".into()));
        }
        for (key, max) in [("limit", 50), ("cursor", 500)] {
            if fields.contains_key(key)
                && !value[key].as_u64().is_some_and(|n| (1..=max).contains(&n))
            {
                return Err(Usage(format!("expected {key} in 1..={max}")));
            }
        }
    }
    Ok(Body::Json(value))
}
