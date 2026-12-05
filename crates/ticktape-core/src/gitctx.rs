use std::path::Path;
use std::process::Command;

use chrono::{DateTime, Utc};

use crate::error::{CoreError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitCommit {
    pub hash: String,
    pub summary: String,
}

pub fn list_commits(
    repo_path: &Path,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<Vec<GitCommit>> {
    if !repo_path.exists() {
        return Err(CoreError::Invalid(format!(
            "git repository path does not exist: {}",
            repo_path.display()
        )));
    }
    let since_s = since.to_rfc3339();
    let until_s = until.to_rfc3339();
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_path)
        .arg("log")
        .arg(format!("--since={since_s}"))
        .arg(format!("--until={until_s}"))
        .arg("--format=%H%x09%s")
        .arg("--no-color")
        .output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(CoreError::Invalid(format!(
            "git log failed: {}",
            if stderr.is_empty() {
                "unknown error".to_string()
            } else {
                stderr
            }
        )));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut commits = Vec::new();
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((hash, summary)) = line.split_once('\t') {
            commits.push(GitCommit {
                hash: hash.trim().to_string(),
                summary: summary.trim().to_string(),
            });
        } else {
            commits.push(GitCommit {
                hash: String::new(),
                summary: line.to_string(),
            });
        }
    }
    Ok(commits)
}
