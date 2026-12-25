use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

/// `souther examples --format json` のルート構造（schemaVersion 28 基準）。
/// 未知の schemaVersion や追加フィールドで失敗しないよう `#[serde(default)]` を広く適用する。
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawReport {
    #[serde(rename = "schemaVersion")]
    pub schema_version: Option<u64>,
    #[serde(rename = "compilerVersion")]
    pub compiler_version: Option<String>,
    pub status: String,
    pub adequacy: String,
    pub weakening: Vec<String>,
    #[serde(rename = "keptOpenBy")]
    pub kept_open_by: Vec<RawKeptOpen>,
    pub modules: Vec<RawModule>,
    pub sources: BTreeMap<String, String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawKeptOpen {
    pub kind: String,
    pub about: Option<Value>,
    #[serde(rename = "runSensitivity")]
    pub run_sensitivity: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawModule {
    pub module: String,
    pub status: String,
    pub weakening: Vec<String>,
    pub incompleteness: Vec<RawIncompleteness>,
    pub declarations: Vec<RawDeclaration>,
    pub behaviors: Vec<RawBehavior>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawIncompleteness {
    pub code: String,
    pub scope: String,
    pub subject: String,
    pub at: Option<RawLocation>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawDeclaration {
    pub name: String,
    pub obligations: Vec<RawBoundaryObligation>,
    pub findings: Vec<RawFinding>,
    pub excluded: Vec<RawExclusion>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawBoundaryObligation {
    #[serde(rename = "obligationId")]
    pub obligation_id: Value,
    pub point: Option<String>,
    pub rule: Option<String>,
    pub relation: Option<String>,
    pub axis: Option<String>,
    pub against: Option<String>,
    pub disposition: Option<String>,
    pub hit: Option<bool>,
    pub readings: Vec<RawReading>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawReading {
    pub behavior: Option<String>,
    pub axis: Option<String>,
    pub relation: Option<String>,
    pub against: Option<String>,
    pub hit: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawExclusion {
    #[serde(rename = "pointId")]
    pub point_id: Option<RawPointId>,
    pub point: Option<String>,
    pub label: Option<String>,
    #[serde(rename = "notOwed")]
    pub not_owed: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawPointId {
    pub location: Option<RawPointLocation>,
    pub level: Option<RawLevel>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawPointLocation {
    pub kind: Option<String>,
    pub side: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawLevel {
    pub kind: Option<String>,
    pub at: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawBehavior {
    pub name: String,
    pub implementation: Option<String>,
    pub rows: Option<usize>,
    pub pending: Option<usize>,
    #[serde(rename = "rowObligations")]
    pub row_obligations: Vec<RawRowObligation>,
    pub status: String,
    pub weakening: Vec<String>,
    pub signature: Option<RawSignature>,
    pub partition: Option<RawPartition>,
    pub branch: Option<RawBranch>,
    pub decision: Option<RawDecision>,
    pub interaction: Option<RawInteraction>,
    pub replacement: Option<RawReplacement>,
    #[serde(rename = "toBeChangedFirst")]
    pub to_be_changed_first: Option<RawToBeChangedFirst>,
    pub findings: Vec<RawFinding>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawInteraction {
    pub obligations: Vec<RawInteractionObligation>,
    pub groups: Vec<RawInteractionGroup>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawInteractionObligation {
    pub made: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawInteractionGroup {
    pub group: usize,
    pub factors: Vec<RawInteractionFactor>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawInteractionFactor {
    pub outcomes: Vec<Vec<RawInteractionOutcome>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawInteractionOutcome {
    pub kind: String,
    pub at: Option<String>,
    pub outcome: Option<String>,
    pub part: Option<usize>,
    pub construct: Option<RawInteractionConstruct>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawInteractionConstruct {
    pub module: Option<String>,
    pub definition: Option<String>,
    pub construct: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawToBeChangedFirst {
    pub figures: Vec<String>,
    #[serde(rename = "helpersAppliedToEachElement")]
    pub helpers_applied_to_each_element: Vec<RawHelperApplied>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawHelperApplied {
    pub helper: String,
    #[serde(rename = "applicationsAtMost")]
    pub applications_at_most: Option<usize>,
    #[serde(rename = "calledInside")]
    pub called_inside: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawRowObligation {
    pub disposition: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawSignature {
    pub status: Option<String>,
    pub output: Option<RawSignatureOutput>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawSignatureOutput {
    pub declared: Vec<String>,
    pub specified: Vec<String>,
    pub verified: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawPartition {
    pub axes: Vec<RawAxis>,
    pub obligations: Vec<RawBoundaryObligation>,
    pub pairs: Option<RawPairs>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawAxis {
    pub axis: Option<String>,
    pub path: Option<String>,
    #[serde(rename = "use")]
    pub use_kind: Option<String>,
    pub status: Option<String>,
    pub classes: Vec<String>,
    pub covered: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawPairs {
    pub total: usize,
    pub covered: usize,
    pub unknown: usize,
    pub status: Option<String>,
    pub between: Vec<RawPairBetween>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawPairBetween {
    pub one: Option<String>,
    pub other: Option<String>,
    pub total: usize,
    pub covered: usize,
    pub unknown: usize,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawBranch {
    pub status: Option<String>,
    pub obligations: Vec<RawBranchObligation>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawBranchObligation {
    #[serde(rename = "obligationId")]
    pub obligation_id: Value,
    pub label: Option<String>,
    pub kind: Option<String>,
    pub construct: Option<String>,
    pub at: Option<RawLocation>,
    pub disposition: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawDecision {
    pub obligations: Vec<RawDecisionObligation>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawDecisionObligation {
    #[serde(rename = "obligationId")]
    pub obligation_id: Value,
    pub taken: Option<bool>,
    pub requirement: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawReplacement {
    pub status: Option<String>,
    pub obligations: Vec<RawReplacementObligation>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawReplacementObligation {
    pub disposition: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawFinding {
    pub kind: String,
    pub disposition: String,
    pub subject: Option<String>,
    #[serde(rename = "obligationId")]
    pub obligation_id: Option<Value>,
    pub pattern: Option<RawInteractionPattern>,
    pub combinations: Option<usize>,
    pub code: Option<String>,
    pub at: Option<RawLocation>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RawInteractionPattern {
    pub group: usize,
    pub fixed: Vec<Option<usize>>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct RawLocation {
    #[serde(rename = "sourceId")]
    pub source_id: String,
    pub line: usize,
    pub column: usize,
}
