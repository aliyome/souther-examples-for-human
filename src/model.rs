use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::schema::{
    RawAxis, RawBehavior, RawBoundaryObligation, RawBranchObligation, RawDeclaration,
    RawExclusion, RawFinding, RawInteractionGroup, RawInteractionOutcome, RawKeptOpen,
    RawLocation, RawModule, RawPairs, RawReport, RawToBeChangedFirst,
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
    RewriteUnnoticed {
        rewrite: String,
        target: String,
    },
    InteractionUncovered {
        factors: Vec<String>,
        combinations: usize,
    },
    BoundaryNotToldApart {
        boundary: String,
        alternative: String,
    },
    DerivedTiltUnshown {
        position: String,
        expression: String,
    },
    PairUncovered {
        classes: Vec<String>,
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
    pub interactions: CheckCount,
    pub replacement: CheckCount,
}

impl CheckCounts {
    pub fn add(&mut self, other: &BehaviorChecks) {
        self.signature.add(other.signature);
        self.partitions.add(other.partitions);
        self.branches.add(other.branches);
        self.rules.add(other.rules);
        self.interactions.add(other.interactions);
        self.replacement.add(other.replacement);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BehaviorChecks {
    pub signature: CheckCount,
    pub partitions: CheckCount,
    pub branches: CheckCount,
    pub rules: CheckCount,
    pub interactions: CheckCount,
    pub replacement: CheckCount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelperApplied {
    pub helper: String,
    pub applications_at_most: Option<usize>,
    pub called_inside: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToBeChangedFirst {
    pub figures: Vec<String>,
    pub helpers: Vec<HelperApplied>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptOpen {
    pub kind: String,
    pub about: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UncoveredAxis {
    pub axis: String,
    pub uncovered_classes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UncoveredPairBetween {
    pub one: String,
    pub other: String,
    pub covered: usize,
    pub total: usize,
    pub unknown: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UncoveredPairs {
    pub covered: usize,
    pub total: usize,
    pub unknown: usize,
    pub between: Vec<UncoveredPairBetween>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdequacyGateFailure {
    NotAdequate {
        adequacy: Adequacy,
    },
    UncoveredAxis {
        owner: String,
        axis: String,
        uncovered_classes: Vec<String>,
    },
    UncoveredPairs {
        owner: String,
        covered: usize,
        total: usize,
        unknown: usize,
        between: Vec<UncoveredPairBetween>,
    },
    ReportedPartitionGap {
        owner: String,
        gap: Gap,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BehaviorReport {
    pub name: String,
    pub rows: usize,
    pub gaps: Vec<Gap>,
    pub undecided: Vec<Gap>,
    pub uncovered_axes: Vec<UncoveredAxis>,
    pub uncovered_pairs: Option<UncoveredPairs>,
    pub reported_partition_gaps: Vec<Gap>,
    pub checks: BehaviorChecks,
    pub weakening: Vec<String>,
    pub to_be_changed_first: Option<ToBeChangedFirst>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationReport {
    pub name: String,
    pub gaps: Vec<Gap>,
    pub undecided: Vec<Gap>,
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
    pub weakening: Vec<String>,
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

        let kept_open_by = raw
            .kept_open_by
            .iter()
            .map(|ko| convert_kept_open(ko, &raw.sources))
            .collect();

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
            weakening: raw.weakening,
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

    /// `--require-adequate` ゲートに違反する理由を収集する。
    /// 空であればゲート通過（adequacy == satisfied かつ未カバーの partition.axes / partition.pairs・
    /// reported の axis_class_uncovered / pair_uncovered が 0 件）。
    pub fn adequacy_gate_failures(&self) -> Vec<AdequacyGateFailure> {
        let mut failures = Vec::new();

        if self.adequacy != Adequacy::Satisfied {
            failures.push(AdequacyGateFailure::NotAdequate {
                adequacy: self.adequacy.clone(),
            });
        }

        let multi_module = self.modules.len() > 1;
        for module in &self.modules {
            for behavior in &module.behaviors {
                let owner = if multi_module && !module.name.is_empty() {
                    format!("{}.{}", module.name, behavior.name)
                } else {
                    behavior.name.clone()
                };

                for ua in &behavior.uncovered_axes {
                    failures.push(AdequacyGateFailure::UncoveredAxis {
                        owner: owner.clone(),
                        axis: ua.axis.clone(),
                        uncovered_classes: ua.uncovered_classes.clone(),
                    });
                }

                if let Some(up) = &behavior.uncovered_pairs {
                    failures.push(AdequacyGateFailure::UncoveredPairs {
                        owner: owner.clone(),
                        covered: up.covered,
                        total: up.total,
                        unknown: up.unknown,
                        between: up.between.clone(),
                    });
                }

                for gap in &behavior.reported_partition_gaps {
                    // 同じ (axis, class) がすでに uncovered_axes で列挙済みなら重複出力を避ける
                    let already_listed = match &gap.kind {
                        GapKind::AxisClassUncovered {
                            axis: Some(axis_name),
                            class_desc,
                        } => behavior.uncovered_axes.iter().any(|ua| {
                            ua.axis == *axis_name
                                && ua.uncovered_classes.iter().any(|c| c == class_desc)
                        }),
                        _ => false,
                    };
                    if !already_listed {
                        failures.push(AdequacyGateFailure::ReportedPartitionGap {
                            owner: owner.clone(),
                            gap: gap.clone(),
                        });
                    }
                }
            }
        }

        failures
    }

    /// `--require-adequate` 失敗時に stderr へ出力する簡潔な理由メッセージを整形する。
    pub fn format_adequacy_gate_failures(&self) -> Option<String> {
        let failures = self.adequacy_gate_failures();
        if failures.is_empty() {
            return None;
        }

        let mut lines = Vec::with_capacity(failures.len() + 1);
        lines.push("souther-ex: --require-adequate failed:".to_string());
        for failure in &failures {
            lines.push(format!("  - {}", self.format_gate_failure(failure)));
        }
        Some(lines.join("\n"))
    }

    fn format_gate_failure(&self, failure: &AdequacyGateFailure) -> String {
        match failure {
            AdequacyGateFailure::NotAdequate { adequacy } => match adequacy {
                Adequacy::Undetermined => {
                    if self.kept_open_by.is_empty() {
                        "adequacy is undetermined".to_string()
                    } else {
                        format!(
                            "adequacy is undetermined ({} open)",
                            self.kept_open_by.len()
                        )
                    }
                }
                Adequacy::NotSatisfied => {
                    let gaps = self.total_gaps();
                    if gaps == 0 {
                        "adequacy is not_satisfied".to_string()
                    } else if gaps == 1 {
                        "adequacy is not_satisfied (1 gap)".to_string()
                    } else {
                        format!("adequacy is not_satisfied ({gaps} gaps)")
                    }
                }
                Adequacy::Unknown(label) => format!("adequacy is {label}"),
                Adequacy::Satisfied => "adequacy is satisfied".to_string(),
            },
            AdequacyGateFailure::UncoveredAxis {
                owner,
                axis,
                uncovered_classes,
            } => format!(
                "{owner}: uncovered partition axis {axis} ({})",
                uncovered_classes.join(", ")
            ),
            AdequacyGateFailure::UncoveredPairs {
                owner,
                covered,
                total,
                unknown,
                between,
            } => {
                let between_str = between
                    .iter()
                    .map(|b| {
                        if b.total == 0 && b.unknown > 0 {
                            format!("{} x {}: {} unknown", b.one, b.other, b.unknown)
                        } else {
                            format!("{} x {}: {}/{}", b.one, b.other, b.covered, b.total)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                if *total == 0 && *unknown > 0 {
                    if between_str.is_empty() {
                        format!("{owner}: uncovered partition pairs ({unknown} unknown)")
                    } else {
                        format!(
                            "{owner}: uncovered partition pairs ({unknown} unknown; {between_str})"
                        )
                    }
                } else if between_str.is_empty() {
                    format!("{owner}: uncovered partition pairs {covered}/{total}")
                } else {
                    format!("{owner}: uncovered partition pairs {covered}/{total} ({between_str})")
                }
            }
            AdequacyGateFailure::ReportedPartitionGap { owner, gap } => match &gap.kind {
                GapKind::AxisClassUncovered { axis, class_desc } => match axis {
                    Some(a) if !class_desc.starts_with(&format!("{a}:")) => {
                        format!("{owner}: reported axis_class_uncovered {a}={class_desc}")
                    }
                    _ => format!("{owner}: reported axis_class_uncovered {class_desc}"),
                },
                GapKind::PairUncovered { classes } => {
                    format!("{owner}: reported pair_uncovered {}", classes.join(" x "))
                }
                GapKind::Other { kind, subject } => {
                    format!("{owner}: reported {kind} {subject}")
                }
                other => format!("{owner}: reported partition gap {other:?}"),
            },
        }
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
    let undecided = raw
        .findings
        .iter()
        .filter(|f| f.disposition == "undecided")
        .map(|f| convert_declaration_finding(f, &raw.obligations))
        .collect();

    let exclusions = summarize_exclusions(&raw.excluded);

    DeclarationReport {
        name: raw.name,
        gaps,
        undecided,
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
    let interaction_groups = raw
        .interaction
        .as_ref()
        .map(|i| i.groups.as_slice())
        .unwrap_or(&[]);

    let gaps = raw
        .findings
        .iter()
        .filter(|f| f.disposition == "refused")
        .map(|f| {
            convert_behavior_finding(
                f,
                &raw.name,
                partition_obligations,
                branch_obligations,
                interaction_groups,
            )
        })
        .collect();
    let undecided = raw
        .findings
        .iter()
        .filter(|f| f.disposition == "undecided")
        .map(|f| {
            convert_behavior_finding(
                f,
                &raw.name,
                partition_obligations,
                branch_obligations,
                interaction_groups,
            )
        })
        .collect();

    let reported_partition_gaps = raw
        .findings
        .iter()
        .filter(|f| {
            f.disposition == "reported"
                && matches!(f.kind.as_str(), "axis_class_uncovered" | "pair_uncovered")
        })
        .map(|f| {
            convert_behavior_finding(
                f,
                &raw.name,
                partition_obligations,
                branch_obligations,
                interaction_groups,
            )
        })
        .collect();

    let uncovered_axes = raw
        .partition
        .as_ref()
        .map(|p| collect_uncovered_axes(&p.axes, &raw.name))
        .unwrap_or_default();
    let uncovered_pairs = raw
        .partition
        .as_ref()
        .and_then(|p| p.pairs.as_ref())
        .and_then(|pairs| collect_uncovered_pairs(pairs, &raw.name));

    let checks = compute_behavior_checks(&raw);
    let to_be_changed_first = raw.to_be_changed_first.map(convert_to_be_changed_first);

    BehaviorReport {
        name: raw.name,
        rows,
        gaps,
        undecided,
        uncovered_axes,
        uncovered_pairs,
        reported_partition_gaps,
        checks,
        weakening: raw.weakening,
        to_be_changed_first,
    }
}

/// ビヘイビアが参照している（または参照状況が未確定の）軸のうち、未カバーのクラスを持つ軸を抽出する。
/// `use == "not_read"` の軸はビヘイビア本体が読まない入力のためゲート対象から除外する。
fn collect_uncovered_axes(axes: &[RawAxis], behavior_name: &str) -> Vec<UncoveredAxis> {
    let mut result = Vec::new();
    for axis in axes {
        if axis.use_kind.as_deref() == Some("not_read") {
            continue;
        }
        let covered_set: BTreeSet<&str> = axis.covered.iter().map(String::as_str).collect();
        let uncovered_classes: Vec<String> = axis
            .classes
            .iter()
            .filter(|c| !covered_set.contains(c.as_str()))
            .cloned()
            .collect();
        if !uncovered_classes.is_empty() {
            let name = axis
                .path
                .clone()
                .or_else(|| {
                    axis.axis
                        .as_deref()
                        .map(|a| strip_behavior_prefix(a, Some(behavior_name)).to_string())
                })
                .unwrap_or_else(|| "<axis>".to_string());
            result.push(UncoveredAxis {
                axis: name,
                uncovered_classes,
            });
        }
    }
    result
}

/// `partition.pairs` に未カバーまたは unknown のペアが残っていれば返す。
fn collect_uncovered_pairs(pairs: &RawPairs, behavior_name: &str) -> Option<UncoveredPairs> {
    let uncovered_between: Vec<UncoveredPairBetween> = pairs
        .between
        .iter()
        .filter(|b| b.covered < b.total || b.unknown > 0)
        .map(|b| UncoveredPairBetween {
            one: b
                .one
                .as_deref()
                .map(|s| strip_behavior_prefix(s, Some(behavior_name)).to_string())
                .unwrap_or_else(|| "<axis>".to_string()),
            other: b
                .other
                .as_deref()
                .map(|s| strip_behavior_prefix(s, Some(behavior_name)).to_string())
                .unwrap_or_else(|| "<axis>".to_string()),
            covered: b.covered,
            total: b.total,
            unknown: b.unknown,
        })
        .collect();

    if pairs.covered < pairs.total || pairs.unknown > 0 || !uncovered_between.is_empty() {
        Some(UncoveredPairs {
            covered: pairs.covered,
            total: pairs.total,
            unknown: pairs.unknown,
            between: uncovered_between,
        })
    } else {
        None
    }
}

fn convert_to_be_changed_first(raw: RawToBeChangedFirst) -> ToBeChangedFirst {
    let helpers = raw
        .helpers_applied_to_each_element
        .into_iter()
        .map(|h| HelperApplied {
            helper: h.helper,
            applications_at_most: h.applications_at_most,
            called_inside: h.called_inside,
        })
        .collect();
    ToBeChangedFirst {
        figures: raw.figures,
        helpers,
    }
}

fn compute_behavior_checks(raw: &RawBehavior) -> BehaviorChecks {
    let mut checks = BehaviorChecks::default();

    if let Some(sig) = &raw.signature
        && let Some(out) = &sig.output
    {
        // injected / unimplemented は本体がないため verified ではなく specified を達成件数として集計する
        let passed = match raw.implementation.as_deref() {
            Some("injected") | Some("unimplemented") => out.specified.len(),
            _ => out.verified.len(),
        };
        checks.signature = CheckCount {
            passed,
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

    if let Some(interaction) = &raw.interaction {
        let ob_passed = interaction
            .obligations
            .iter()
            .filter(|o| o.made == Some(true))
            .count();
        let uncovered: usize = raw
            .findings
            .iter()
            .filter(|f| f.kind == "interaction_uncovered" && f.disposition == "refused")
            .map(|f| f.combinations.unwrap_or(1))
            .sum();
        let total = interaction.obligations.len() + uncovered;
        checks.interactions = CheckCount {
            passed: ob_passed,
            total,
        };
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
    interaction_groups: &[RawInteractionGroup],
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
            let has_empty_conditions = finding
                .obligation_id
                .as_ref()
                .and_then(|v| v.get("conditions"))
                .and_then(|v| v.as_array())
                .is_some_and(|arr| arr.is_empty());
            let condition = if has_empty_conditions {
                "no example takes this decision rule".to_string()
            } else {
                format_decision_condition(finding.obligation_id.as_ref())
                    .or_else(|| finding.subject.clone())
                    .unwrap_or_else(|| behavior_name.to_string())
            };
            GapKind::DecisionRuleUncovered { condition }
        }
        "pair_uncovered" => {
            let classes = extract_pair_classes(
                finding.obligation_id.as_ref(),
                behavior_name,
                finding.subject.as_deref(),
            );
            GapKind::PairUncovered { classes }
        }
        "rewrite_unnoticed" => {
            let (rewrite, target) =
                extract_rewrite_details(finding.obligation_id.as_ref(), finding.subject.as_deref());
            GapKind::RewriteUnnoticed { rewrite, target }
        }
        "interaction_uncovered" => {
            let factors = extract_interaction_factors(finding, interaction_groups);
            let combinations = finding.combinations.unwrap_or(1);
            GapKind::InteractionUncovered {
                factors,
                combinations,
            }
        }
        "boundary_not_told_from_another" => {
            let (boundary, alternative) =
                extract_boundary_distinction(finding.subject.as_deref(), finding.obligation_id.as_ref());
            GapKind::BoundaryNotToldApart {
                boundary,
                alternative,
            }
        }
        "tilt_of_a_derived_value_not_shown" => {
            let (position, expression) =
                extract_derived_tilt(finding.subject.as_deref(), finding.obligation_id.as_ref());
            GapKind::DerivedTiltUnshown {
                position,
                expression,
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

fn extract_rewrite_details(
    obligation_id: Option<&Value>,
    subject: Option<&str>,
) -> (String, String) {
    let rewrite = obligation_id
        .and_then(|v| v.get("rewrite"))
        .and_then(|v| v.as_str())
        .unwrap_or("rewrite")
        .to_string();
    let module = obligation_id
        .and_then(|v| v.get("module"))
        .and_then(|v| v.as_str());
    let definition = obligation_id
        .and_then(|v| v.get("definition"))
        .and_then(|v| v.as_str());
    let target = match (module, definition) {
        (Some(m), Some(d)) => format!("{m}.{d}"),
        (None, Some(d)) => d.to_string(),
        _ => subject.unwrap_or_default().to_string(),
    };
    (rewrite, target)
}

fn extract_interaction_factors(
    finding: &RawFinding,
    groups: &[RawInteractionGroup],
) -> Vec<String> {
    let Some(pattern) = &finding.pattern else {
        return finding.subject.clone().into_iter().collect();
    };

    if let Some(group) = groups.iter().find(|g| g.group == pattern.group) {
        let mut resolved = Vec::new();
        for (factor_idx, choice) in pattern.fixed.iter().enumerate() {
            let Some(outcome_idx) = *choice else {
                continue;
            };
            if let Some(factor) = group.factors.get(factor_idx)
                && let Some(outcomes) = factor.outcomes.get(outcome_idx)
            {
                let formatted: Vec<String> = outcomes.iter().map(format_interaction_outcome).collect();
                if !formatted.is_empty() {
                    let entry = formatted.join(" & ");
                    if !resolved.contains(&entry) {
                        resolved.push(entry);
                    }
                }
            }
        }
        if !resolved.is_empty() {
            return resolved;
        }
    }

    let fixed_str = pattern
        .fixed
        .iter()
        .map(|v| match v {
            Some(n) => n.to_string(),
            None => "*".to_string(),
        })
        .collect::<Vec<_>>()
        .join(",");
    vec![format!("group={} fixed=[{fixed_str}]", pattern.group)]
}

fn format_interaction_outcome(oc: &RawInteractionOutcome) -> String {
    match oc.kind.as_str() {
        "case" => match (&oc.at, &oc.outcome) {
            (Some(at), Some(val)) => format!("{at}={val}"),
            (None, Some(val)) => val.clone(),
            (Some(at), None) => at.clone(),
            (None, None) => "case".to_string(),
        },
        "arm" => {
            let def = oc
                .construct
                .as_ref()
                .and_then(|c| c.definition.as_deref())
                .unwrap_or("arm");
            match oc.part {
                Some(part) => format!("{def}#{part}"),
                None => def.to_string(),
            }
        }
        "comparison" => {
            let def = oc
                .construct
                .as_ref()
                .and_then(|c| c.definition.as_deref())
                .unwrap_or("comparison");
            let idx = oc.construct.as_ref().and_then(|c| c.construct);
            let head = match idx {
                Some(n) => format!("{def}#{n}"),
                None => def.to_string(),
            };
            match &oc.outcome {
                Some(val) => format!("{head}={val}"),
                None => head,
            }
        }
        other => other.to_string(),
    }
}

fn extract_boundary_distinction(
    subject: Option<&str>,
    obligation_id: Option<&Value>,
) -> (String, String) {
    if let Some(s) = subject
        && let Some((lhs, rhs)) = s.split_once(" / ")
    {
        return (lhs.trim().to_string(), rhs.trim().to_string());
    }
    let boundary = subject.unwrap_or_default().to_string();
    let alternative = obligation_id
        .and_then(|v| v.get("direction"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    (boundary, alternative)
}

fn extract_derived_tilt(
    subject: Option<&str>,
    obligation_id: Option<&Value>,
) -> (String, String) {
    let ob_pos = obligation_id
        .and_then(|v| v.get("position"))
        .and_then(|v| v.as_str());
    if let Some(s) = subject
        && let Some((expr, pos)) = s.rsplit_once(" / ")
    {
        let position = ob_pos.unwrap_or(pos.trim()).to_string();
        return (position, expr.trim().to_string());
    }
    let position = ob_pos.unwrap_or_default().to_string();
    let expression = subject.unwrap_or_default().to_string();
    (position, expression)
}

fn extract_pair_classes(
    obligation_id: Option<&Value>,
    behavior_name: &str,
    subject: Option<&str>,
) -> Vec<String> {
    if let Some(arr) = obligation_id
        .and_then(|v| v.get("classes"))
        .and_then(|v| v.as_array())
    {
        let items: Vec<String> = arr
            .iter()
            .filter_map(|c| {
                let axis = c
                    .get("axis")
                    .and_then(|v| v.as_str())
                    .map(|a| strip_behavior_prefix(a, Some(behavior_name)));
                let class_name = c.get("class").and_then(|v| v.as_str());
                match (axis, class_name) {
                    (Some(a), Some(cls)) => Some(format!("{a}={cls}")),
                    (None, Some(cls)) => Some(cls.to_string()),
                    (Some(a), None) => Some(a.to_string()),
                    (None, None) => None,
                }
            })
            .collect();
        if !items.is_empty() {
            return items;
        }
    }
    subject.map(|s| vec![s.to_string()]).unwrap_or_default()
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

fn convert_kept_open(raw: &RawKeptOpen, sources: &BTreeMap<String, String>) -> KeptOpen {
    let about = raw
        .about
        .as_ref()
        .map(|v| format_kept_open_about(v, sources))
        .unwrap_or_default();
    KeptOpen {
        kind: raw.kind.clone(),
        about,
    }
}

fn format_kept_open_about(value: &Value, sources: &BTreeMap<String, String>) -> String {
    let Some(obj) = value.as_object() else {
        return value.to_string();
    };
    let kind = obj.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let behavior = obj.get("behavior").and_then(|v| v.as_str());
    let name = obj.get("name").and_then(|v| v.as_str());

    if kind == "source"
        && let Some(source_id) = obj.get("source").and_then(|v| v.as_str())
    {
        let display = sources
            .get(source_id)
            .map(|s| s.as_str())
            .unwrap_or(source_id);
        return format!("source {display}");
    }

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
