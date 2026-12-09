//! `.sloplens.json` project configuration.

use crate::rules::{RuleId, Severity, parse_rule};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub max_score: Option<f64>,
    pub fail_on: Option<String>,
    pub exclude: Vec<String>,
    pub ignore: Vec<String>,
    /// rule -> "error" | "warning" | "off"
    pub severity: HashMap<String, String>,
    /// rule -> weight
    pub weights: HashMap<String, u32>,
    /// Where `--save` writes reports, and whether it keeps dated copies.
    pub reports: ReportsConfig,
    /// Baseline file, relative to the project root (default `.sloplens-baseline.json`).
    pub baseline: Option<String>,
    /// Set by `--no-baseline`; never read from the file.
    #[serde(skip)]
    pub no_baseline: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReportsConfig {
    pub dir: Option<String>,
    pub history: bool,
}

impl Config {
    pub fn load(root: &Path, explicit: Option<&Path>) -> Result<Config, String> {
        let path = match explicit {
            Some(p) => Some(p.to_path_buf()),
            None => [".sloplens.json", "sloplens.json"].iter().map(|n| root.join(n)).find(|p| p.exists()),
        };
        let Some(path) = path else {
            return Ok(Config::default());
        };
        let raw = std::fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let cfg: Config = serde_json::from_str(&raw).map_err(|e| format!("invalid config {}: {e}", path.display()))?;
        for key in cfg.ignore.iter().chain(cfg.severity.keys()).chain(cfg.weights.keys()) {
            if parse_rule(key).is_none() {
                return Err(format!("unknown rule \"{key}\" in {}", path.display()));
            }
        }
        Ok(cfg)
    }

    pub fn ignored(&self, id: RuleId) -> bool {
        self.ignore.iter().any(|k| parse_rule(k) == Some(id))
    }

    /// `Some(None)` = rule turned off, `Some(Some(s))` = new severity.
    pub fn severity_override(&self, id: RuleId) -> Option<Option<Severity>> {
        self.severity.iter().find(|(k, _)| parse_rule(k) == Some(id)).map(|(_, v)| match v.as_str() {
            "error" => Some(Severity::Error),
            "warning" => Some(Severity::Warning),
            _ => None,
        })
    }

    pub fn weight_override(&self, id: RuleId) -> Option<u32> {
        self.weights.iter().find(|(k, _)| parse_rule(k) == Some(id)).map(|(_, w)| *w)
    }
}
