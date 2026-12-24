use std::fmt::Write as _;

use crate::model::{Adequacy, Gap, GapKind, Report, ReportStatus, SourceLocation, ToBeChangedFirst};
use crate::source::SourceResolver;

pub fn render(report: &Report, resolver: &SourceResolver, target_label: &str) -> String {
    let mut out = String::new();
    let total_gaps = report.total_gaps();

    let partial_suffix = if report.status == ReportStatus::Partial
        && report.adequacy != Adequacy::Undetermined
    {
        if report.weakening.is_empty() {
            ", partial".to_string()
        } else {
            format!(", partial: {}", report.weakening.join(", "))
        }
    } else {
        String::new()
    };

    match &report.adequacy {
        Adequacy::Satisfied => {
            let _ = writeln!(out, "{target_label}: adequate (0 gaps{partial_suffix})");
        }
        Adequacy::NotSatisfied => {
            let _ = writeln!(
                out,
                "{target_label}: inadequate ({total_gaps} gaps{partial_suffix})"
            );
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

    for module in &report.modules {
        for behavior in &module.behaviors {
            let Some(tcf) = &behavior.to_be_changed_first else {
                continue;
            };
            let owner = if multi_module && !module.name.is_empty() {
                format!("{}.{}", module.name, behavior.name)
            } else {
                behavior.name.clone()
            };
            let detail = format_change_first(tcf);
            let _ = writeln!(out, "! change_first {owner} {detail}");
        }
    }

    if report.adequacy != Adequacy::Undetermined {
        for module in &report.modules {
            for behavior in &module.behaviors {
                let owner = if multi_module && !module.name.is_empty() {
                    format!("{}.{}", module.name, behavior.name)
                } else {
                    behavior.name.clone()
                };
                for gap in &behavior.undecided {
                    write_undecided_line(&mut out, &owner, gap, resolver);
                }
            }
            for decl in &module.declarations {
                let owner = if multi_module && !module.name.is_empty() {
                    format!("{}.{}", module.name, decl.name)
                } else {
                    decl.name.clone()
                };
                for gap in &decl.undecided {
                    write_undecided_line(&mut out, &owner, gap, resolver);
                }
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

fn write_undecided_line(
    out: &mut String,
    owner: &str,
    gap: &Gap,
    resolver: &SourceResolver,
) {
    let loc_part = gap
        .location
        .as_ref()
        .map(|loc| format!(" [{}]", format_location(loc, resolver)))
        .unwrap_or_default();
    let (tag, detail) = format_gap(gap);
    if detail.is_empty() {
        let _ = writeln!(out, "? {owner}{loc_part} {tag}");
    } else {
        let _ = writeln!(out, "? {owner}{loc_part} {tag} {detail}");
    }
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
        GapKind::RewriteUnnoticed { rewrite, target } => {
            if target.is_empty() {
                ("REWR", rewrite.clone())
            } else {
                ("REWR", format!("{rewrite} in {target}"))
            }
        }
        GapKind::InteractionUncovered {
            factors,
            combinations,
        } => {
            let joined = factors.join(", ");
            if *combinations > 1 {
                ("INTER", format!("{joined} ({combinations} combinations)"))
            } else {
                ("INTER", joined)
            }
        }
        GapKind::BoundaryNotToldApart {
            boundary,
            alternative,
        } => {
            if alternative.is_empty() {
                ("DIST", boundary.clone())
            } else {
                ("DIST", format!("{boundary} vs {alternative}"))
            }
        }
        GapKind::DerivedTiltUnshown {
            position,
            expression,
        } => {
            if position.is_empty() {
                ("TILT", expression.clone())
            } else if expression.is_empty() {
                ("TILT", position.clone())
            } else {
                ("TILT", format!("{position} in {expression}"))
            }
        }
        GapKind::PairUncovered { classes } => ("PAIR", classes.join(" x ")),
        GapKind::Other { kind, subject } => (kind.as_str(), subject.clone()),
    }
}

fn format_change_first(tcf: &ToBeChangedFirst) -> String {
    if !tcf.helpers.is_empty() {
        return tcf
            .helpers
            .iter()
            .map(|h| match h.applications_at_most {
                Some(max) => format!("{} (<={max})", h.helper),
                None => h.helper.clone(),
            })
            .collect::<Vec<_>>()
            .join("; ");
    }
    if !tcf.figures.is_empty() {
        return tcf.figures.join(", ");
    }
    "refactor".to_string()
}
