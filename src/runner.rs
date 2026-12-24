use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunResult {
    pub stdout: String,
    pub exit_code: i32,
}

/// `souther examples --format json <passthrough...>` を実行する。
/// stderr はそのまま継承し、`--generate` やコンパイル診断を透過する。
pub fn run_souther(passthrough: &[String]) -> Result<RunResult, String> {
    let bin = std::env::var("SOUTHER_BIN").unwrap_or_else(|_| "souther".to_string());
    let output = Command::new(&bin)
        .args(["examples", "--format", "json"])
        .args(passthrough)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("failed to execute '{bin}': {e}"))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("souther stdout was not valid UTF-8: {e}"))?;
    let exit_code = output.status.code().unwrap_or(1);

    Ok(RunResult { stdout, exit_code })
}
