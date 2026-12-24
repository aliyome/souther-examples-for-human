use std::fmt::Write as _;

use crate::model::{Adequacy, Gap, GapKind, Report, SourceLocation};
use crate::source::SourceResolver;

pub fn render(report: &Report, resolver: &SourceResolver, target_label: &str) -> String {
    let mut out = String::new();
    let total_gaps = report.total_gaps();

    match &report.adequacy {
        Adequacy::Satisfied => {
            let _ = writeln!(out, "{target_label}: adequate (0 gaps)");
        }
        Adequacy::NotSatisfied => {
            let _ = writeln!(out, "{target_label}: inadequate ({total_gaps} gaps)");
        }
        Adequacy::Undetermined => {
            let _ = writeln!(
                out,
                "{target_label}: undetermined ({} open)",
                report.kept_open_by.len()
            );
        }
        Adequacy::Unknown(label) => {
            let _ = writeln!(out, "{target_label}: {label} ({total_gaps} gaps)");
        }
    }

    let multi_module = report.modules.len() > 1;

    for module in &report.modules {
        for behavior in &module.behaviors {
            let owner = if multi_module && !module.name.is_empty() {
                format!("{}.{}", module.name, behavior.name)
            } else {
                behavior.name.clone()
            };
            for gap in &behavior.gaps {
                write_gap_line(&mut out, &owner, gap, resolver, None);
            }
        }

        for decl in &module.declarations {
            let owner = if multi_module && !module.name.is_empty() {
                format!("{}.{}", module.name, decl.name)
            } else {
                decl.name.clone()
            };
            let exclusion_suffix = if decl.exclusions.is_empty() {
                None
            } else {
                let joined = decl
                    .exclusions
                    .iter()
                    .map(|e| e.summary.as_str())
                    .collect::<Vec<_>>()
                    .join("; ");
                Some(joined)
            };

            for gap in &decl.gaps {
                write_gap_line(
                    &mut out,
                    &owner,
                    gap,
                    resolver,
                    exclusion_suffix.as_deref(),
                );
            }
        }
    }

    if report.adequacy == Adequacy::Undetermined {
        for item in &report.kept_open_by {
            if item.about.is_empty() {
                let _ = writeln!(out, "? {}", item.kind);
            } else {
                let _ = writeln!(out, "? {} {}", item.kind, item.about);
            }
        }
    }

    out
}

fn write_gap_line(
    out: &mut String,
    owner: &str,
    gap: &Gap,
    resolver: &SourceResolver,
    excluded: Option<&str>,
) {
    let loc_part = gap
        .location
        .as_ref()
        .map(|loc| format!(" [{}]", format_location(loc, resolver)))
        .unwrap_or_default();
    let (tag, detail) = format_gap(gap);
    let excluded_part = excluded
        .map(|ex| format!(" (excluded: {ex})"))
        .unwrap_or_default();

    if detail.is_empty() {
        let _ = writeln!(out, "- {owner}{loc_part} {tag}{excluded_part}");
    } else {
        let _ = writeln!(out, "- {owner}{loc_part} {tag} {detail}{excluded_part}");
    }
}

fn format_location(loc: &SourceLocation, resolver: &SourceResolver) -> String {
    let file = resolver
        .display_name(&loc.source_id)
        .unwrap_or(&loc.source_id);
    if loc.column > 0 {
        format!("{file}:{}:{}", loc.line, loc.column)
    } else {
        format!("{file}:{}", loc.line)
    }
}

fn format_gap(gap: &Gap) -> (&str, String) {
    match &gap.kind {
        GapKind::BoundaryUnmet {
            point, expression, ..
        } => (point.tag(), expression.clone()),
        GapKind::DomainPointUncovered {
            point, expression, ..
        } => (point.tag(), expression.clone()),
        GapKind::OutputCaseUnspecified { case_name } => ("CASE", case_name.clone()),
        GapKind::AxisClassUncovered { class_desc, .. } => ("CLASS", class_desc.clone()),
        GapKind::ArmUnreached { label, construct } => match construct {
            Some(c) => ("ARM", format!("{c} {label}")),
            None => ("ARM", label.clone()),
        },
        GapKind::DecisionRuleUncovered { condition } => ("RULE", condition.clone()),
        GapKind::Other { kind, subject } => (kind.as_str(), subject.clone()),
    }
}
