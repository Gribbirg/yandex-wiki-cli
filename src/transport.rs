use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

use reqwest::blocking::{Client, Response};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};
use reqwest::{Method, StatusCode, redirect};
use serde_json::{Value, json};

use crate::error::AppError::{self, Transport};
use crate::request::{Body, Request};

const API: &str = "https://api.wiki.yandex.net";

pub(crate) fn send(request: &Request, output: Option<&Path>) -> Result<Value, AppError> {
    let headers = credentials(|name| std::env::var(name).ok())?;
    execute(API, headers, request, output)
}

fn credentials(read: impl Fn(&str) -> Option<String>) -> Result<HeaderMap, AppError> {
    let get = |name| read(name).filter(|v| !v.trim().is_empty());
    let auth = match (get("WIKI_TOKEN"), get("WIKI_IAM_TOKEN")) {
        (Some(token), None) => format!("OAuth {token}"),
        (None, Some(token)) => format!("Bearer {token}"),
        _ => {
            return Err(Transport(
                "set exactly one of WIKI_TOKEN or WIKI_IAM_TOKEN".into(),
            ));
        }
    };
    let (name, id) = match (get("WIKI_ORG_ID"), get("WIKI_CLOUD_ORG_ID")) {
        (Some(_), None) if auth.starts_with("Bearer ") => {
            return Err(Transport(
                "WIKI_IAM_TOKEN requires WIKI_CLOUD_ORG_ID".into(),
            ));
        }
        (Some(id), None) => ("x-org-id", id),
        (None, Some(id)) => ("x-cloud-org-id", id),
        _ => {
            return Err(Transport(
                "set exactly one of WIKI_ORG_ID or WIKI_CLOUD_ORG_ID".into(),
            ));
        }
    };
    let mut headers = HeaderMap::new();
    let mut authorization =
        HeaderValue::from_str(&auth).map_err(|_| Transport("invalid Wiki token header".into()))?;
    authorization.set_sensitive(true);
    headers.insert(AUTHORIZATION, authorization);
    headers.insert(
        name,
        HeaderValue::from_str(&id)
            .map_err(|_| Transport("invalid Wiki organization header".into()))?,
    );
    Ok(headers)
}

fn http_error(err: reqwest::Error) -> AppError {
    let reason = if err.is_timeout() {
        "request timed out"
    } else if err.is_connect() {
        "connection failed, check network and TLS settings"
    } else {
        "HTTP request failed"
    };
    Transport(format!("{reason} ({})", err.without_url()))
}

fn execute(
    base: &str,
    headers: HeaderMap,
    request: &Request,
    output: Option<&Path>,
) -> Result<Value, AppError> {
    if request.download != output.is_some() {
        return Err(Transport(
            "use --output only and always for downloads".into(),
        ));
    }
    let builder = Client::builder()
        .redirect(redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .user_agent(concat!("ywiki/", env!("CARGO_PKG_VERSION")));
    #[cfg(test)]
    let builder = builder.no_proxy();
    let client = builder.build().map_err(http_error)?;
    let method = Method::from_bytes(request.method.as_bytes())
        .map_err(|_| Transport("invalid HTTP method".into()))?;
    let req = client
        .request(method, format!("{base}{}", request.path))
        .headers(headers)
        .query(&request.query);
    let req = match &request.body {
        Body::Empty => req,
        Body::Json(value) => req.json(value),
        Body::Binary(path) => {
            let file = File::open(path).map_err(|err| {
                Transport(format!(
                    "cannot open upload file {} ({err})",
                    path.display()
                ))
            })?;
            req.header(CONTENT_TYPE, "application/octet-stream")
                .body(file)
        }
    };
    let response = req.send().map_err(http_error)?;
    let status = response.status();
    if !status.is_success() {
        return Err(status_error(status));
    }
    if let Some(path) = output {
        if status != StatusCode::OK {
            return Err(Transport(format!(
                "expected HTTP 200 for download, got {status}"
            )));
        }
        return download(response, path);
    }
    let bytes = response.bytes().map_err(http_error)?;
    if bytes.is_empty() {
        return Ok(json!({"status": status.as_u16()}));
    }
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|err| Transport(format!("invalid JSON in Wiki response ({err})")))?;
    Ok(if value.is_object() {
        value
    } else {
        json!({"result": value})
    })
}

fn status_error(status: StatusCode) -> AppError {
    // The response body may include private content or echoed credentials.
    let hint = match status {
        StatusCode::UNAUTHORIZED => "check the token and its expiration",
        StatusCode::FORBIDDEN => "check the organization ID, token scopes and page permissions",
        StatusCode::NOT_FOUND => "check page and resource identifiers",
        StatusCode::TOO_MANY_REQUESTS => "rate limit reached, retry later",
        _ if status.is_redirection() => "redirect refused to protect credentials",
        _ if status.is_server_error() => {
            "Wiki service failure, check the operation before retrying"
        }
        _ => "check request parameters and body",
    };
    Transport(format!("Wiki API HTTP {status}, {hint}"))
}

fn download(mut response: Response, path: &Path) -> Result<Value, AppError> {
    let mut file = File::create_new(path).map_err(|err| {
        Transport(format!(
            "cannot create download file {} ({err})",
            path.display()
        ))
    })?;
    let result = io::copy(&mut response, &mut file).and_then(|bytes| file.flush().map(|_| bytes));
    drop(file);
    match result {
        Ok(bytes) => Ok(json!({"output": path.display().to_string(), "bytes": bytes})),
        Err(err) => {
            let mut message = format!("download failed ({err})");
            if let Err(cleanup) = fs::remove_file(path) {
                message.push_str(&format!(
                    ", could not remove partial file {} ({cleanup})",
                    path.display()
                ));
            }
            Err(Transport(message))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};

    fn mock(response: &'static [u8]) -> (String, JoinHandle<(String, Vec<u8>)>) {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", socket.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = socket.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(&stream);
            let mut headers = String::new();
            while !headers.ends_with("\r\n\r\n") {
                assert_ne!(reader.read_line(&mut headers).unwrap(), 0);
            }
            let length = headers
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            stream.write_all(response).unwrap();
            (headers, body)
        });
        (base, server)
    }

    fn oauth() -> HeaderMap {
        credentials(|name| match name {
            "WIKI_TOKEN" => Some("mock-oauth".into()),
            "WIKI_ORG_ID" => Some("123".into()),
            _ => None,
        })
        .unwrap()
    }

    fn request() -> Request {
        Request {
            method: "GET".into(),
            path: "/v1/pages".into(),
            query: vec![("slug".into(), "x/y z".into())],
            body: Body::Empty,
            download: false,
        }
    }

    #[test]
    fn sends_auth_and_encodes_query() {
        let (base, server) = mock(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\n[1]");
        assert_eq!(
            execute(&base, oauth(), &request(), None).unwrap(),
            json!({"result":[1]})
        );
        let headers = server.join().unwrap().0.to_ascii_lowercase();
        assert!(headers.starts_with("get /v1/pages?slug=x%2fy+z http/1.1"));
        assert!(headers.contains("authorization: oauth mock-oauth\r\n"));
        assert!(headers.contains("x-org-id: 123\r\n"));
    }

    #[test]
    fn rejects_missing_or_conflicting_credentials() {
        assert!(credentials(|_| None).is_err());
        assert!(credentials(|_| Some("mock".into())).is_err());
        assert!(
            credentials(
                |name| matches!(name, "WIKI_IAM_TOKEN" | "WIKI_ORG_ID").then(|| "mock".into())
            )
            .is_err()
        );
    }

    #[test]
    fn sends_binary_bytes_with_cloud_headers() {
        let headers = credentials(|name| match name {
            "WIKI_IAM_TOKEN" => Some("mock-iam".into()),
            "WIKI_CLOUD_ORG_ID" => Some("cloud".into()),
            _ => None,
        })
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("upload.bin");
        fs::write(&path, [0, 255, 1]).unwrap();
        let req = Request {
            method: "PUT".into(),
            body: Body::Binary(path),
            ..request()
        };
        let (base, server) = mock(b"HTTP/1.1 204 No Content\r\n\r\n");
        assert_eq!(
            execute(&base, headers, &req, None).unwrap(),
            json!({"status":204})
        );
        let (headers, body) = server.join().unwrap();
        let headers = headers.to_ascii_lowercase();
        assert!(headers.contains("authorization: bearer mock-iam\r\n"));
        assert!(headers.contains("x-cloud-org-id: cloud\r\n"));
        assert!(headers.contains("content-type: application/octet-stream\r\n"));
        assert_eq!(body, [0, 255, 1]);
    }

    #[test]
    fn downloads_exclusively_and_removes_partial_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("saved");
        let req = Request {
            download: true,
            ..request()
        };
        let (base, _server) = mock(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nabc");
        assert!(execute(&base, oauth(), &req, Some(&path)).is_err());
        assert!(!path.exists());
        let (base, _server) = mock(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc");
        assert_eq!(
            execute(&base, oauth(), &req, Some(&path)).unwrap()["bytes"],
            3
        );
        let (base, _server) = mock(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\ndef");
        assert!(execute(&base, oauth(), &req, Some(&path)).is_err());
        assert_eq!(fs::read(path).unwrap(), b"abc");
    }

    #[test]
    fn reports_status_without_echoing_body_or_following_redirects() {
        let (base, _server) =
            mock(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 10\r\n\r\nmock-oauth");
        let error = execute(&base, oauth(), &request(), None)
            .unwrap_err()
            .to_string();
        assert!(error.contains("403"));
        assert!(!error.contains("mock-oauth"));
        let (base, _server) =
            mock(b"HTTP/1.1 302 Found\r\nLocation: /other\r\nContent-Length: 0\r\n\r\n");
        let error = execute(&base, oauth(), &request(), None)
            .unwrap_err()
            .to_string();
        assert!(error.contains("302"));
    }
}
