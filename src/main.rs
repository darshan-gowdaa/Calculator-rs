#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;
use std::sync::atomic::{AtomicBool, Ordering};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
static RESTART: AtomicBool = AtomicBool::new(false);
static SCREENSHOT_FAILED: AtomicBool = AtomicBool::new(false);

/// Lets a GUI-subsystem build print to the terminal it was started from.
fn attach_console() {
    #[cfg(windows)]
    // SAFETY: Win32 console attachment uses a valid constant sentinel and ignores errors.
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(
            windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS,
        );
    }
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| {
        matches!(
            s.as_str(),
            "--version" | "-V" | "--help" | "-h" | "update" | "--screenshot"
        )
    }) {
        attach_console();
    }
    match calculator_rs::cli::handle(&args, &mut std::io::stdout()) {
        Ok(Some(code)) => return code,
        Err(error) => {
            // A mistyped option must not fail silently from a terminal.
            attach_console();
            eprintln!("{error}");
            return std::process::ExitCode::FAILURE;
        }
        Ok(None) => {}
    }
    // Remember the program's path after quick CLI flags exit so `--version` avoids extra I/O.
    let executable = calculator_rs::updater::running_executable();
    if let Err(error) = ui::run(args) {
        eprintln!("Could not start calculator-rs: {error}");
        return std::process::ExitCode::FAILURE;
    }
    if SCREENSHOT_FAILED.load(Ordering::SeqCst) {
        return std::process::ExitCode::FAILURE;
    }
    if RESTART.load(Ordering::SeqCst)
        && let Ok(exe) = executable
        && let Err(error) = std::process::Command::new(exe).spawn()
    {
        eprintln!("Could not restart calculator-rs: {error}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
