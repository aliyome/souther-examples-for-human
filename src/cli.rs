use std::path::PathBuf;

use crate::model::Report;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Human,
    Compact,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputMode {
    RunSouther(Vec<String>),
    Stdin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliConfig {
    pub output_mode: OutputMode,
    pub color_mode: ColorMode,
    pub require_adequate: bool,
    pub input_mode: InputMode,
    pub sou_paths: Vec<PathBuf>,
}

impl CliConfig {
    pub fn target_label(&self, report: &Report) -> String {
        if !self.sou_paths.is_empty() {
            return self
                .sou_paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(" ");
        }
        if !report.sources.is_empty() {
            return report
                .sources
                .values()
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
        }
        if !report.modules.is_empty() {
            return report
                .modules
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
        }
        "stdin".to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    Run(CliConfig),
    Help,
    Version,
}

pub fn parse_args<I, S>(args: I, stdin_is_tty: bool) -> Result<CliAction, String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut output_mode = OutputMode::Human;
    let mut color_mode = ColorMode::Auto;
    let mut require_adequate = false;
    let mut passthrough = Vec::new();
    let mut iter = args.into_iter().map(Into::into);

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(CliAction::Help),
            "-V" | "--version" => return Ok(CliAction::Version),
            "--compact" => output_mode = OutputMode::Compact,
            "--require-adequate" => require_adequate = true,
            "--color" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--color requires a value: auto, always, or never".to_string())?;
                color_mode = parse_color_mode(&value)?;
            }
            "--format" => {
                return Err(
                    "--format is managed internally by souther-ex; use --compact for compact plain-text output"
                        .to_string(),
                );
            }
            other if other.starts_with("--color=") => {
                let value = &other["--color=".len()..];
                color_mode = parse_color_mode(value)?;
            }
            other if other.starts_with("--format=") => {
                return Err(
                    "--format is managed internally by souther-ex; use --compact for compact plain-text output"
                        .to_string(),
                );
            }
            _ => passthrough.push(arg),
        }
    }

    let sou_paths: Vec<PathBuf> = passthrough
        .iter()
        .filter(|arg| !arg.starts_with('-') && arg.ends_with(".sou"))
        .map(PathBuf::from)
        .collect();

    let input_mode = if passthrough.is_empty() {
        if stdin_is_tty {
            return Err(
                "no input provided: pass souther arguments or pipe `souther examples --format json` to stdin (try --help)"
                    .to_string(),
            );
        }
        InputMode::Stdin
    } else {
        InputMode::RunSouther(passthrough)
    };

    Ok(CliAction::Run(CliConfig {
        output_mode,
        color_mode,
        require_adequate,
        input_mode,
        sou_paths,
    }))
}

fn parse_color_mode(value: &str) -> Result<ColorMode, String> {
    match value {
        "auto" => Ok(ColorMode::Auto),
        "always" => Ok(ColorMode::Always),
        "never" => Ok(ColorMode::Never),
        other => Err(format!(
            "invalid --color value '{other}': expected auto, always, or never"
        )),
    }
}

pub fn should_use_color(mode: ColorMode, stdout_is_tty: bool, no_color_env: bool) -> bool {
    match mode {
        ColorMode::Always => true,
        ColorMode::Never => false,
        ColorMode::Auto => stdout_is_tty && !no_color_env,
    }
}

pub fn help_text() -> &'static str {
    "\
souther-ex - human- and LLM-friendly renderer for `souther examples --format json`

USAGE:
    souther-ex [OPTIONS] <SOUTHER_ARGS...>
    souther examples --format json <ARGS...> | souther-ex [OPTIONS]

OPTIONS:
    --compact                  Token-efficient plain text output (1 line per gap, no ANSI)
    --require-adequate         Exit non-zero unless adequacy is satisfied with no uncovered
                               partition axes/pairs
    --color <auto|always|never>
                               Control ANSI color output (default: auto; respects NO_COLOR)
    -h, --help                 Print help information
    -V, --version              Print version information

All other arguments (such as --strict, --generate, --behavior, .sou files) are passed
directly to `souther examples --format json`.
"
}

pub fn version_text() -> String {
    format!("souther-ex {}", env!("CARGO_PKG_VERSION"))
}
