use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::schema::{
    RawBehavior, RawBoundaryObligation, RawBranchObligation, RawDeclaration, RawExclusion,
    RawFinding, RawKeptOpen, RawLocation, RawModule, RawReport,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Adequacy {
    Satisfied,
    NotSatisfied,
    Undetermined,
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportStatus {
    Complete,
    Partial,
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceLocation {
    pub source_id: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundaryPoint {
    On,
    Off,
    In,
    Out,
    Other(String),
}

impl BoundaryPoint {
    pub fn from_raw(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "on" => Self::On,
            "off" => Self::Off,
            "in" => Self::In,
            "out" => Self::Out,
            _ => Self::Other(s.to_string()),
        }
    }

    pub fn tag(&self) -> &str {
        match self {
            Self::On => "ON",
            Self::Off => "OFF",
            Self::In => "IN",
            Self::Out => "OUT",
            Self::Other(s) => s.as_str(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GapKind {
    BoundaryUnmet {
        point: BoundaryPoint,
        expression: String,
        rule: Option<String>,
    },
    DomainPointUncovered {
        point: BoundaryPoint,
        expression: String,
        rule: Option<String>,
    },
    OutputCaseUnspecified {
        case_name: String,
    },
    AxisClassUncovered {
        axis: Option<String>,
        class_desc: String,
    },
    ArmUnreached {
        label: String,
        construct: Option<String>,
    },
    DecisionRuleUncovered {
        condition: String,
    },
    Other {
        kind: String,
        subject: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub kind: GapKind,
    pub location: Option<SourceLocation>,
    pub code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExclusionNote {
    pub summary: String,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CheckCount {
    pub passed: usize,
    pub total: usize,
}

impl CheckCount {
    pub fn add(&mut self, other: CheckCount) {
        self.passed += other.passed;
        self.total += other.total;
    }

    pub fn is_passed(&self) -> bool {
        self.passed == self.total
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CheckCounts {
    pub signature: CheckCount,
    pub partitions: CheckCount,
    pub branches: CheckCount,
    pub rules: CheckCount,
    pub replacement: CheckCount,
}

impl CheckCounts {
    pub fn add(&mut self, other: &BehaviorChecks) {
        self.signature.add(other.signature);
        self.partitions.add(other.partitions);
        self.branches.add(other.branches);
        self.rules.add(other.rules);
        self.replacement.add(other.replacement);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BehaviorChecks {
    pub signature: CheckCount,
    pub partitions: CheckCount,
    pub branches: CheckCount,
    pub rules: CheckCount,
    pub replacement: CheckCount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptOpen {
    pub kind: String,
    pub about: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BehaviorReport {
    pub name: String,
    pub rows: usize,
    pub gaps: Vec<Gap>,
    pub checks: BehaviorChecks,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationReport {
    pub name: String,
    pub gaps: Vec<Gap>,
    pub exclusions: Vec<ExclusionNote>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleReport {
    pub name: String,
    pub declarations: Vec<DeclarationReport>,
    pub behaviors: Vec<BehaviorReport>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub schema_version: Option<u64>,
    pub compiler_version: Option<String>,
    pub status: ReportStatus,
    pub adequacy: Adequacy,
    pub kept_open_by: Vec<KeptOpen>,
    pub modules: Vec<ModuleReport>,
    pub sources: BTreeMap<String, String>,
    pub checks: CheckCounts,
}

impl Report {
    pub fn from_raw(raw: RawReport) -> Self {
        let status = match raw.status.as_str() {
            "complete" => ReportStatus::Complete,
            "partial" => ReportStatus::Partial,
            other => ReportStatus::Unknown(other.to_string()),
        };

        let adequacy = match raw.adequacy.as_str() {
            "satisfied" => Adequacy::Satisfied,
            "not_satisfied" => Adequacy::NotSatisfied,
            "undetermined" => Adequacy::Undetermined,
            other => Adequacy::Unknown(other.to_string()),
        };

        let kept_open_by = raw.kept_open_by.iter().map(convert_kept_open).collect();

        let mut checks = CheckCounts::default();
        let modules: Vec<ModuleReport> = raw
            .modules
            .into_iter()
            .map(|m| {
                let module = convert_module(m);
                for b in &module.behaviors {
                    checks.add(&b.checks);
                }
                module
            })
            .collect();

        Self {
            schema_version: raw.schema_version,
            compiler_version: raw.compiler_version,
            status,
            adequacy,
            kept_open_by,
            modules,
            sources: raw.sources,
            checks,
        }
    }

    pub fn total_gaps(&self) -> usize {
        self.modules
            .iter()
            .map(|m| {
                m.behaviors.iter().map(|b| b.gaps.len()).sum::<usize>()
                    + m.declarations.iter().map(|d| d.gaps.len()).sum::<usize>()
            })
            .sum()
    }

    pub fn total_rows(&self) -> usize {
        self.modules
            .iter()
            .flat_map(|m| m.behaviors.iter())
            .map(|b| b.rows)
            .sum()
    }

    pub fn total_behaviors(&self) -> usize {
        self.modules.iter().map(|m| m.behaviors.len()).sum()
    }
}

fn convert_module(raw: RawModule) -> ModuleReport {
    let declarations = raw
        .declarations
        .into_iter()
        .map(convert_declaration)
        .collect();
    let behaviors = raw.behaviors.into_iter().map(convert_behavior).collect();
    ModuleReport {
        name: raw.module,
        declarations,
        behaviors,
    }
}

fn convert_declaration(raw: RawDeclaration) -> DeclarationReport {
    let gaps = raw
        .findings
        .iter()
        .filter(|f| f.disposition == "refused")
        .map(|f| convert_declaration_finding(f, &raw.obligations))
        .collect();

    let exclusions = summarize_exclusions(&raw.excluded);

    DeclarationReport {
        name: raw.name,
        gaps,
        exclusions,
    }
}

fn convert_behavior(raw: RawBehavior) -> BehaviorReport {
    let rows = raw.rows.unwrap_or(raw.row_obligations.len());
    let partition_obligations = raw
        .partition
        .as_ref()
        .map(|p| p.obligations.as_slice())
        .unwrap_or(&[]);
    let branch_obligations = raw
        .branch
        .as_ref()
        .map(|b| b.obligations.as_slice())
        .unwrap_or(&[]);

    let gaps = raw
        .findings
        .iter()
        .filter(|f| f.disposition == "refused")
        .map(|f| {
            convert_behavior_finding(f, &raw.name, partition_obligations, branch_obligations)
        })
        .collect();

    let checks = compute_behavior_checks(&raw);

    BehaviorReport {
        name: raw.name,
        rows,
        gaps,
        checks,
    }
}

fn compute_behavior_checks(raw: &RawBehavior) -> BehaviorChecks {
    let mut checks = BehaviorChecks::default();

    if let Some(sig) = &raw.signature
        && let Some(out) = &sig.output
    {
        checks.signature = CheckCount {
            passed: out.verified.len(),
            total: out.declared.len(),
        };
    }

    if let Some(part) = &raw.partition {
        let axis_total: usize = part.axes.iter().map(|a| a.classes.len()).sum();
        let axis_passed: usize = part.axes.iter().map(|a| a.covered.len()).sum();
        let ob_total = part.obligations.len();
        let ob_passed = part
            .obligations
            .iter()
            .filter(|o| o.disposition.as_deref() == Some("met"))
            .count();
        checks.partitions = CheckCount {
            passed: axis_passed + ob_passed,
            total: axis_total + ob_total,
        };
    }

    if let Some(branch) = &raw.branch {
        let total = branch.obligations.len();
        let passed = branch
            .obligations
            .iter()
            .filter(|o| o.disposition.as_deref() == Some("met"))
            .count();
        checks.branches = CheckCount { passed, total };
    }

    if let Some(decision) = &raw.decision {
        let total = decision.obligations.len();
        let passed = decision
            .obligations
            .iter()
            .filter(|o| o.taken == Some(true))
            .count();
        checks.rules = CheckCount { passed, total };
    }

    if let Some(replacement) = &raw.replacement {
        let total = replacement.obligations.len();
        let passed = replacement
            .obligations
            .iter()
            .filter(|o| o.disposition.as_deref() == Some("noticed"))
            .count();
        checks.replacement = CheckCount { passed, total };
    }

    checks
}

fn convert_declaration_finding(
    finding: &RawFinding,
    obligations: &[RawBoundaryObligation],
) -> Gap {
    let matched = finding
        .obligation_id
        .as_ref()
        .and_then(|id| obligations.iter().find(|o| &o.obligation_id == id));

    let location = finding
        .at
        .as_ref()
        .map(convert_location)
        .or_else(|| {
            matched
                .and_then(|o| o.rule.as_deref())
                .and_then(parse_comparison_location)
        })
        .or_else(|| finding.subject.as_deref().and_then(parse_comparison_location));

    let kind = match finding.kind.as_str() {
        "boundary_unmet" | "domain_point_uncovered" => {
            let (point, expression, rule) = extract_boundary_details(finding, matched, None);
            if finding.kind == "boundary_unmet" {
                GapKind::BoundaryUnmet {
                    point,
                    expression,
                    rule,
                }
            } else {
                GapKind::DomainPointUncovered {
                    point,
                    expression,
                    rule,
                }
            }
        }
        other => GapKind::Other {
            kind: other.to_string(),
            subject: finding.subject.clone().unwrap_or_default(),
        },
    };

    Gap {
        kind,
        location,
        code: finding.code.clone(),
    }
}

fn convert_behavior_finding(
    finding: &RawFinding,
    behavior_name: &str,
    partition_obligations: &[RawBoundaryObligation],
    branch_obligations: &[RawBranchObligation],
) -> Gap {
    let matched_boundary = finding
        .obligation_id
        .as_ref()
        .and_then(|id| partition_obligations.iter().find(|o| &o.obligation_id == id));

    let matched_branch = finding
        .obligation_id
        .as_ref()
        .and_then(|id| branch_obligations.iter().find(|o| &o.obligation_id == id));

    let location = finding
        .at
        .as_ref()
        .map(convert_location)
        .or_else(|| matched_branch.and_then(|b| b.at.as_ref()).map(convert_location))
        .or_else(|| {
            matched_boundary
                .and_then(|o| o.rule.as_deref())
                .and_then(parse_comparison_location)
        })
        .or_else(|| finding.subject.as_deref().and_then(parse_comparison_location));

    let kind = match finding.kind.as_str() {
        "boundary_unmet" => {
            let (point, expression, rule) =
                extract_boundary_details(finding, matched_boundary, Some(behavior_name));
            GapKind::BoundaryUnmet {
                point,
                expression,
                rule,
            }
        }
        "domain_point_uncovered" => {
            let (point, expression, rule) =
                extract_boundary_details(finding, matched_boundary, Some(behavior_name));
            GapKind::DomainPointUncovered {
                point,
                expression,
                rule,
            }
        }
        "output_case_unspecified" => {
            let case_name = finding
                .subject
                .clone()
                .or_else(|| {
                    finding
                        .obligation_id
                        .as_ref()
                        .and_then(|v| v.get("case"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                })
                .unwrap_or_else(|| "unknown".to_string());
            GapKind::OutputCaseUnspecified { case_name }
        }
        "axis_class_uncovered" => {
            let axis = finding
                .obligation_id
                .as_ref()
                .and_then(|v| v.get("axis"))
                .and_then(|v| v.as_str())
                .map(|a| strip_behavior_prefix(a, Some(behavior_name)).to_string());
            let class_desc = finding
                .obligation_id
                .as_ref()
                .and_then(|v| v.get("class"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .or_else(|| finding.subject.clone())
                .unwrap_or_default();
            GapKind::AxisClassUncovered { axis, class_desc }
        }
        "arm_unreached" => {
            let label = matched_branch
                .and_then(|b| b.label.clone())
                .or_else(|| finding.subject.clone())
                .unwrap_or_else(|| "arm".to_string());
            let construct = matched_branch.and_then(|b| b.construct.clone());
            GapKind::ArmUnreached { label, construct }
        }
        "decision_rule_uncovered" => {
            let condition = format_decision_condition(finding.obligation_id.as_ref())
                .or_else(|| finding.subject.clone())
                .unwrap_or_else(|| behavior_name.to_string());
            GapKind::DecisionRuleUncovered { condition }
        }
        other => GapKind::Other {
            kind: other.to_string(),
            subject: finding.subject.clone().unwrap_or_default(),
        },
    };

    Gap {
        kind,
        location,
        code: finding.code.clone(),
    }
}

fn extract_boundary_details(
    finding: &RawFinding,
    obligation: Option<&RawBoundaryObligation>,
    behavior_name: Option<&str>,
) -> (BoundaryPoint, String, Option<String>) {
    if let Some(ob) = obligation {
        let point = ob
            .point
            .as_deref()
            .map(BoundaryPoint::from_raw)
            .unwrap_or_else(|| infer_point_from_subject(finding.subject.as_deref()));
        let rule = ob.rule.clone();

        // 宣言側の obligation は自身の axis/against を優先し、ビヘイビア側は readings から軸と値を復元する
        let expression = if let (Some(axis), Some(against)) = (&ob.axis, &ob.against) {
            format_relation_expr(axis, ob.relation.as_deref(), against)
        } else if let Some(reading) = ob.readings.first() {
            let axis = reading
                .axis
                .as_deref()
                .map(|a| strip_behavior_prefix(a, behavior_name))
                .unwrap_or("");
            let rel = reading.relation.as_deref().or(ob.relation.as_deref());
            let against = reading.against.as_deref().unwrap_or("");
            format_relation_expr(axis, rel, against)
        } else {
            finding.subject.clone().unwrap_or_default()
        };

        return (point, expression, rule);
    }

    let point = infer_point_from_subject(finding.subject.as_deref());
    let expression = finding.subject.clone().unwrap_or_default();
    (point, expression, None)
}

fn format_relation_expr(axis: &str, relation: Option<&str>, against: &str) -> String {
    match relation {
        Some("in") => {
            if against.is_empty() {
                axis.to_string()
            } else {
                against.to_string()
            }
        }
        Some(rel) if !axis.is_empty() && !against.is_empty() => {
            format!("{axis} {rel} {against}")
        }
        _ if !against.is_empty() => against.to_string(),
        _ => axis.to_string(),
    }
}

fn infer_point_from_subject(subject: Option<&str>) -> BoundaryPoint {
    let Some(s) = subject else {
        return BoundaryPoint::On;
    };
    let upper = s.to_ascii_uppercase();
    if upper.starts_with("ON ") {
        BoundaryPoint::On
    } else if upper.starts_with("OFF ") {
        BoundaryPoint::Off
    } else if upper.starts_with("IN ") {
        BoundaryPoint::In
    } else if upper.starts_with("OUT ") {
        BoundaryPoint::Out
    } else {
        BoundaryPoint::On
    }
}

pub fn strip_behavior_prefix<'a>(axis: &'a str, behavior_name: Option<&str>) -> &'a str {
    if let Some(name) = behavior_name {
        let prefix = format!("{name}/");
        if let Some(rest) = axis.strip_prefix(&prefix) {
            return rest;
        }
    }
    axis.split_once('/').map(|(_, rest)| rest).unwrap_or(axis)
}

/// `comparison@<sourceId>:<line>:<col>` 形式の文字列からソース位置を抽出する。
pub fn parse_comparison_location(text: &str) -> Option<SourceLocation> {
    let idx = text.find("comparison@")?;
    let rest = &text[idx + "comparison@".len()..];
    let token = rest
        .split(|c: char| c.is_whitespace() || c == ')' || c == ',')
        .next()?;
    let mut parts = token.split(':');
    let source_id = parts.next()?.to_string();
    let line = parts.next()?.parse::<usize>().ok()?;
    let column = parts.next()?.parse::<usize>().ok()?;
    Some(SourceLocation {
        source_id,
        line,
        column,
    })
}

fn convert_location(loc: &RawLocation) -> SourceLocation {
    SourceLocation {
        source_id: loc.source_id.clone(),
        line: loc.line,
        column: loc.column,
    }
}

fn summarize_exclusions(excluded: &[RawExclusion]) -> Vec<ExclusionNote> {
    let mut seen = BTreeSet::new();
    let mut notes = Vec::new();

    for ex in excluded {
        let side = ex
            .point_id
            .as_ref()
            .and_then(|p| p.location.as_ref())
            .and_then(|l| l.side.as_deref());
        let level_at = ex
            .point_id
            .as_ref()
            .and_then(|p| p.level.as_ref())
            .and_then(|l| l.at.as_deref());
        let not_owed = ex.not_owed.as_deref().unwrap_or("");

        let summary = if not_owed == "no_value_can_stand_there" {
            let (axis, bound) = parse_exclusion_axis_and_bound(ex.label.as_deref(), level_at);
            let subject = if axis == "value" || axis.is_empty() {
                "values"
            } else {
                axis
            };
            match side {
                Some("below") => format!("{subject} < {bound} are ruled out by invariant"),
                Some("above") => format!("{subject} > {bound} are ruled out by invariant"),
                _ => format!(
                    "{} is ruled out by invariant",
                    ex.label.as_deref().unwrap_or(bound)
                ),
            }
        } else {
            let label = ex.label.as_deref().unwrap_or("boundary");
            if not_owed.is_empty() {
                format!("{label} excluded")
            } else {
                format!("{label} excluded ({not_owed})")
            }
        };

        if seen.insert(summary.clone()) {
            notes.push(ExclusionNote { summary });
        }
    }

    notes
}

fn parse_exclusion_axis_and_bound<'a>(
    label: Option<&'a str>,
    level_at: Option<&'a str>,
) -> (&'a str, &'a str) {
    if let Some(lbl) = label
        && let Some((lhs, rhs)) = lbl.split_once('=')
    {
        return (lhs.trim(), rhs.trim());
    }
    ("value", level_at.unwrap_or("?"))
}

fn convert_kept_open(raw: &RawKeptOpen) -> KeptOpen {
    let about = raw
        .about
        .as_ref()
        .map(format_kept_open_about)
        .unwrap_or_default();
    KeptOpen {
        kind: raw.kind.clone(),
        about,
    }
}

fn format_kept_open_about(value: &Value) -> String {
    let Some(obj) = value.as_object() else {
        return value.to_string();
    };
    let kind = obj.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let behavior = obj.get("behavior").and_then(|v| v.as_str());
    let name = obj.get("name").and_then(|v| v.as_str());

    if kind == "point"
        && let Some(ob) = obj.get("obligationId")
    {
        let declared_on = ob
            .pointer("/line/which/rule/declaredOn")
            .and_then(|v| v.as_str());
        let at = ob.pointer("/level/at").and_then(|v| v.as_str());
        let loc_kind = ob.pointer("/location/kind").and_then(|v| v.as_str());
        if let Some(owner) = declared_on {
            return match (at, loc_kind) {
                (Some(val), Some(loc)) => format!("point {owner} at {val} ({loc})"),
                (Some(val), None) => format!("point {owner} at {val}"),
                (None, Some(loc)) => format!("point {owner} ({loc})"),
                (None, None) => format!("point {owner}"),
            };
        }
    }

    match (kind, behavior, name) {
        ("row", Some(b), Some(n)) => format!("row {b} / \"{n}\""),
        ("behavior", Some(b), _) => format!("behavior {b}"),
        (k, Some(b), Some(n)) if !k.is_empty() => format!("{k} {b} / {n}"),
        (k, Some(b), None) if !k.is_empty() => format!("{k} {b}"),
        _ => value.to_string(),
    }
}

fn format_decision_condition(obligation_id: Option<&Value>) -> Option<String> {
    let conditions = obligation_id?.get("conditions")?.as_array()?;
    if conditions.is_empty() {
        return None;
    }

    let parts: Vec<String> = conditions
        .iter()
        .filter_map(|c| {
            let raw_cond = c.get("condition").and_then(|v| v.as_str())?;
            let outcome = c.get("outcome").and_then(|v| v.as_str()).unwrap_or("");
            let readable = format_linear_form(raw_cond).unwrap_or_else(|| raw_cond.to_string());
            if outcome.is_empty() {
                Some(readable)
            } else {
                Some(format!("{readable} ({outcome})"))
            }
        })
        .collect();

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" && "))
    }
}

/// `GE LinearForm[constant=-60, coefs={score=1}]` のような単純な線形比較を読みやすく整形する。
fn format_linear_form(raw: &str) -> Option<String> {
    let (op_word, rest) = raw.split_once(' ')?;
    let op = match op_word {
        "GE" => ">=",
        "GT" => ">",
        "LE" => "<=",
        "LT" => "<",
        "EQ" => "=",
        "NE" => "!=",
        _ => return None,
    };

    let inner = rest.strip_prefix("LinearForm[")?.strip_suffix(']')?;
    let (const_part, coefs_part) = inner.split_once(", coefs=")?;
    let constant: i64 = const_part.strip_prefix("constant=")?.parse().ok()?;
    let coefs_inner = coefs_part.strip_prefix('{')?.strip_suffix('}')?;

    let mut entries = coefs_inner.split(", ");
    let first = entries.next()?;
    if entries.next().is_some() {
        return None;
    }
    let (var, coef_str) = first.split_once('=')?;
    let coef: i64 = coef_str.parse().ok()?;
    if coef == 1 {
        Some(format!("{var} {op} {}", -constant))
    } else if coef == -1 {
        let flipped = match op {
            ">=" => "<=",
            ">" => "<",
            "<=" => ">=",
            "<" => ">",
            other => other,
        };
        Some(format!("{var} {flipped} {constant}"))
    } else {
        None
    }
}
