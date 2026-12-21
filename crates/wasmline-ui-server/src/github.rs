use anyhow::{bail, Context, Result};
use futures_util::StreamExt;
use serde_json::{json, Value};
use url::Url;

use crate::state::AppState;
use crate::wlm::inspect_wlm_bytes;

async fn fetch_limited(
    state: &AppState,
    url: &str,
    limit: usize,
    accept: Option<&str>,
) -> Result<Vec<u8>> {
    let mut request = state
        .http
        .get(url)
        .header("Accept", accept.unwrap_or("application/vnd.github+json"))
        .header("X-GitHub-Api-Version", "2022-11-28");
    if let Some(token) = &state.config.github_token {
        request = request.bearer_auth(token);
    }
    let response = request.send().await.context("GitHub request failed")?;
    if !response.status().is_success() {
        bail!("GitHub returned HTTP {}", response.status());
    }
    if let Some(length) = response.content_length() {
        if length as usize > limit {
            bail!("GitHub response exceeds {limit} bytes limit");
        }
    }
    let mut stream = response.bytes_stream();
    let mut output = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("reading GitHub response")?;
        if output.len() + chunk.len() > limit {
            bail!("GitHub response exceeds {limit} bytes limit");
        }
        output.extend_from_slice(&chunk);
    }
    Ok(output)
}

fn validate_url(url: &Url) -> Result<()> {
    if url.scheme() != "https" {
        bail!("only HTTPS GitHub URLs are supported");
    }
    if !url.username().is_empty() || url.password().is_some() {
        bail!("URLs with user information are not supported");
    }
    if url.port().is_some() && url.port() != Some(443) {
        bail!("only the default HTTPS port is supported");
    }
    Ok(())
}

fn release_to_json(release: &Value) -> Value {
    let assets = release
        .get("assets")
        .and_then(Value::as_array)
        .map(|assets| {
            assets
                .iter()
                .map(|asset| {
                    json!({
                        "name": asset.get("name").and_then(Value::as_str),
                        "size": asset.get("size").and_then(Value::as_u64),
                        "contentType": asset.get("content_type").and_then(Value::as_str),
                        "downloadUrl": asset.get("browser_download_url").and_then(Value::as_str),
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    json!({
        "tagName": release.get("tag_name").and_then(Value::as_str),
        "name": release.get("name").and_then(Value::as_str),
        "htmlUrl": release.get("html_url").and_then(Value::as_str),
        "publishedAt": release.get("published_at").and_then(Value::as_str),
        "prerelease": release.get("prerelease").and_then(Value::as_bool).unwrap_or(false),
        "draft": release.get("draft").and_then(Value::as_bool).unwrap_or(false),
        "assets": assets,
    })
}

async fn inspect_release_assets(state: &AppState, release: &Value) -> Option<Value> {
    let assets = release.get("assets")?.as_array()?;
    let manifest_asset = assets.iter().find(|asset| {
        let name = asset.get("name").and_then(Value::as_str).unwrap_or("");
        name == "manifest.wlm" || name.ends_with(".wlm")
    })?;
    let download_url = manifest_asset.get("browser_download_url")?.as_str()?;
    match fetch_limited(state, download_url, 2 * 1024 * 1024, Some("application/octet-stream")).await {
        Ok(bytes) => {
            let mut inspection = inspect_wlm_bytes(state, &bytes);
            if let Value::Object(map) = &mut inspection {
                map.insert(
                    "assetName".into(),
                    manifest_asset.get("name").cloned().unwrap_or(Value::Null),
                );
                map.insert("downloadUrl".into(), Value::String(download_url.to_string()));
            }
            Some(inspection)
        }
        Err(error) => Some(json!({ "error": format!("{error:#}") })),
    }
}

pub async fn resolve_github(state: &AppState, url_string: &str) -> Result<Value> {
    if state.config.offline {
        bail!("offline mode is enabled; GitHub access is disabled");
    }
    let url = Url::parse(url_string.trim()).context("invalid GitHub URL")?;
    validate_url(&url)?;
    let host = url.host_str().unwrap_or("").to_ascii_lowercase();

    if host == "raw.githubusercontent.com" {
        let path = url.path().trim_start_matches('/').to_string();
        let bytes = fetch_limited(state, url.as_str(), 2 * 1024 * 1024, Some("application/octet-stream")).await?;
        let inspection = if path.ends_with(".wlm") || path.ends_with("manifest.wlm") {
            Some(inspect_wlm_bytes(state, &bytes))
        } else {
            None
        };
        return Ok(json!({
            "kind": "raw",
            "url": url.as_str(),
            "sizeBytes": bytes.len(),
            "manifestInspection": inspection,
        }));
    }

    if host != "github.com" && host != "www.github.com" {
        bail!("only github.com and raw.githubusercontent.com URLs are supported");
    }
    let segments = url
        .path_segments()
        .map(|segments| segments.filter(|segment| !segment.is_empty()).collect::<Vec<_>>())
        .unwrap_or_default();
    if segments.len() < 2 {
        bail!("GitHub URL must contain owner and repository");
    }
    let owner = segments[0].to_string();
    let repo = segments[1].trim_end_matches(".git").to_string();

    // Direct release asset URL: https://github.com/{owner}/{repo}/releases/download/{tag}/{asset}
    if let Some(position) = segments.iter().position(|segment| *segment == "download") {
        if position >= 2 && segments.len() > position + 1 {
            let asset_name = segments.last().cloned().unwrap_or_default();
            let bytes = fetch_limited(state, url.as_str(), 2 * 1024 * 1024, Some("application/octet-stream")).await?;
            let inspection = if asset_name.ends_with(".wlm") {
                Some(inspect_wlm_bytes(state, &bytes))
            } else {
                None
            };
            return Ok(json!({
                "kind": "release-asset",
                "owner": owner,
                "repo": repo,
                "assetName": asset_name,
                "downloadUrl": url.as_str(),
                "sizeBytes": bytes.len(),
                "manifestInspection": inspection,
            }));
        }
    }

    // Blob URL: map to raw.githubusercontent.com.
    if let Some(position) = segments.iter().position(|segment| *segment == "blob") {
        if position >= 2 {
            let rest = segments[position + 1..].join("/");
            let raw_url = format!("https://raw.githubusercontent.com/{owner}/{repo}/{rest}");
            let bytes = fetch_limited(state, &raw_url, 2 * 1024 * 1024, Some("application/octet-stream")).await?;
            let inspection = if rest.ends_with(".wlm") {
                Some(inspect_wlm_bytes(state, &bytes))
            } else {
                None
            };
            return Ok(json!({
                "kind": "blob",
                "owner": owner,
                "repo": repo,
                "rawUrl": raw_url,
                "sizeBytes": bytes.len(),
                "manifestInspection": inspection,
            }));
        }
    }

    let (api_url, single) = if let Some(position) = segments.iter().position(|segment| *segment == "tag") {
        let tag = segments.get(position + 1).cloned().unwrap_or_default();
        if tag.is_empty() {
            bail!("GitHub release tag URL is missing the tag name");
        }
        (
            format!("https://api.github.com/repos/{owner}/{repo}/releases/tags/{tag}"),
            true,
        )
    } else {
        (
            format!("https://api.github.com/repos/{owner}/{repo}/releases?per_page=5"),
            false,
        )
    };
    let body = fetch_limited(state, &api_url, 2 * 1024 * 1024, None).await?;
    let payload: Value = serde_json::from_slice(&body).context("invalid GitHub API JSON")?;
    let raw_releases = if single {
        vec![payload]
    } else {
        payload.as_array().cloned().unwrap_or_default()
    };
    let mut releases = Vec::new();
    for release in raw_releases.iter().take(5) {
        let mut item = release_to_json(release);
        if let Some(inspection) = inspect_release_assets(state, release).await {
            if let Value::Object(map) = &mut item {
                map.insert("manifestInspection".into(), inspection);
            }
        }
        releases.push(item);
    }
    Ok(json!({
        "kind": "repository",
        "owner": owner,
        "repo": repo,
        "repositoryUrl": format!("https://github.com/{owner}/{repo}"),
        "releases": releases,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn offline_resolution_stops_before_any_network_request() {
        let state = crate::state::test_state().await;
        let error = resolve_github(&state, "https://github.com/example/repo").await.unwrap_err();
        assert_eq!(error.to_string(), "offline mode is enabled; GitHub access is disabled");
    }

    #[test]
    fn github_url_scheme_credentials_and_port_restrictions_remain() {
        for value in [
            "http://github.com/example/repo",
            "https://user@github.com/example/repo",
            "https://github.com:8443/example/repo",
        ] {
            assert!(validate_url(&Url::parse(value).unwrap()).is_err());
        }
        assert!(validate_url(&Url::parse("https://github.com/example/repo").unwrap()).is_ok());
    }
}
