use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use souther_ex::cli::{self, CliAction, ColorMode, InputMode, OutputMode};
use souther_ex::model::{Adequacy, BoundaryPoint, GapKind, Report, ReportStatus};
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
