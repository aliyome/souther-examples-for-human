use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::model::SourceLocation;

#[derive(Debug, Clone, Default)]
pub struct SourceResolver {
    sources: BTreeMap<String, String>,
    cli_paths: Vec<PathBuf>,
}

impl SourceResolver {
    pub fn new(sources: BTreeMap<String, String>, cli_paths: Vec<PathBuf>) -> Self {
        Self { sources, cli_paths }
    }

    pub fn display_name(&self, source_id: &str) -> Option<&str> {
        self.sources.get(source_id).map(|s| s.as_str())
    }

    pub fn resolve_path(&self, source_id: &str) -> Option<PathBuf> {
        let source_name = self.sources.get(source_id)?;
        let direct = Path::new(source_name);
        if direct.is_file() {
            return Some(direct.to_path_buf());
        }

        let target_file_name = direct.file_name();
        for candidate in &self.cli_paths {
            let matches = candidate == direct
                || candidate.ends_with(direct)
                || (target_file_name.is_some() && candidate.file_name() == target_file_name);
            if matches && candidate.is_file() {
                return Some(candidate.clone());
            }
        }

        None
    }

    pub fn read_line(&self, loc: &SourceLocation) -> Option<String> {
        if loc.line == 0 {
            return None;
        }
        let path = self.resolve_path(&loc.source_id)?;
        let content = std::fs::read_to_string(path).ok()?;
        content
            .lines()
            .nth(loc.line - 1)
            .map(|line| line.trim_end_matches('\r').to_string())
    }
}
