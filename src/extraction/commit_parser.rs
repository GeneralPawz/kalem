//! Extract annotations from Git commit message trailers.
//!
//! @problem Commit messages already record the *why* of a change, but
//! that rationale never reaches generated documentation. Without a
//! convention to surface it, the most provenance-rich text in any
//! repository is invisible to publication tooling.
//!
//! @contribution A trailer-aware extractor that reads `git log` from
//! the working tree, parses lines such as `Research-Contribution: ...`
//! into structured annotations, and includes commit SHA + message
//! position in the source location.
//!
//! @tradeoff We shell out to `git` rather than depending on `git2` to
//! avoid pulling in `libgit2`. The cost is one process per repository
//! scan; the gain is a leaner dependency tree.

use std::path::Path;
use std::process::Command;

use anyhow::Result;

use crate::extraction::parse_annotations_from_text;
use crate::model::annotation::Annotation;

pub fn parse_repo(repo_root: &Path) -> Result<Vec<Annotation>> {
    let output = Command::new("git")
        .args(["log", "--pretty=format:%H%n%B%n--END--"])
        .current_dir(repo_root)
        .output();
    let Ok(output) = output else {
        // git not available or not a repo — return empty rather than fail.
        return Ok(Vec::new());
    };
    if !output.status.success() {
        return Ok(Vec::new());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut annotations = Vec::new();
    let virt = repo_root.join("git-log");
    let mut current_sha = String::new();
    let mut buf = String::new();
    for line in stdout.lines() {
        if line == "--END--" {
            let label = format!("{}@{}", virt.display(), current_sha);
            let p = std::path::PathBuf::from(label);
            annotations.extend(parse_annotations_from_text(&buf, &p, 0));
            buf.clear();
            current_sha.clear();
        } else if current_sha.is_empty() {
            current_sha = line.to_string();
        } else {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    Ok(annotations)
}
