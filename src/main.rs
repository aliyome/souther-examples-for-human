use std::io::{self, IsTerminal, Read};
use std::process::ExitCode;

use souther_ex::cli::{self, CliAction, InputMode, OutputMode};
use souther_ex::model::Report;
use souther_ex::render;
use souther_ex::runner;
use souther_ex::schema::RawReport;
use souther_ex::source::SourceResolver;

fn main() -> ExitCode {
    let stdin_is_tty = io::stdin().is_terminal();
    let args = std::env::args().skip(1);

    let action = match cli::parse_args(args, stdin_is_tty) {
        Ok(action) => action,
        Err(err) => {
            eprintln!("souther-ex: {err}");
            return ExitCode::from(2);
        }
    };

    let config = match action {
        CliAction::Help => {
            print!("{}", cli::help_text());
            return ExitCode::SUCCESS;
        }
        CliAction::Version => {
            println!("{}", cli::version_text());
            return ExitCode::SUCCESS;
        }
        CliAction::Run(cfg) => cfg,
    };

    let (json_input, exit_code) = match &config.input_mode {
        InputMode::RunSouther(passthrough) => match runner::run_souther(passthrough) {
            Ok(result) => {
                // souther がコンパイルエラー等で非ゼロ終了かつ stdout が空ならそのまま終了コードを返す
                if result.stdout.trim().is_empty() && result.exit_code != 0 {
                    return ExitCode::from((result.exit_code & 0xff) as u8);
                }
                (result.stdout, result.exit_code)
            }
            Err(err) => {
                eprintln!("souther-ex: {err}");
                return ExitCode::from(1);
            }
        },
        InputMode::Stdin => {
            let mut buf = String::new();
            if let Err(err) = io::stdin().read_to_string(&mut buf) {
                eprintln!("souther-ex: failed to read stdin: {err}");
                return ExitCode::from(1);
            }
            (buf, 0)
        }
    };

    let raw: RawReport = match serde_json::from_str(&json_input) {
        Ok(raw) => raw,
        Err(err) => {
            eprintln!("souther-ex: failed to parse souther JSON: {err}");
            return ExitCode::from(if exit_code != 0 {
                (exit_code & 0xff) as u8
            } else {
                1
            });
        }
    };

    let report = Report::from_raw(raw);
    let target_label = config.target_label(&report);
    let resolver = SourceResolver::new(report.sources.clone(), config.sou_paths.clone());

    let rendered = match config.output_mode {
        OutputMode::Human => {
            let stdout_is_tty = io::stdout().is_terminal();
            let no_color = std::env::var_os("NO_COLOR").is_some();
            let use_color = cli::should_use_color(config.color_mode, stdout_is_tty, no_color);
            render::human::render(&report, &resolver, &target_label, use_color)
        }
        OutputMode::Compact => render::compact::render(&report, &resolver, &target_label),
    };

    print!("{rendered}");

    let mut final_exit = (exit_code & 0xff) as u8;
    if config.require_adequate
        && let Some(failure_msg) = report.format_adequacy_gate_failures()
    {
        eprintln!("{failure_msg}");
        if final_exit == 0 {
            final_exit = 1;
        }
    }

    ExitCode::from(final_exit)
}
