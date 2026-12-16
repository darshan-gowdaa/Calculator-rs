mod app;
mod calculator;
mod colors;
mod formulas;
mod history_display;
mod key_binding;
mod m3;
mod notes;
mod screenshot;
mod settings;
mod shortcuts;
mod storage;
mod theme;
mod themed_icon;
mod welcome;
mod workspaces;

pub fn run(args: Vec<String>) -> gpui::Result<()> {
    app::run(args)
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(windows)]
fn system_high_contrast() -> bool {
    use windows_sys::Win32::UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW},
    };
    let mut settings = HIGHCONTRASTW {
        cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
        dwFlags: 0,
        lpszDefaultScheme: std::ptr::null_mut(),
    };
    // The structure is sized and writable as required by SystemParametersInfoW.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            settings.cbSize,
            (&mut settings as *mut HIGHCONTRASTW).cast(),
            0,
        )
    };
    ok != 0 && settings.dwFlags & HCF_HIGHCONTRASTON != 0
}

#[cfg(windows)]
fn system_reduced_motion() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut enabled = 0i32;
    // The API writes a BOOL to the supplied pointer.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast(),
            0,
        )
    };
    ok == 0 || enabled == 0
}

#[cfg(not(windows))]
fn system_reduced_motion() -> bool {
    true
}

#[cfg(not(windows))]
fn system_high_contrast() -> bool {
    false
}
