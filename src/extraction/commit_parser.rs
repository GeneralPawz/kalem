//! Extract annotations and structured commit metadata from Git history.
//!
//! @problem Commit messages already record the *why* of a change, but
//! that rationale never reaches generated documentation. Without a
//! convention to surface it, the most provenance-rich text in any
//! repository is invisible to publication tooling.
//!
//! @contribution A trailer-aware extractor that reads `git log` from
//! the working tree, parses lines such as `Research-Contribution: ...`
//! into structured annotations, and includes commit SHA + message
//! position in the source location. Additionally produces a
//! `Vec<CommitEntry>` for the changelog projection target.
//!
//! @tradeoff We shell out to `git` rather than depending on `git2` to
//! avoid pulling in `libgit2`. The cost is one process per repository
//! scan; the gain is a leaner dependency tree.

use std::path::Path;
use std::process::Command;

use anyhow::Result;

use crate::extraction::parse_annotations_from_text;
use crate::model::annotation::Annotation;
use crate::model::corpus::CommitEntry;

/// Result of parsing Git history: annotations from trailers plus
/// structured commit entries for the changelog.
pub struct CommitParseResult {
    pub annotations: Vec<Annotation>,
    pub commits: Vec<CommitEntry>,
}

/// Parse the Git log, returning both annotations and commit entries.
pub fn parse_repo(repo_root: &Path) -> Result<CommitParseResult> {
    // %H = full SHA, %aI = author date ISO, %s = subject, %b = body
    let output = Command::new("git")
        .args([
            "log",
            "--pretty=format:%H%n%aI%n%s%n%b%n--END--",
        ])
        .current_dir(repo_root)
        .output();
    let Ok(output) = output else {
        return Ok(CommitParseResult {
            annotations: Vec::new(),
            commits: Vec::new(),
        });
    };
    if !output.status.success() {
        return Ok(CommitParseResult {
            annotations: Vec::new(),
            commits: Vec::new(),
        });
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut annotations = Vec::new();
    let mut commits = Vec::new();
    let virt = repo_root.join("git-log");

    let mut sha = String::new();
    let mut date = String::new();
    let mut subject = String::new();
    let mut body = String::new();
    let mut line_num: u8 = 0; // 0=sha, 1=date, 2=subject, 3+=body

    for line in stdout.lines() {
        if line == "--END--" {
            // Extract @-annotations from the body text.
            let label = format!("{}@{}", virt.display(), sha);
            let p = std::path::PathBuf::from(label);
            annotations.extend(parse_annotations_from_text(&body, &p, 0));

            // Collect research trailers from the body.
            let trailers: Vec<String> = body
                .lines()
                .filter(|l| l.starts_with("Research-"))
                .map(|l| l.to_string())
                .collect();

            commits.push(CommitEntry {
                sha: sha.clone(),
                date: date.clone(),
                subject: subject.clone(),
                trailers,
            });

            sha.clear();
            date.clear();
            subject.clear();
            body.clear();
            line_num = 0;
        } else {
            match line_num {
                0 => {
                    sha = line.to_string();
                    line_num = 1;
                }
                1 => {
                    date = line.to_string();
                    line_num = 2;
                }
                2 => {
                    subject = line.to_string();
                    line_num = 3;
                }
                _ => {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
    }
    Ok(CommitParseResult {
        annotations,
        commits,
    })
}
