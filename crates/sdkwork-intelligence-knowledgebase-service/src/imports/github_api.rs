use std::sync::Arc;
use std::time::Duration;

use sdkwork_open_core::HttpTransport;
use sdkwork_open_core::transport::ReqwestTransport;
use sdkwork_open_github::{
    GitHubImportClient, GitHubTreeEntry, ParsedGitHubRepo as OpenGitHubRepo,
};
pub use sdkwork_open_github::GitHubCommitFile;
use sdkwork_utils_rust::is_blank;
use thiserror::Error;

const GITHUB_IMPORT_USER_AGENT: &str = "SDKWork-Knowledgebase-GitImport/1.0";
const MAX_IMPORT_FILES: usize = 64;
const MAX_FILE_BYTES: usize = 512 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedGitHubRepo {
    pub owner: String,
    pub repo: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubImportFile {
    pub path: String,
    pub use_private_api: bool,
}

#[derive(Debug, Error)]
pub enum GitHubApiError {
    #[error("invalid git import request: {0}")]
    InvalidRequest(String),
    #[error("github api request failed: {0}")]
    Upstream(String),
}

pub fn parse_github_repo_url(repo_url: &str) -> Result<ParsedGitHubRepo, GitHubApiError> {
    sdkwork_open_github::parse_repo_url(repo_url)
        .map(parsed_parts)
        .map_err(|_| {
            GitHubApiError::InvalidRequest(
                "only public HTTPS GitHub repository URLs are supported".to_string(),
            )
        })
}

fn parsed_parts(parsed: OpenGitHubRepo) -> ParsedGitHubRepo {
    ParsedGitHubRepo {
        owner: parsed.owner,
        repo: parsed.repo,
    }
}

pub fn normalize_branch(branch: Option<&str>) -> String {
    branch
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("main")
        .to_string()
}

pub fn build_public_raw_source_url(owner: &str, repo: &str, branch: &str, path: &str) -> String {
    sdkwork_open_github::raw_source_url(owner, repo, branch, path)
}

pub fn is_importable_path(path: &str, size: Option<u64>) -> bool {
    if path.contains("..") || path.starts_with('/') {
        return false;
    }
    if let Some(size) = size {
        if size > MAX_FILE_BYTES as u64 {
            return false;
        }
    }
    let lower = path.to_ascii_lowercase();
    let Some(dot) = lower.rfind('.') else {
        return false;
    };
    matches!(
        &lower[dot..],
        ".md"
            | ".markdown"
            | ".txt"
            | ".json"
            | ".yaml"
            | ".yml"
            | ".toml"
            | ".csv"
            | ".ts"
            | ".tsx"
            | ".js"
            | ".jsx"
            | ".py"
            | ".java"
            | ".go"
            | ".rs"
            | ".html"
            | ".htm"
            | ".css"
            | ".xml"
    )
}

pub async fn list_importable_github_files(
    owner: &str,
    repo: &str,
    branch: &str,
    access_token: Option<&str>,
) -> Result<Vec<GitHubImportFile>, GitHubApiError> {
    let client = github_import_client(access_token)?;
    let branch_sha = client
        .resolve_branch(owner, repo, branch)
        .await
        .map_err(map_import_error)?;
    let entries = client
        .list_tree(owner, repo, &branch_sha)
        .await
        .map_err(map_import_error)?;
    let use_private_api = access_token.is_some();
    let mut paths = entries
        .into_iter()
        .filter_map(tree_blob_path)
        .collect::<Vec<_>>();
    paths.sort();
    if paths.is_empty() {
        return Err(GitHubApiError::InvalidRequest(
            "no importable text or markdown files were found in the repository".to_string(),
        ));
    }
    Ok(paths
        .into_iter()
        .take(MAX_IMPORT_FILES)
        .map(|path| GitHubImportFile {
            path,
            use_private_api,
        })
        .collect())
}

fn tree_blob_path(entry: GitHubTreeEntry) -> Option<String> {
    if entry.entry_type != "blob" {
        return None;
    }
    is_importable_path(&entry.path, entry.size).then_some(entry.path)
}

pub async fn fetch_github_file_content(
    owner: &str,
    repo: &str,
    branch: &str,
    path: &str,
    access_token: Option<&str>,
) -> Result<String, GitHubApiError> {
    let client = github_import_client(access_token)?;
    let bytes = client
        .fetch_raw_file(owner, repo, path, branch, MAX_FILE_BYTES)
        .await
        .map_err(|error| map_file_error(error, path))?;
    let text = String::from_utf8(bytes).map_err(|_| {
        GitHubApiError::InvalidRequest(format!("file \"{path}\" is not valid UTF-8 text"))
    })?;
    if is_blank(Some(text.as_str())) {
        return Err(GitHubApiError::InvalidRequest(format!(
            "file \"{path}\" is empty"
        )));
    }
    Ok(text)
}

pub async fn create_github_commit(
    owner: &str,
    repo: &str,
    branch: &str,
    access_token: Option<&str>,
    message: &str,
    files: &[GitHubCommitFile],
) -> Result<String, GitHubApiError> {
    if files.is_empty() {
        return Err(GitHubApiError::InvalidRequest(
            "at least one file is required to create a git commit".to_string(),
        ));
    }
    let token = access_token
        .filter(|value| !is_blank(Some(value)))
        .ok_or_else(|| {
            GitHubApiError::InvalidRequest(
                "git_access_token is required to push commits to GitHub".to_string(),
            )
        })?;
    for file in files {
        if file.content.len() > MAX_FILE_BYTES {
            return Err(GitHubApiError::InvalidRequest(format!(
                "file \"{}\" exceeds the {MAX_FILE_BYTES} byte sync limit",
                file.path
            )));
        }
    }
    let client = github_import_client(Some(token))?;
    client
        .create_commit(owner, repo, branch, message, files)
        .await
        .map_err(map_import_error)
}

fn github_import_client(access_token: Option<&str>) -> Result<GitHubImportClient, GitHubApiError> {
    let transport: Arc<dyn HttpTransport> = Arc::new(
        ReqwestTransport::new(Duration::from_secs(30))
            .map_err(|error| GitHubApiError::Upstream(error.to_string()))?,
    );
    Ok(GitHubImportClient::new(
        transport,
        access_token,
        GITHUB_IMPORT_USER_AGENT,
    ))
}

fn map_import_error(error: sdkwork_open_core::Error) -> GitHubApiError {
    GitHubApiError::Upstream(error.to_string())
}

fn map_file_error(error: sdkwork_open_core::Error, path: &str) -> GitHubApiError {
    match &error {
        sdkwork_open_core::Error::Provider { code, .. } if code == "GITHUB_FILE_TOO_LARGE" => {
            GitHubApiError::InvalidRequest(format!(
                "file \"{path}\" exceeds the {MAX_FILE_BYTES} byte import limit"
            ))
        }
        _ => map_import_error(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_github_repo_url_accepts_https_repo_urls() {
        let parsed = parse_github_repo_url("https://github.com/octocat/Hello-World.git").unwrap();
        assert_eq!(parsed.owner, "octocat");
        assert_eq!(parsed.repo, "Hello-World");
    }

    #[test]
    fn parse_github_repo_url_rejects_plain_http() {
        assert!(parse_github_repo_url("http://github.com/octocat/Hello-World").is_err());
    }
}
