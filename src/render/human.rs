use std::fmt::Write as _;

use crate::model::{
    Adequacy, CheckCount, Gap, GapKind, Report, ReportStatus, SourceLocation, ToBeChangedFirst,
};
use crate::source::SourceResolver;

struct Palette {
    red: &'static str,
    green: &'static str,
    yellow: &'static str,
    cyan: &'static str,
    dim: &'static str,
    bold: &'static str,
    reset: &'static str,
}

impl Palette {
    fn new(use_color: bool) -> Self {
        if use_color {
            Self {
                red: "\x1b[31m",
                green: "\x1b[32m",
                yellow: "\x1b[33m",
                cyan: "\x1b[36m",
                dim: "\x1b[2m",
                bold: "\x1b[1m",
                reset: "\x1b[0m",
            }
        } else {
            Self {
                red: "",
                green: "",
                yellow: "",
                cyan: "",
                dim: "",
                bold: "",
                reset: "",
            }
        }
    }
}

pub fn render(
    report: &Report,
    resolver: &SourceResolver,
    target_label: &str,
    use_color: bool,
) -> String {
    let p = Palette::new(use_color);
    let mut out = String::new();

    let total_gaps = report.total_gaps();
    let total_rows = report.total_rows();
    let total_behaviors = report.total_behaviors();
    let counts = format!(
        "({}, {})",
        plural(total_rows, "row", "rows"),
        plural(total_behaviors, "behavior", "behaviors")
    );

    match &report.adequacy {
        Adequacy::Satisfied => {
            let _ = writeln!(
                out,
                "{bold}{target_label}{reset}  {green}✓ adequate{reset} {dim}{counts}{reset}",
                bold = p.bold,
                green = p.green,
                dim = p.dim,
                reset = p.reset,
            );
        }
        Adequacy::NotSatisfied => {
            let missing = plural(total_gaps, "missing example", "missing examples");
            let _ = writeln!(
                out,
                "{bold}{target_label}{reset}  {red}✗ {missing}{reset} {dim}{counts}{reset}",
                bold = p.bold,
                red = p.red,
                dim = p.dim,
                reset = p.reset,
            );
        }
        Adequacy::Undetermined => {
            let _ = writeln!(
                out,
                "{bold}{target_label}{reset}  {yellow}? undetermined{reset} {dim}{counts}{reset}",
                bold = p.bold,
                yellow = p.yellow,
                dim = p.dim,
                reset = p.reset,
            );
        }
        Adequacy::Unknown(label) => {
            let _ = writeln!(
                out,
                "{bold}{target_label}{reset}  {yellow}? {label}{reset} {dim}{counts}{reset}",
                bold = p.bold,
                yellow = p.yellow,
                dim = p.dim,
                reset = p.reset,
            );
        }
    }

    let multi_module = report.modules.len() > 1;
    let mut has_body = false;

    for module in &report.modules {
        for behavior in &module.behaviors {
            if behavior.gaps.is_empty() {
                continue;
            }
            has_body = true;
            out.push('\n');
            let owner = if multi_module && !module.name.is_empty() {
                format!("{}.{}", module.name, behavior.name)
            } else {
                behavior.name.clone()
            };
            let _ = writeln!(
                out,
                "{bold}behavior {owner}{reset}",
                bold = p.bold,
                reset = p.reset
            );

            let groups = group_by_location(&behavior.gaps);
            let total_in_behavior = behavior.gaps.len();
            let mut rendered_idx = 0;

            for (loc_opt, gaps) in groups {
                let snippet = loc_opt.as_ref().and_then(|loc| {
                    resolver
                        .read_line(loc)
                        .map(|line_text| (loc, line_text))
                });

                if let Some((loc, line_text)) = &snippet {
                    render_snippet(&mut out, loc, line_text, &p);
                }

                for gap in gaps {
                    rendered_idx += 1;
                    let branch = if rendered_idx == total_in_behavior {
                        "└─"
                    } else {
                        "├─"
                    };
                    let loc_suffix = if snippet.is_none() {
                        format_loc_suffix(gap.location.as_ref(), resolver, &p)
                    } else {
                        String::new()
                    };
                    let (tag, detail) = format_gap_parts(gap);
                    let _ = writeln!(
                        out,
                        "  {dim}{branch}{reset} {red}{tag:<5}{reset} {detail}{loc_suffix}",
                        dim = p.dim,
                        red = p.red,
                        reset = p.reset,
                    );
                }
            }
        }

        for decl in &module.declarations {
            if decl.gaps.is_empty() {
                continue;
            }
            has_body = true;
            out.push('\n');
            let owner = if multi_module && !module.name.is_empty() {
                format!("{}.{}", module.name, decl.name)
            } else {
                decl.name.clone()
            };
            let _ = writeln!(
                out,
                "{bold}type {owner}{reset}",
                bold = p.bold,
                reset = p.reset
            );

            let total_in_decl = decl.gaps.len();
            for (idx, gap) in decl.gaps.iter().enumerate() {
                let branch = if idx + 1 == total_in_decl {
                    "└─"
                } else {
                    "├─"
                };
                let (tag, detail) = format_gap_parts(gap);
                let loc_suffix = format_loc_suffix(gap.location.as_ref(), resolver, &p);
                let _ = writeln!(
                    out,
                    "  {dim}{branch}{reset} {red}{tag:<5}{reset} {detail}{loc_suffix}",
                    dim = p.dim,
                    red = p.red,
                    reset = p.reset,
                );
            }

            for ex in &decl.exclusions {
                let _ = writeln!(
                    out,
                    "  {dim}({summary}){reset}",
                    dim = p.dim,
                    summary = ex.summary,
                    reset = p.reset,
                );
            }
        }
    }

    let change_first_items: Vec<(String, &ToBeChangedFirst)> = report
        .modules
        .iter()
        .flat_map(|m| {
            m.behaviors.iter().filter_map(move |b| {
                b.to_be_changed_first.as_ref().map(|tcf| {
                    let owner = if multi_module && !m.name.is_empty() {
                        format!("{}.{}", m.name, b.name)
                    } else {
                        b.name.clone()
                    };
                    (owner, tcf)
                })
            })
        })
        .collect();

    if !change_first_items.is_empty() {
        has_body = true;
        out.push('\n');
        let _ = writeln!(
            out,
            "{bold}{yellow}Change first:{reset}",
            bold = p.bold,
            yellow = p.yellow,
            reset = p.reset
        );
        let len = change_first_items.len();
        for (idx, (owner, tcf)) in change_first_items.iter().enumerate() {
            let branch = if idx + 1 == len { "└─" } else { "├─" };
            let detail = format_change_first(tcf);
            let _ = writeln!(
                out,
                "  {dim}{branch}{reset} {yellow}{owner}{reset} {detail}",
                dim = p.dim,
                yellow = p.yellow,
                reset = p.reset,
            );
        }
    }

    if report.adequacy != Adequacy::Undetermined {
        let undecided_items: Vec<(String, &Gap)> = report
            .modules
            .iter()
            .flat_map(|m| {
                let beh = m.behaviors.iter().flat_map(move |b| {
                    let owner = if multi_module && !m.name.is_empty() {
                        format!("{}.{}", m.name, b.name)
                    } else {
                        b.name.clone()
                    };
                    b.undecided.iter().map(move |g| (owner.clone(), g))
                });
                let decl = m.declarations.iter().flat_map(move |d| {
                    let owner = if multi_module && !m.name.is_empty() {
                        format!("{}.{}", m.name, d.name)
                    } else {
                        d.name.clone()
                    };
                    d.undecided.iter().map(move |g| (owner.clone(), g))
                });
                beh.chain(decl)
            })
            .collect();

        if !undecided_items.is_empty() {
            has_body = true;
            out.push('\n');
            let _ = writeln!(
                out,
                "{bold}{yellow}Undecided:{reset}",
                bold = p.bold,
                yellow = p.yellow,
                reset = p.reset
            );
            let len = undecided_items.len();
            for (idx, (owner, gap)) in undecided_items.iter().enumerate() {
                let branch = if idx + 1 == len { "└─" } else { "├─" };
                let (tag, detail) = format_gap_parts(gap);
                let loc_suffix = format_loc_suffix(gap.location.as_ref(), resolver, &p);
                let _ = writeln!(
                    out,
                    "  {dim}{branch}{reset} {yellow}{tag:<5}{reset} {owner}: {detail}{loc_suffix}",
                    dim = p.dim,
                    yellow = p.yellow,
                    reset = p.reset,
                );
            }
        }
    }

    if report.adequacy == Adequacy::Undetermined && !report.kept_open_by.is_empty() {
        has_body = true;
        out.push('\n');
        let _ = writeln!(
            out,
            "{bold}{yellow}Undetermined:{reset}",
            bold = p.bold,
            yellow = p.yellow,
            reset = p.reset
        );
        let len = report.kept_open_by.len();
        for (idx, item) in report.kept_open_by.iter().enumerate() {
            let branch = if idx + 1 == len { "└─" } else { "├─" };
            if item.about.is_empty() {
                let _ = writeln!(
                    out,
                    "  {dim}{branch}{reset} {yellow}{kind}{reset}",
                    dim = p.dim,
                    yellow = p.yellow,
                    kind = item.kind,
                    reset = p.reset,
                );
            } else {
                let _ = writeln!(
                    out,
                    "  {dim}{branch}{reset} {yellow}{kind}{reset}: {about}",
                    dim = p.dim,
                    yellow = p.yellow,
                    kind = item.kind,
                    about = item.about,
                    reset = p.reset,
                );
            }
        }
    }

    if has_body || report.checks.signature.total > 0 || report.checks.partitions.total > 0 {
        out.push('\n');
    }

    let check_items = [
        ("signature", report.checks.signature),
        ("partitions", report.checks.partitions),
        ("branches", report.checks.branches),
        ("rules", report.checks.rules),
        ("interactions", report.checks.interactions),
        ("replacement", report.checks.replacement),
    ];
    let non_zero: Vec<String> = check_items
        .into_iter()
        .filter(|(_, c)| c.total > 0)
        .map(|(name, c)| format_check_item(name, c, &p))
        .collect();
    if !non_zero.is_empty() {
        let _ = writeln!(
            out,
            "{dim}Checks:{reset}  {}",
            non_zero.join("  "),
            dim = p.dim,
            reset = p.reset
        );
    }

    let partial_note = if report.status == ReportStatus::Partial
        && report.adequacy != Adequacy::Undetermined
    {
        if report.weakening.is_empty() {
            "partial; ".to_string()
        } else {
            format!("partial: {}; ", report.weakening.join(", "))
        }
    } else {
        String::new()
    };

    let status_text = match &report.adequacy {
        Adequacy::Satisfied => {
            if partial_note.is_empty() {
                format!("{green}adequate{reset}", green = p.green, reset = p.reset)
            } else {
                format!(
                    "{green}adequate{reset} {dim}({}){reset}",
                    partial_note.trim_end_matches("; "),
                    green = p.green,
                    dim = p.dim,
                    reset = p.reset
                )
            }
        }
        Adequacy::NotSatisfied => format!(
            "{red}not adequate{reset} {dim}({partial_note}fails under --strict){reset}",
            red = p.red,
            dim = p.dim,
            reset = p.reset
        ),
        Adequacy::Undetermined => format!(
            "{yellow}undetermined{reset} {dim}(incomplete measurement){reset}",
            yellow = p.yellow,
            dim = p.dim,
            reset = p.reset
        ),
        Adequacy::Unknown(s) => format!("{yellow}{s}{reset}", yellow = p.yellow, reset = p.reset),
    };
    let _ = writeln!(
        out,
        "{dim}Status:{reset}  {status_text}",
        dim = p.dim,
        reset = p.reset
    );

    if total_gaps > 0 {
        let _ = writeln!(out, "{dim}Next:{reset}", dim = p.dim, reset = p.reset);
        let _ = writeln!(
            out,
            "  {cyan}souther examples {target_label} --generate{reset}",
            cyan = p.cyan,
            reset = p.reset
        );
        let _ = writeln!(
            out,
            "  {cyan}souther examples {target_label}{reset}",
            cyan = p.cyan,
            reset = p.reset
        );
    }

    out
}

fn group_by_location<'a>(gaps: &'a [Gap]) -> Vec<(Option<SourceLocation>, Vec<&'a Gap>)> {
    let mut groups: Vec<(Option<SourceLocation>, Vec<&'a Gap>)> = Vec::new();
    for gap in gaps {
        if let Some((_, list)) = groups.iter_mut().find(|(loc, _)| loc == &gap.location) {
            list.push(gap);
        } else {
            groups.push((gap.location.clone(), vec![gap]));
        }
    }
    groups
}

fn render_snippet(out: &mut String, loc: &SourceLocation, line_text: &str, p: &Palette) {
    let line_num = loc.line.to_string();
    let pad = " ".repeat(line_num.len());
    let _ = writeln!(
        out,
        "  {dim}│ {line_num} │{reset} {line_text}",
        dim = p.dim,
        reset = p.reset,
    );
    if loc.column > 0 {
        let caret_pad = " ".repeat(loc.column.saturating_sub(1));
        let _ = writeln!(
            out,
            "  {dim}│ {pad} │{reset} {caret_pad}{cyan}^{reset}",
            dim = p.dim,
            cyan = p.cyan,
            reset = p.reset,
        );
    }
}

fn format_loc_suffix(
    loc: Option<&SourceLocation>,
    resolver: &SourceResolver,
    p: &Palette,
) -> String {
    let Some(loc) = loc else {
        return String::new();
    };
    let file = resolver
        .display_name(&loc.source_id)
        .unwrap_or(&loc.source_id);
    if loc.column > 0 {
        format!(
            " {dim}({file}:{}:{}){reset}",
            loc.line,
            loc.column,
            dim = p.dim,
            reset = p.reset
        )
    } else {
        format!(
            " {dim}({file}:{}){reset}",
            loc.line,
            dim = p.dim,
            reset = p.reset
        )
    }
}

fn format_check_item(name: &str, count: CheckCount, p: &Palette) -> String {
    if count.is_passed() {
        format!(
            "{name} {}/{} {green}✓{reset}",
            count.passed,
            count.total,
            green = p.green,
            reset = p.reset
        )
    } else {
        format!(
            "{name} {}/{} {red}✗{reset}",
            count.passed,
            count.total,
            red = p.red,
            reset = p.reset
        )
    }
}

fn format_gap_parts(gap: &Gap) -> (&str, String) {
    match &gap.kind {
        GapKind::BoundaryUnmet {
            point, expression, ..
        } => (point.tag(), expression.clone()),
        GapKind::DomainPointUncovered {
            point, expression, ..
        } => (point.tag(), expression.clone()),
        GapKind::OutputCaseUnspecified { case_name } => (
            "CASE",
            format!("{case_name} (no example produces this output case)"),
        ),
        GapKind::AxisClassUncovered { class_desc, .. } => ("CLASS", class_desc.clone()),
        GapKind::ArmUnreached { label, construct } => match construct {
            Some(c) => ("ARM", format!("{label} ({c} arm unreached)")),
            None => ("ARM", format!("{label} (arm unreached)")),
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
        GapKind::Other { kind, subject } => {
            if subject.is_empty() {
                (kind.as_str(), String::new())
            } else {
                (kind.as_str(), subject.clone())
            }
        }
    }
}

fn format_change_first(tcf: &ToBeChangedFirst) -> String {
    if !tcf.helpers.is_empty() {
        let parts: Vec<String> = tcf
            .helpers
            .iter()
            .map(|h| {
                let mut desc = h.helper.clone();
                if let Some(max) = h.applications_at_most {
                    desc.push_str(&format!(" (<= {max} applications)"));
                }
                if !h.called_inside.is_empty() {
                    desc.push_str(&format!(" via {}", h.called_inside.join(", ")));
                }
                desc
            })
            .collect();
        return parts.join("; ");
    }
    if !tcf.figures.is_empty() {
        return tcf.figures.join(", ");
    }
    "refactor before measuring".to_string()
}

fn plural(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("{count} {singular}")
    } else {
        format!("{count} {plural}")
    }
}
