use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use souther_ex::cli::{self, CliAction, ColorMode, InputMode, OutputMode};
use souther_ex::model::{
    Adequacy, AdequacyGateFailure, BoundaryPoint, GapKind, Report, ReportStatus,
};
use souther_ex::render;
use souther_ex::schema::RawReport;
use souther_ex::source::SourceResolver;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn load_report(name: &str) -> Report {
    let json = std::fs::read_to_string(fixture_path(name)).expect("fixture JSON を読み込めること");
    let raw: RawReport = serde_json::from_str(&json).expect("RawReport のデシリアライズに成功すること");
    Report::from_raw(raw)
}

/// trip.json の 3 つのギャップ（behavior の ON/OFF、declaration の ON）と除外注記、
/// およびソーススニペット引用が人間向け出力とコンパクト出力の両方で正しく描画されること。
#[test]
fn trip_json_のギャップとスニペットと除外注記を描画できる() {
    let report = load_report("trip.json");

    assert_eq!(report.adequacy, Adequacy::NotSatisfied);
    assert_eq!(report.status, ReportStatus::Complete);
    assert_eq!(report.total_gaps(), 3);
    assert_eq!(report.total_rows(), 2);
    assert_eq!(report.total_behaviors(), 1);
    assert_eq!(report.checks.signature.passed, 2);
    assert_eq!(report.checks.signature.total, 2);
    assert_eq!(report.checks.partitions.passed, 4);
    assert_eq!(report.checks.partitions.total, 6);
    assert_eq!(report.checks.branches.passed, 2);
    assert_eq!(report.checks.branches.total, 2);
    assert_eq!(report.checks.rules.passed, 2);
    assert_eq!(report.checks.rules.total, 2);
    assert_eq!(report.checks.replacement.passed, 2);
    assert_eq!(report.checks.replacement.total, 2);

    let resolver = SourceResolver::new(report.sources.clone(), vec![fixture_path("trip.sou")]);

    let human = render::human::render(&report, &resolver, "trip.sou", false);
    assert!(human.contains("trip.sou  ✗ 3 missing examples (2 rows, 1 behavior)"));
    assert!(human.contains("behavior submit"));
    // 同じ行の ON/OFF は 1 つのスニペットブロックにまとまる
    assert_eq!(
        human
            .matches("│ 16 │     guard request.plannedCost.value <= 100000 else NeedsPreApproval")
            .count(),
        1
    );
    assert!(human.contains("├─ ON    request.plannedCost = 100000"));
    assert!(human.contains("└─ OFF   request.plannedCost = 100001"));
    assert!(human.contains("type Amount"));
    assert!(human.contains("└─ ON    value = 0"));
    assert!(human.contains("(values < 0 are ruled out by invariant)"));
    assert!(human.contains("Checks:  signature 2/2 ✓  partitions 4/6 ✗  branches 2/2 ✓  rules 2/2 ✓  replacement 2/2 ✓"));
    assert!(human.contains("Status:  not adequate (fails under --strict)"));
    assert!(human.contains("souther examples trip.sou --generate"));
    assert!(!human.contains("\x1b["));

    // ANSI カラー有効時はエスケープシーケンスを含む
    let human_color = render::human::render(&report, &resolver, "trip.sou", true);
    assert!(human_color.contains("\x1b[31m"));

    let compact = render::compact::render(&report, &resolver, "trip.sou");
    assert!(!compact.contains("\x1b["));
    assert!(!compact.contains('│'));
    assert!(!compact.contains('├'));
    assert!(!compact.contains('└'));
    let lines: Vec<&str> = compact.lines().collect();
    assert_eq!(
        lines,
        vec![
            "trip.sou: inadequate (3 gaps)",
            "- submit [trip.sou:16:37] ON request.plannedCost = 100000",
            "- submit [trip.sou:16:37] OFF request.plannedCost = 100001",
            "- Amount ON value = 0 (excluded: values < 0 are ruled out by invariant)",
        ]
    );
}

/// multi.json の 7 種類すべてのギャップ（output_case, axis_class, ON/OFF/OUT, arm, decision_rule）
/// が欠落なくモデル化・描画されること。
#[test]
fn multi_json_の7つのギャップ種別をすべて変換および描画できる() {
    let report = load_report("multi.json");

    assert_eq!(report.adequacy, Adequacy::NotSatisfied);
    assert_eq!(report.total_gaps(), 7);

    let gaps = &report.modules[0].behaviors[0].gaps;
    assert!(matches!(
        &gaps[0].kind,
        GapKind::OutputCaseUnspecified { case_name } if case_name == "Rejected"
    ));
    assert!(matches!(
        &gaps[1].kind,
        GapKind::AxisClassUncovered { class_desc, .. } if class_desc == "score: x < 60"
    ));
    assert!(matches!(
        &gaps[2].kind,
        GapKind::BoundaryUnmet {
            point: BoundaryPoint::On,
            expression,
            ..
        } if expression == "score = 60"
    ));
    assert!(matches!(
        &gaps[3].kind,
        GapKind::BoundaryUnmet {
            point: BoundaryPoint::Off,
            expression,
            ..
        } if expression == "score = 59"
    ));
    assert!(matches!(
        &gaps[4].kind,
        GapKind::DomainPointUncovered {
            point: BoundaryPoint::Out,
            expression,
            ..
        } if expression == "score < 59"
    ));
    assert!(matches!(
        &gaps[5].kind,
        GapKind::ArmUnreached { label, construct }
            if label == "else" && construct.as_deref() == Some("guard")
    ));
    assert!(matches!(
        &gaps[6].kind,
        GapKind::DecisionRuleUncovered { condition } if condition == "score >= 60 (denied)"
    ));

    let resolver = SourceResolver::new(report.sources.clone(), vec![]);
    let human = render::human::render(&report, &resolver, "multi.sou", false);
    assert!(human.contains("multi.sou  ✗ 7 missing examples (1 row, 1 behavior)"));
    assert!(human.contains("CASE  Rejected"));
    assert!(human.contains("CLASS score: x < 60"));
    assert!(human.contains("ON    score = 60"));
    assert!(human.contains("OFF   score = 59"));
    assert!(human.contains("OUT   score < 59"));
    assert!(human.contains("ARM   else (guard arm unreached)"));
    assert!(human.contains("RULE  score >= 60 (denied)"));

    let compact = render::compact::render(&report, &resolver, "multi.sou");
    let lines: Vec<&str> = compact.lines().collect();
    assert_eq!(lines.len(), 8);
    assert_eq!(lines[0], "multi.sou: inadequate (7 gaps)");
    assert!(compact.contains("- decide CASE Rejected"));
    assert!(compact.contains("- decide CLASS score: x < 60"));
    assert!(compact.contains("- decide [multi.sou:9:17] ON score = 60"));
    assert!(compact.contains("- decide [multi.sou:9:17] OFF score = 59"));
    assert!(compact.contains("- decide [multi.sou:9:17] OUT score < 59"));
    assert!(compact.contains("- decide [multi.sou:9:5] ARM guard else"));
    assert!(compact.contains("- decide RULE score >= 60 (denied)"));
}

/// trip_partial.json の undetermined 状態と keptOpenBy 理由が描画されること。
#[test]
fn trip_partial_json_のundeterminedとkept_open_byを描画できる() {
    let report = load_report("trip_partial.json");

    assert_eq!(report.adequacy, Adequacy::Undetermined);
    assert_eq!(report.status, ReportStatus::Partial);
    // undecided の findings は refused ではないためギャップ数に含めない
    assert_eq!(report.total_gaps(), 0);
    assert_eq!(report.kept_open_by.len(), 3);
    assert_eq!(report.total_rows(), 2);

    let resolver = SourceResolver::new(report.sources.clone(), vec![]);
    let human = render::human::render(&report, &resolver, "trip.sou", false);
    assert!(human.contains("trip.sou  ? undetermined (2 rows, 1 behavior)"));
    assert!(human.contains("Undetermined:"));
    assert!(human.contains("observation_absent: row submit / \"over limit\""));
    assert!(human.contains("observation_absent: row submit / \"within limit\""));
    assert!(human.contains("body_not_in_evaluation: behavior submit"));
    assert!(human.contains("Status:  undetermined (incomplete measurement)"));

    let compact = render::compact::render(&report, &resolver, "trip.sou");
    let lines: Vec<&str> = compact.lines().collect();
    assert_eq!(
        lines,
        vec![
            "trip.sou: undetermined (3 open)",
            "? observation_absent row submit / \"over limit\"",
            "? observation_absent row submit / \"within limit\"",
            "? body_not_in_evaluation behavior submit",
        ]
    );
}

/// ギャップ 0 件の satisfied レポートが簡潔に描画されること。
#[test]
fn satisfiedレポートがギャップ0件で描画される() {
    let json = r#"{
        "schemaVersion": 28,
        "compilerVersion": "0.5.1",
        "status": "complete",
        "adequacy": "satisfied",
        "keptOpenBy": [],
        "modules": [{
            "module": "example.ok",
            "status": "complete",
            "declarations": [],
            "behaviors": [{
                "name": "returnBook",
                "rows": 10,
                "status": "complete",
                "signature": {
                    "output": {
                        "declared": ["Returned", "NoTitle"],
                        "verified": ["Returned", "NoTitle"]
                    }
                },
                "branch": {
                    "obligations": [
                        { "disposition": "met" },
                        { "disposition": "met" }
                    ]
                },
                "findings": []
            }]
        }],
        "sources": { "0": "sample.sou" }
    }"#;

    let raw: RawReport = serde_json::from_str(json).unwrap();
    let report = Report::from_raw(raw);
    let resolver = SourceResolver::new(report.sources.clone(), vec![]);

    let human = render::human::render(&report, &resolver, "sample.sou", false);
    assert!(human.contains("sample.sou  ✓ adequate (10 rows, 1 behavior)"));
    assert!(human.contains("Checks:  signature 2/2 ✓  branches 2/2 ✓"));
    assert!(human.contains("Status:  adequate"));
    assert!(!human.contains("Next:"));

    let compact = render::compact::render(&report, &resolver, "sample.sou");
    assert_eq!(compact, "sample.sou: adequate (0 gaps)\n");
}

/// 未知の schemaVersion・追加フィールド・未知の finding.kind・reported 通知に対して安全にフォールバックすること。
#[test]
fn 未知のschema_versionやfinding_kindでもクラッシュせずフォールバックする() {
    let json = r#"{
        "schemaVersion": 999,
        "futureField": { "nested": true },
        "status": "complete",
        "adequacy": "not_satisfied",
        "modules": [{
            "module": "example.future",
            "behaviors": [{
                "name": "check",
                "rows": 1,
                "findings": [
                    {
                        "kind": "partition_not_derivable",
                        "disposition": "reported",
                        "subject": "ignored informational note"
                    },
                    {
                        "kind": "brand_new_gap_kind",
                        "disposition": "refused",
                        "subject": "something uncovered"
                    }
                ]
            }]
        }],
        "sources": {}
    }"#;

    let raw: RawReport = serde_json::from_str(json).unwrap();
    let report = Report::from_raw(raw);

    assert_eq!(report.schema_version, Some(999));
    assert_eq!(report.total_gaps(), 1);
    assert_eq!(
        report.modules[0].behaviors[0].gaps[0].kind,
        GapKind::Other {
            kind: "brand_new_gap_kind".to_string(),
            subject: "something uncovered".to_string(),
        }
    );

    let resolver = SourceResolver::new(BTreeMap::new(), vec![]);
    let compact = render::compact::render(&report, &resolver, "example.future");
    assert_eq!(
        compact,
        "example.future: inadequate (1 gaps)\n- check brand_new_gap_kind something uncovered\n"
    );
}

/// CLI 引数パーサとカラー判定が仕様通りに動作すること。
#[test]
fn cli引数パースとno_color判定を検証する() {
    // --compact + パススルー引数 + .sou 抽出
    let action = cli::parse_args(
        ["--compact", "--strict", "--behavior", "submit", "src/trip.sou"],
        true,
    )
    .unwrap();
    match action {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.output_mode, OutputMode::Compact);
            assert_eq!(cfg.color_mode, ColorMode::Auto);
            assert!(!cfg.require_adequate);
            assert_eq!(
                cfg.input_mode,
                InputMode::RunSouther(vec![
                    "--strict".to_string(),
                    "--behavior".to_string(),
                    "submit".to_string(),
                    "src/trip.sou".to_string(),
                ])
            );
            assert_eq!(cfg.sou_paths, vec![PathBuf::from("src/trip.sou")]);
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // --require-adequate は souther へパススルーされずフラグとして保持される
    let action = cli::parse_args(["--require-adequate", "--strict", "src/trip.sou"], true).unwrap();
    match action {
        CliAction::Run(cfg) => {
            assert!(cfg.require_adequate);
            assert_eq!(
                cfg.input_mode,
                InputMode::RunSouther(vec!["--strict".to_string(), "src/trip.sou".to_string()])
            );
        }
        other => panic!("unexpected action: {other:?}"),
    }

    // stdin パイプ入力で --require-adequate のみ指定しても Stdin モードになる
    let action = cli::parse_args(["--require-adequate"], false).unwrap();
    assert!(matches!(
        action,
        CliAction::Run(cfg) if cfg.input_mode == InputMode::Stdin && cfg.require_adequate
    ));

    // ヘルプテキストに --require-adequate が含まれる
    assert!(cli::help_text().contains("--require-adequate"));

    // --color=always / --color never
    let action = cli::parse_args(["--color=always", "a.sou"], true).unwrap();
    assert!(matches!(
        action,
        CliAction::Run(cfg) if cfg.color_mode == ColorMode::Always
    ));
    let action = cli::parse_args(["--color", "never", "a.sou"], true).unwrap();
    assert!(matches!(
        action,
        CliAction::Run(cfg) if cfg.color_mode == ColorMode::Never
    ));

    // --format は明確なエラーで拒否される
    let err1 = cli::parse_args(["--format", "json", "a.sou"], true).unwrap_err();
    assert!(err1.contains("--format"));
    assert!(err1.contains("--compact"));
    let err2 = cli::parse_args(["--format=text", "a.sou"], true).unwrap_err();
    assert!(err2.contains("--format"));

    // 引数なし + パイプ入力なら Stdin モード
    let action = cli::parse_args(["--compact"], false).unwrap();
    assert!(matches!(
        action,
        CliAction::Run(cfg) if cfg.input_mode == InputMode::Stdin && cfg.output_mode == OutputMode::Compact
    ));

    // NO_COLOR 判定
    assert!(cli::should_use_color(ColorMode::Auto, true, false));
    assert!(!cli::should_use_color(ColorMode::Auto, true, true));
    assert!(!cli::should_use_color(ColorMode::Auto, false, false));
    assert!(cli::should_use_color(ColorMode::Always, false, true));
    assert!(!cli::should_use_color(ColorMode::Never, true, false));
}

/// 偽の SOUTHER_BIN スクリプトを使って終了コード伝播、stderr 透過、空 stdout 失敗時挙動、stdin パイプを検証する。
#[test]
fn ラッパー実行で終了コード伝播とstderr透過と空stdout失敗を処理できる() {
    let bin = env!("CARGO_BIN_EXE_souther-ex");
    let tmp_dir = std::env::temp_dir().join(format!(
        "souther-ex-test-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&tmp_dir).unwrap();

    // 1. --strict で非ゼロ終了コード + JSON 出力 + stderr 出力
    let strict_script = tmp_dir.join("fake_souther_strict.sh");
    let trip_json_path = fixture_path("trip.json");
    std::fs::write(
        &strict_script,
        format!(
            "#!/bin/sh\necho 'generated preview on stderr' >&2\ncat '{}'\nexit 1\n",
            trip_json_path.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&strict_script, std::fs::Permissions::from_mode(0o755)).unwrap();

    let output = Command::new(bin)
        .env("SOUTHER_BIN", &strict_script)
        .args(["--compact", "--strict", "trip.sou"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stdout.starts_with("trip.sou: inadequate (3 gaps)\n"));
    assert!(stderr.contains("generated preview on stderr"));

    // 2. コンパイル失敗（空 stdout + 非ゼロ終了コード）時は JSON パースエラーを出さず終了コードを伝播する
    let fail_script = tmp_dir.join("fake_souther_fail.sh");
    std::fs::write(
        &fail_script,
        "#!/bin/sh\necho 'compile error: syntax error' >&2\nexit 2\n",
    )
    .unwrap();
    std::fs::set_permissions(&fail_script, std::fs::Permissions::from_mode(0o755)).unwrap();

    let output = Command::new(bin)
        .env("SOUTHER_BIN", &fail_script)
        .args(["broken.sou"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stdout.is_empty());
    assert!(stderr.contains("compile error: syntax error"));
    assert!(!stderr.contains("failed to parse souther JSON"));

    // 3. stdin パイプ入力モード
    let mut child = Command::new(bin)
        .args(["--compact"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let trip_json = std::fs::read_to_string(&trip_json_path).unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(trip_json.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("trip.sou: inadequate (3 gaps)\n"));

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

/// injected behavior は verified が空でも specified が declared を満たしていれば signature チェックが ✓ になること。
#[test]
fn injected_behaviorのsignatureはspecified基準で達成判定される() {
    let json = r#"{
        "schemaVersion": 28,
        "status": "complete",
        "adequacy": "satisfied",
        "modules": [{
            "module": "example.account",
            "status": "complete",
            "behaviors": [{
                "name": "currentBalance",
                "implementation": "injected",
                "rows": 2,
                "status": "complete",
                "signature": {
                    "output": {
                        "declared": ["Balance", "NotFound"],
                        "specified": ["Balance", "NotFound"],
                        "verified": []
                    }
                },
                "findings": []
            }]
        }],
        "sources": { "0": "account.sou" }
    }"#;

    let raw: RawReport = serde_json::from_str(json).unwrap();
    let report = Report::from_raw(raw);
    assert_eq!(report.checks.signature.passed, 2);
    assert_eq!(report.checks.signature.total, 2);
    assert!(report.checks.signature.is_passed());

    let resolver = SourceResolver::new(report.sources.clone(), vec![]);
    let human = render::human::render(&report, &resolver, "account.sou", false);
    assert!(human.contains("Checks:  signature 2/2 ✓"));
}

/// rewrite_unnoticed・interaction_uncovered・boundary_not_told_from_another・tilt_of_a_derived_value_not_shown
/// が GapKind::Other に落ちず詳細つきで描画されること。
#[test]
fn 追加4種のrefused_findingを詳細つきで描画できる() {
    let json = r#"{
        "schemaVersion": 28,
        "status": "complete",
        "adequacy": "not_satisfied",
        "modules": [{
            "module": "example.crm",
            "status": "complete",
            "behaviors": [{
                "name": "convertLead",
                "implementation": "implemented",
                "rows": 5,
                "status": "complete",
                "interaction": {
                    "obligations": [
                        { "made": true },
                        { "made": true }
                    ],
                    "groups": [{
                        "group": 0,
                        "factors": [
                            { "outcomes": [[{ "kind": "arm", "construct": { "definition": "budgetReasons" }, "part": 0 }]] },
                            { "outcomes": [[{ "kind": "case", "at": "request.intent", "outcome": "OpportunityRequested" }]] }
                        ]
                    }]
                },
                "findings": [
                    {
                        "kind": "rewrite_unnoticed",
                        "disposition": "refused",
                        "subject": "convertLead",
                        "obligationId": {
                            "rewrite": "fold_after_one_step",
                            "module": "souther.list",
                            "definition": "map"
                        }
                    },
                    {
                        "kind": "interaction_uncovered",
                        "disposition": "refused",
                        "subject": "convertLead",
                        "pattern": { "group": 0, "fixed": [0, 0] },
                        "combinations": 2
                    },
                    {
                        "kind": "boundary_not_told_from_another",
                        "disposition": "refused",
                        "subject": "a = b / 2 * a - b = 10"
                    },
                    {
                        "kind": "tilt_of_a_derived_value_not_shown",
                        "disposition": "refused",
                        "subject": "1/3 * x + 1/3 * y / x",
                        "obligationId": { "position": "x" }
                    }
                ]
            }]
        }],
        "sources": { "0": "crm.sou" }
    }"#;

    let raw: RawReport = serde_json::from_str(json).unwrap();
    let report = Report::from_raw(raw);
    assert_eq!(report.total_gaps(), 4);
    assert_eq!(report.checks.interactions.passed, 2);
    assert_eq!(report.checks.interactions.total, 4);

    let gaps = &report.modules[0].behaviors[0].gaps;
    assert!(matches!(
        &gaps[0].kind,
        GapKind::RewriteUnnoticed { rewrite, target }
            if rewrite == "fold_after_one_step" && target == "souther.list.map"
    ));
    assert!(matches!(
        &gaps[1].kind,
        GapKind::InteractionUncovered { factors, combinations }
            if factors == &vec!["budgetReasons#0", "request.intent=OpportunityRequested"] && *combinations == 2
    ));
    assert!(matches!(
        &gaps[2].kind,
        GapKind::BoundaryNotToldApart { boundary, alternative }
            if boundary == "a = b" && alternative == "2 * a - b = 10"
    ));
    assert!(matches!(
        &gaps[3].kind,
        GapKind::DerivedTiltUnshown { position, expression }
            if position == "x" && expression == "1/3 * x + 1/3 * y"
    ));

    let resolver = SourceResolver::new(report.sources.clone(), vec![]);
    let human = render::human::render(&report, &resolver, "crm.sou", false);
    assert!(human.contains("REWR  fold_after_one_step in souther.list.map"));
    assert!(human.contains("INTER budgetReasons#0, request.intent=OpportunityRequested (2 combinations)"));
    assert!(human.contains("DIST  a = b vs 2 * a - b = 10"));
    assert!(human.contains("TILT  x in 1/3 * x + 1/3 * y"));
    assert!(human.contains("interactions 2/4 ✗"));

    let compact = render::compact::render(&report, &resolver, "crm.sou");
    assert!(compact.contains("- convertLead REWR fold_after_one_step in souther.list.map"));
    assert!(compact.contains("- convertLead INTER budgetReasons#0, request.intent=OpportunityRequested (2 combinations)"));
    assert!(compact.contains("- convertLead DIST a = b vs 2 * a - b = 10"));
    assert!(compact.contains("- convertLead TILT x in 1/3 * x + 1/3 * y"));
}

/// toBeChangedFirst と status == partial / weakening が人間向け・コンパクト出力の両方に描画されること。
#[test]
fn to_be_changed_firstとpartialとweakeningを描画できる() {
    let json = r#"{
        "schemaVersion": 28,
        "status": "partial",
        "adequacy": "not_satisfied",
        "weakening": ["behavior_to_be_changed_first"],
        "modules": [{
            "module": "example.billing",
            "status": "partial",
            "behaviors": [{
                "name": "issueInvoice",
                "rows": 3,
                "status": "partial",
                "weakening": ["behavior_to_be_changed_first"],
                "toBeChangedFirst": {
                    "figures": ["questions_a_statement_is_asked"],
                    "helpersAppliedToEachElement": [{
                        "helper": "example.billing.isBusinessDay",
                        "applicationsAtMost": 88,
                        "calledInside": ["example.billing.dueDate"]
                    }]
                },
                "findings": []
            }]
        }],
        "sources": { "0": "billing.sou" }
    }"#;

    let raw: RawReport = serde_json::from_str(json).unwrap();
    let report = Report::from_raw(raw);
    let resolver = SourceResolver::new(report.sources.clone(), vec![]);

    let human = render::human::render(&report, &resolver, "billing.sou", false);
    assert!(human.contains("Change first:"));
    assert!(human.contains("issueInvoice example.billing.isBusinessDay (<= 88 applications) via example.billing.dueDate"));
    assert!(human.contains("Status:  not adequate (partial: behavior_to_be_changed_first; fails under --strict)"));

    let compact = render::compact::render(&report, &resolver, "billing.sou");
    assert!(compact.contains("billing.sou: inadequate (0 gaps, partial: behavior_to_be_changed_first)"));
    assert!(compact.contains("! change_first issueInvoice example.billing.isBusinessDay (<=88)"));
}

/// undecided finding（pair_uncovered を含む）・空条件の decision_rule_uncovered・source 参照 keptOpenBy が描画されること。
#[test]
fn undecidedと無条件ルールとsource参照kept_open_byを描画できる() {
    let json = r#"{
        "schemaVersion": 28,
        "status": "complete",
        "adequacy": "not_satisfied",
        "modules": [{
            "module": "example.cli",
            "status": "complete",
            "behaviors": [{
                "name": "greet",
                "rows": 0,
                "status": "complete",
                "findings": [
                    {
                        "kind": "decision_rule_uncovered",
                        "disposition": "refused",
                        "subject": "greet",
                        "obligationId": { "behavior": "greet", "conditions": [] }
                    },
                    {
                        "kind": "pair_uncovered",
                        "disposition": "undecided",
                        "subject": "greet",
                        "obligationId": {
                            "behavior": "greet",
                            "classes": [
                                { "axis": "greet/category", "class": "General" },
                                { "axis": "greet/period", "class": "Short" }
                            ]
                        }
                    }
                ]
            }]
        }],
        "sources": { "0": "hello.sou" }
    }"#;

    let raw: RawReport = serde_json::from_str(json).unwrap();
    let report = Report::from_raw(raw);
    assert_eq!(report.total_gaps(), 1);
    assert_eq!(report.modules[0].behaviors[0].undecided.len(), 1);

    let resolver = SourceResolver::new(report.sources.clone(), vec![]);
    let human = render::human::render(&report, &resolver, "hello.sou", false);
    assert!(human.contains("RULE  no example takes this decision rule"));
    assert!(human.contains("Undecided:"));
    assert!(human.contains("PAIR  greet: category=General x period=Short"));

    let compact = render::compact::render(&report, &resolver, "hello.sou");
    assert!(compact.contains("- greet RULE no example takes this decision rule"));
    assert!(compact.contains("? greet PAIR category=General x period=Short"));

    // keptOpenBy の kind == "source" がファイル名に解決される
    let err_json = r#"{
        "schemaVersion": 28,
        "status": "partial",
        "adequacy": "undetermined",
        "keptOpenBy": [
            { "kind": "observation_absent", "about": { "kind": "source", "source": "0" } }
        ],
        "modules": [],
        "sources": { "0": "invoicing.sou" }
    }"#;
    let err_raw: RawReport = serde_json::from_str(err_json).unwrap();
    let err_report = Report::from_raw(err_raw);
    let err_resolver = SourceResolver::new(err_report.sources.clone(), vec![]);
    let err_human = render::human::render(&err_report, &err_resolver, "invoicing.sou", false);
    assert!(err_human.contains("observation_absent: source invoicing.sou"));
    let err_compact = render::compact::render(&err_report, &err_resolver, "invoicing.sou");
    assert!(err_compact.contains("? observation_absent source invoicing.sou"));
}

/// `--require-adequate` のゲート判定が adequacy・partition.axes・partition.pairs・reported finding の条件を正しく評価すること。
#[test]
fn require_adequateのゲート判定ロジックを各条件で検証する() {
    // 1. satisfied かつ use: "not_read" の軸のみ未カバー・partition_not_derivable あり → ゲート通過
    let pass_json = r#"{
        "schemaVersion": 28,
        "status": "complete",
        "adequacy": "satisfied",
        "modules": [{
            "module": "example.ok",
            "status": "complete",
            "behaviors": [{
                "name": "cancel",
                "rows": 2,
                "status": "complete",
                "partition": {
                    "axes": [
                        {
                            "axis": "cancel/order.status",
                            "path": "order.status",
                            "use": "read",
                            "classes": ["Open", "Closed"],
                            "covered": ["Closed", "Open"]
                        },
                        {
                            "axis": "cancel/order.note",
                            "path": "order.note",
                            "use": "not_read",
                            "classes": ["None", "Some"],
                            "covered": ["None"]
                        }
                    ],
                    "pairs": {
                        "total": 2,
                        "covered": 2,
                        "unknown": 0,
                        "between": [
                            { "one": "cancel/a", "other": "cancel/b", "total": 2, "covered": 2, "unknown": 0 }
                        ]
                    }
                },
                "findings": [
                    {
                        "kind": "partition_not_derivable",
                        "disposition": "reported",
                        "subject": "order.note@Some"
                    },
                    {
                        "kind": "partition_not_read",
                        "disposition": "reported",
                        "subject": "order.status"
                    }
                ]
            }]
        }],
        "sources": { "0": "ok.sou" }
    }"#;
    let pass_report = Report::from_raw(serde_json::from_str(pass_json).unwrap());
    assert!(pass_report.adequacy_gate_failures().is_empty());
    assert!(pass_report.format_adequacy_gate_failures().is_none());

    // 2. undetermined（trip_partial.json）→ NotAdequate で失敗
    let partial_report = load_report("trip_partial.json");
    let partial_failures = partial_report.adequacy_gate_failures();
    assert_eq!(
        partial_failures,
        vec![AdequacyGateFailure::NotAdequate {
            adequacy: Adequacy::Undetermined,
        }]
    );
    let partial_msg = partial_report.format_adequacy_gate_failures().unwrap();
    assert!(partial_msg.contains("souther-ex: --require-adequate failed:"));
    assert!(partial_msg.contains("adequacy is undetermined (3 open)"));

    // 3. adequacy == satisfied でも read / not_known / use 未指定の partition.axes と partition.pairs に未カバーがあれば失敗
    let uncovered_json = r#"{
        "schemaVersion": 28,
        "status": "complete",
        "adequacy": "satisfied",
        "modules": [{
            "module": "example.part",
            "status": "complete",
            "behaviors": [{
                "name": "calc",
                "rows": 3,
                "status": "complete",
                "partition": {
                    "axes": [
                        {
                            "axis": "calc/tier",
                            "path": "tier",
                            "use": "read",
                            "classes": ["Standard", "Gold"],
                            "covered": ["Standard"]
                        },
                        {
                            "axis": "calc/region",
                            "path": "region",
                            "use": "not_known",
                            "classes": ["Domestic", "Overseas"],
                            "covered": ["Domestic"]
                        },
                        {
                            "axis": "calc/channel",
                            "classes": ["Web", "Store"],
                            "covered": ["Web"]
                        },
                        {
                            "axis": "calc/unused",
                            "path": "unused",
                            "use": "not_read",
                            "classes": ["X", "Y"],
                            "covered": ["X"]
                        }
                    ],
                    "pairs": {
                        "total": 6,
                        "covered": 3,
                        "unknown": 3,
                        "between": [
                            { "one": "calc/tier", "other": "calc/region", "total": 6, "covered": 3, "unknown": 3 }
                        ]
                    }
                },
                "findings": [
                    {
                        "kind": "axis_class_uncovered",
                        "disposition": "reported",
                        "subject": "Gold (at tier)",
                        "obligationId": { "axis": "calc/tier", "class": "Gold" }
                    },
                    {
                        "kind": "pair_uncovered",
                        "disposition": "reported",
                        "subject": "calc",
                        "obligationId": {
                            "behavior": "calc",
                            "classes": [
                                { "axis": "calc/tier", "class": "Gold" },
                                { "axis": "calc/region", "class": "Overseas" }
                            ]
                        }
                    }
                ]
            }]
        }],
        "sources": { "0": "part.sou" }
    }"#;
    let uncovered_report = Report::from_raw(serde_json::from_str(uncovered_json).unwrap());
    let failures = uncovered_report.adequacy_gate_failures();
    // unused (not_read) は除外され、重複する reported axis_class_uncovered (tier=Gold) も重複排除される
    assert_eq!(failures.len(), 5);
    let msg = uncovered_report.format_adequacy_gate_failures().unwrap();
    assert!(msg.contains("calc: uncovered partition axis tier (Gold)"));
    assert!(msg.contains("calc: uncovered partition axis region (Overseas)"));
    assert!(msg.contains("calc: uncovered partition axis channel (Store)"));
    assert!(!msg.contains("unused"));
    assert!(msg.contains("calc: uncovered partition pairs 3/6 (tier x region: 3/6)"));
    assert!(msg.contains("calc: reported pair_uncovered tier=Gold x region=Overseas"));
    assert!(!msg.contains("reported axis_class_uncovered"));

    // 4. partition が空でも reported の axis_class_uncovered があれば検出される
    let reported_only_json = r#"{
        "schemaVersion": 28,
        "status": "complete",
        "adequacy": "satisfied",
        "modules": [{
            "module": "example.rep",
            "status": "complete",
            "behaviors": [{
                "name": "eval",
                "rows": 1,
                "status": "complete",
                "findings": [
                    {
                        "kind": "axis_class_uncovered",
                        "disposition": "reported",
                        "subject": "Overseas (at region)",
                        "obligationId": { "axis": "eval/region", "class": "Overseas" }
                    }
                ]
            }]
        }],
        "sources": {}
    }"#;
    let rep_report = Report::from_raw(serde_json::from_str(reported_only_json).unwrap());
    let rep_msg = rep_report.format_adequacy_gate_failures().unwrap();
    assert!(rep_msg.contains("eval: reported axis_class_uncovered region=Overseas"));
}

/// `--require-adequate` を指定した CLI 実行（ラッパーおよび stdin パイプ）で終了コードと stderr 出力を検証する。
#[test]
fn require_adequateオプションの終了コードとstderr出力を検証する() {
    let bin = env!("CARGO_BIN_EXE_souther-ex");
    let tmp_dir = std::env::temp_dir().join(format!(
        "souther-ex-gate-test-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&tmp_dir).unwrap();

    // 1. souther --strict が undetermined で終了コード 0 を返すケース
    let undet_script = tmp_dir.join("fake_souther_undet.sh");
    let partial_json_path = fixture_path("trip_partial.json");
    std::fs::write(
        &undet_script,
        format!("#!/bin/sh\ncat '{}'\nexit 0\n", partial_json_path.display()),
    )
    .unwrap();
    std::fs::set_permissions(&undet_script, std::fs::Permissions::from_mode(0o755)).unwrap();

    // --require-adequate なしなら souther の終了コード 0 をそのまま返す
    let without_flag = Command::new(bin)
        .env("SOUTHER_BIN", &undet_script)
        .args(["--compact", "--strict", "trip.sou"])
        .output()
        .unwrap();
    assert_eq!(without_flag.status.code(), Some(0));
    assert!(String::from_utf8(without_flag.stderr).unwrap().is_empty());

    // --require-adequate ありなら終了コード 1、通常レポートは stdout に維持し stderr に理由を出す
    let with_flag = Command::new(bin)
        .env("SOUTHER_BIN", &undet_script)
        .args(["--require-adequate", "--compact", "--strict", "trip.sou"])
        .output()
        .unwrap();
    assert_eq!(with_flag.status.code(), Some(1));
    let stdout = String::from_utf8(with_flag.stdout).unwrap();
    let stderr = String::from_utf8(with_flag.stderr).unwrap();
    assert!(stdout.starts_with("trip.sou: undetermined (3 open)\n"));
    assert!(stderr.contains("souther-ex: --require-adequate failed:"));
    assert!(stderr.contains("adequacy is undetermined (3 open)"));

    // 2. stdin パイプで adequacy == satisfied + 未カバーの partition.pairs があるケース → 終了コード 1
    let pairs_json = r#"{
        "schemaVersion": 28,
        "status": "complete",
        "adequacy": "satisfied",
        "modules": [{
            "module": "example.pairs",
            "status": "complete",
            "behaviors": [{
                "name": "calc",
                "rows": 2,
                "status": "complete",
                "partition": {
                    "axes": [
                        { "axis": "calc/a", "path": "a", "use": "read", "classes": ["A1", "A2"], "covered": ["A1", "A2"] },
                        { "axis": "calc/b", "path": "b", "use": "read", "classes": ["B1", "B2"], "covered": ["B1", "B2"] }
                    ],
                    "pairs": {
                        "total": 4,
                        "covered": 2,
                        "unknown": 2,
                        "between": [
                            { "one": "calc/a", "other": "calc/b", "total": 4, "covered": 2, "unknown": 2 }
                        ]
                    }
                },
                "findings": []
            }]
        }],
        "sources": { "0": "pairs.sou" }
    }"#;
    let mut child = Command::new(bin)
        .args(["--require-adequate", "--compact"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(pairs_json.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stdout, "pairs.sou: adequate (0 gaps)\n");
    assert!(stderr.contains("calc: uncovered partition pairs 2/4 (a x b: 2/4)"));

    // 3. stdin パイプで adequacy == satisfied かつ not_read 軸のみ未カバー → 終了コード 0
    let ok_json = r#"{
        "schemaVersion": 28,
        "status": "complete",
        "adequacy": "satisfied",
        "modules": [{
            "module": "example.ok",
            "status": "complete",
            "behaviors": [{
                "name": "cancel",
                "rows": 2,
                "status": "complete",
                "partition": {
                    "axes": [
                        { "axis": "cancel/status", "path": "status", "use": "read", "classes": ["Open", "Closed"], "covered": ["Open", "Closed"] },
                        { "axis": "cancel/note", "path": "note", "use": "not_read", "classes": ["None", "Some"], "covered": ["None"] }
                    ],
                    "pairs": { "total": 0, "covered": 0, "unknown": 0, "between": [] }
                },
                "findings": [
                    { "kind": "partition_not_derivable", "disposition": "reported", "subject": "note@Some" }
                ]
            }]
        }],
        "sources": { "0": "ok.sou" }
    }"#;
    let mut child = Command::new(bin)
        .args(["--require-adequate", "--compact"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(ok_json.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "ok.sou: adequate (0 gaps)\n"
    );
    assert!(String::from_utf8(output.stderr).unwrap().is_empty());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
