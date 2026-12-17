//! Small command surface for installers and unattended update checks.
use std::{io::Write, process::ExitCode};

pub const HELP: &str = "calculator-rs — a native desktop calculator\n\nUSAGE:\n  calculator-rs [--lang en] [--compact | --expanded] [--light | --high-contrast]
           [--converter | --programmer | --graph | --formulas | --notes | --dates | --currency]\n  calculator-rs --version\n  calculator-rs update --check\n  calculator-rs update\n  calculator-rs update --rollback\n\nOPTIONS:\n  --lang en      Start in English (kept for script compatibility)\n  --compact      Open the compact window (default)\n  --expanded     Open the larger window\n  --light        Start with the light appearance\n  --high-contrast  Start with the high-contrast appearance\n  --help, -h     Show this help\n  --version, -V  Print the installed version\n  --welcome      Open the welcome setup screen\n  --settings     Open settings\n  --converter    Open the unit converter\n  --programmer   Open the programmer workspace\n  --graph        Open the graph workspace\n  --formulas     Open the formulas workspace\n  --notes        Open Math notes\n  --dates        Open date calculation\n  --currency     Open currency converter\n\nUpdates are disabled until a release source is configured.\n";

pub fn handle(args: &[String], output: &mut impl Write) -> Result<Option<ExitCode>, String> {
    let first = args.first().map(String::as_str);
    match first {
        Some("--version" | "-V") if args.len() == 1 => {
            writeln!(output, "calculator-rs {}", env!("CARGO_PKG_VERSION"))
                .map_err(|e| e.to_string())?;
            return Ok(Some(ExitCode::SUCCESS));
        }
        Some("--help" | "-h") if args.len() == 1 => {
            write!(output, "{HELP}").map_err(|e| e.to_string())?;
            return Ok(Some(ExitCode::SUCCESS));
        }
        Some("update") if args.get(1).map(String::as_str) == Some("--rollback") => {
            if args.len() != 2 {
                return Err("Usage: calculator-rs update [--check | --rollback]".into());
            }
            let version = crate::updater::rollback()?;
            writeln!(
                output,
                "Restored calculator-rs {version}. Run calculator-rs update --rollback again to undo."
            )
            .map_err(|e| e.to_string())?;
            return Ok(Some(ExitCode::SUCCESS));
        }
        Some("update") => {
            if args.len() > 2 || (args.len() == 2 && args[1] != "--check") {
                return Err("Usage: calculator-rs update [--check | --rollback]".into());
            }
            writeln!(output, "Checking for updates …").map_err(|e| e.to_string())?;
            match crate::updater::check()? {
                None => {
                    writeln!(output, "calculator-rs is up to date.").map_err(|e| e.to_string())?;
                }
                Some(plan) => {
                    writeln!(
                        output,
                        "Update available: {} -> {}",
                        env!("CARGO_PKG_VERSION"),
                        plan.version
                    )
                    .map_err(|e| e.to_string())?;
                    if args.len() == 1 {
                        crate::updater::install(&plan)?;
                        writeln!(
                            output,
                            "Update installed. Restart calculator-rs to use the new version."
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
            }
            return Ok(Some(ExitCode::SUCCESS));
        }
        _ => {}
    }
    validate_gui_args(args)?;
    Ok(None)
}

pub fn validate_gui_args(args: &[String]) -> Result<(), String> {
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--lang" => {
                i += 1;
                crate::i18n::Language::parse(args.get(i).ok_or("--lang requires en")?)?;
            }
            "--screenshot" => {
                if !cfg!(windows) {
                    return Err("Screenshot export is available on Windows.".into());
                }
                i += 1;
                if args
                    .get(i)
                    .is_none_or(|s| s.is_empty() || s.starts_with("--"))
                {
                    return Err("--screenshot requires a PNG file path".into());
                }
            }
            // --demo, --settings and --welcome stage documentation screenshots.
            "--compact" | "--expanded" | "--light" | "--high-contrast" | "--demo"
            | "--settings" | "--welcome" | "--converter" | "--programmer" | "--graph"
            | "--formulas" | "--notes" | "--dates" | "--currency" => {}
            value => {
                return Err(format!(
                    "Unknown argument: {value}. Run calculator-rs --help."
                ));
            }
        }
        i += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn version_and_help_work_without_opening_the_gui_or_network() {
        let mut output = Vec::new();
        assert!(
            handle(&args(&["--version"]), &mut output)
                .unwrap()
                .is_some()
        );
        assert_eq!(
            String::from_utf8(output).unwrap(),
            format!("calculator-rs {}\n", env!("CARGO_PKG_VERSION"))
        );
        let mut output = Vec::new();
        assert!(handle(&args(&["--help"]), &mut output).unwrap().is_some());
        assert!(
            String::from_utf8(output)
                .unwrap()
                .contains("update --check")
        );
    }
    #[test]
    fn opens_math_notes_directly() {
        assert_eq!(validate_gui_args(&args(&["--notes", "--compact"])), Ok(()));
        assert!(HELP.contains("--notes"));
    }
    #[test]
    fn invalid_and_incomplete_arguments_are_rejected() {
        for values in [
            &["--lang"][..],
            &["--lang", "tr"],
            &["--lang", "de"],
            &["--unknown"],
            &["--screenshot"],
            &["update", "--force"],
            &["--version", "extra"],
        ] {
            assert!(handle(&args(values), &mut Vec::new()).is_err());
        }
        assert!(
            handle(&args(&["--lang", "en", "--compact"]), &mut Vec::new())
                .unwrap()
                .is_none()
        );
    }
}
