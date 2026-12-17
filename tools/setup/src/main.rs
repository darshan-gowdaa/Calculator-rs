#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use flate2::read::ZlibDecoder;
use std::{
    env, fs,
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};
use windows::{
    Win32::{
        Foundation::PROPERTYKEY,
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize, IPersistFile, StructuredStorage::PROPVARIANT,
        },
        UI::{
            Shell::{IShellLinkW, PropertiesSystem::IPropertyStore, ShellLink},
            WindowsAndMessaging::{
                IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MB_YESNO, MessageBoxW,
                SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
            },
        },
    },
    core::{GUID, HSTRING, Interface, PCWSTR},
};
use winreg::{RegKey, enums::*};

const TRAILER_MAGIC: &[u8; 8] = b"CRSPKG01";
const BUNDLE_MAGIC: &[u8; 8] = b"CRSBUND1";
const APP_USER_MODEL_ID: &str = "DarshanGowdaGS.calculator-rs.Desktop";
const UNINSTALL_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\calculator-rs.Desktop";
const APP_PATHS_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\App Paths\calculator-rs.exe";
const GPU_PREFS_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
const OWNERSHIP_KEY: &str = r"Software\calculator-rs\Desktop";
const CALCULATOR_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\AppKey\18";
const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

struct Options {
    silent: bool,
    uninstall: bool,
    desktop: bool,
    user_path: bool,
    calc_key: bool,
    start_menu: bool,
    launch: bool,
    dir: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            silent: false,
            uninstall: false,
            desktop: false,
            user_path: false,
            calc_key: false,
            start_menu: true,
            launch: true,
            dir: None,
        }
    }
}

fn parse_args() -> Result<Options, String> {
    let mut opts = Options::default();
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--silent" | "/S" | "/VERYSILENT" => {
                opts.silent = true;
                opts.launch = false;
            }
            "--uninstall" => opts.uninstall = true,
            "--desktop" => opts.desktop = true,
            "--path" => opts.user_path = true,
            "--calc-key" => opts.calc_key = true,
            "--no-startmenu" => opts.start_menu = false,
            "--launch" => opts.launch = true,
            "--no-launch" => opts.launch = false,
            "--dir" => {
                i += 1;
                let value = args.get(i).ok_or("--dir requires a directory path")?;
                opts.dir = Some(PathBuf::from(value));
            }
            other => return Err(format!("Unknown installer flag: {other}")),
        }
        i += 1;
    }
    Ok(opts)
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn msg_box(title: &str, body: &str, flags: u32) -> i32 {
    let t = to_wide(title);
    let b = to_wide(body);
    // SAFETY: `b` and `t` are valid NUL-terminated UTF-16 slices outliving the call.
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(b.as_ptr()),
            PCWSTR(t.as_ptr()),
            windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE(flags),
        )
        .0
    }
}

fn default_install_dir() -> Result<PathBuf, String> {
    let local = env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(local).join("Programs").join("calculator-rs"))
}

fn app_data_dir() -> Result<PathBuf, String> {
    let roaming = env::var_os("APPDATA").ok_or("APPDATA is not set")?;
    Ok(PathBuf::from(roaming).join("calculator-rs").join("data"))
}

fn start_menu_shortcut() -> Result<PathBuf, String> {
    let roaming = env::var_os("APPDATA").ok_or("APPDATA is not set")?;
    Ok(PathBuf::from(roaming)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("calculator-rs.lnk"))
}

fn desktop_shortcut() -> Result<PathBuf, String> {
    let profile = env::var_os("USERPROFILE").ok_or("USERPROFILE is not set")?;
    Ok(PathBuf::from(profile)
        .join("Desktop")
        .join("calculator-rs.lnk"))
}

fn read_trailer_payload(exe: &Path) -> Result<(u64, Vec<u8>), String> {
    let mut file = fs::File::open(exe).map_err(|e| e.to_string())?;
    let total = file.metadata().map_err(|e| e.to_string())?.len();
    if total < 16 {
        return Err("Installer executable has no embedded payload.".into());
    }
    file.seek(SeekFrom::End(-16)).map_err(|e| e.to_string())?;
    let mut footer = [0u8; 16];
    file.read_exact(&mut footer).map_err(|e| e.to_string())?;
    if &footer[8..16] != TRAILER_MAGIC {
        return Err("Installer payload signature not found.".into());
    }
    let len_bytes: [u8; 8] = footer[0..8]
        .try_into()
        .map_err(|_| "Corrupted installer payload header")?;
    let len = u64::from_le_bytes(len_bytes);
    let payload_offset = total
        .checked_sub(16 + len)
        .ok_or("Corrupted installer payload length")?;
    file.seek(SeekFrom::Start(payload_offset))
        .map_err(|e| e.to_string())?;
    let compressed_len = usize::try_from(len).map_err(|_| "Installer payload too large")?;
    let mut compressed = vec![0u8; compressed_len];
    file.read_exact(&mut compressed)
        .map_err(|e| e.to_string())?;
    let mut decoder = ZlibDecoder::new(&compressed[..]);
    let mut raw = Vec::new();
    decoder.read_to_end(&mut raw).map_err(|e| e.to_string())?;
    Ok((payload_offset, raw))
}

fn read_u16(buf: &mut &[u8]) -> Result<u16, String> {
    if buf.len() < 2 {
        return Err("Truncated bundle header".into());
    }
    let val = u16::from_le_bytes([buf[0], buf[1]]);
    *buf = &buf[2..];
    Ok(val)
}

fn read_u32(buf: &mut &[u8]) -> Result<u32, String> {
    let (&head, rest) = buf
        .split_first_chunk::<4>()
        .ok_or("Truncated bundle count")?;
    *buf = rest;
    Ok(u32::from_le_bytes(head))
}

fn read_u64(buf: &mut &[u8]) -> Result<u64, String> {
    let (&head, rest) = buf
        .split_first_chunk::<8>()
        .ok_or("Truncated bundle file size")?;
    *buf = rest;
    Ok(u64::from_le_bytes(head))
}

fn extract_bundle(
    raw: &[u8],
    install_dir: &Path,
    data_dir: &Path,
) -> Result<(String, u64), String> {
    if raw.len() < 12 || &raw[..8] != BUNDLE_MAGIC {
        return Err("Invalid embedded bundle magic".into());
    }
    let mut cur = &raw[8..];
    let ver_len = read_u16(&mut cur)? as usize;
    if cur.len() < ver_len {
        return Err("Truncated version string".into());
    }
    let version = std::str::from_utf8(&cur[..ver_len])
        .map_err(|_| "Invalid UTF-8 version")?
        .to_owned();
    cur = &cur[ver_len..];
    let count = read_u32(&mut cur)?;
    let mut installed_bytes = 0u64;
    for _ in 0..count {
        let path_len = read_u16(&mut cur)? as usize;
        if cur.len() < path_len {
            return Err("Truncated entry path".into());
        }
        let rel = std::str::from_utf8(&cur[..path_len]).map_err(|_| "Invalid UTF-8 path")?;
        cur = &cur[path_len..];
        let raw_size = read_u64(&mut cur)?;
        let size = usize::try_from(raw_size).map_err(|_| "Bundle entry exceeds address space")?;
        if cur.len() < size {
            return Err("Truncated entry data".into());
        }
        let data = &cur[..size];
        cur = &cur[size..];
        installed_bytes += size as u64;

        let dest = if rel == "data/theme.ico" {
            let icon = data_dir.join("theme.ico");
            if icon.exists() {
                continue;
            }
            icon
        } else {
            if rel.contains("..") || Path::new(rel).is_absolute() {
                return Err(format!("Unsafe bundle path: {rel}"));
            }
            install_dir.join(rel.replace('/', "\\"))
        };
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&dest, data).map_err(|e| format!("Failed writing {}: {e}", dest.display()))?;
    }
    Ok((version, installed_bytes))
}

fn create_shortcut(
    lnk_path: &Path,
    target_exe: &Path,
    working_dir: &Path,
    icon_path: &Path,
) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    struct ComInit(bool);
    impl Drop for ComInit {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: balances successful `CoInitializeEx` on this thread.
                unsafe { CoUninitialize() };
            }
        }
    }
    // SAFETY: initializes COM apartment cleanly on this thread and balances via `ComInit`.
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let _com_guard = ComInit(hr.is_ok());
    // SAFETY: `ShellLink` CLSID creates an in-process COM `IShellLinkW` instance.
    let link: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
        .map_err(|e| e.to_string())?;
    // SAFETY: `link` is a valid initialized `IShellLinkW` COM interface.
    unsafe { link.SetPath(&HSTRING::from(target_exe.as_os_str())) }.map_err(|e| e.to_string())?;
    // SAFETY: `link` is a valid initialized `IShellLinkW` COM interface.
    unsafe { link.SetWorkingDirectory(&HSTRING::from(working_dir.as_os_str())) }
        .map_err(|e| e.to_string())?;
    // SAFETY: `link` is a valid initialized `IShellLinkW` COM interface.
    unsafe { link.SetDescription(&HSTRING::from("calculator-rs")) }.map_err(|e| e.to_string())?;
    if icon_path.exists() {
        // SAFETY: `link` is a valid initialized `IShellLinkW` COM interface.
        unsafe { link.SetIconLocation(&HSTRING::from(icon_path.as_os_str()), 0) }
            .map_err(|e| e.to_string())?;
    }
    if let Ok(store) = link.cast::<IPropertyStore>() {
        let value = PROPVARIANT::from(APP_USER_MODEL_ID);
        // SAFETY: `store` is a valid COM `IPropertyStore` interface and `value` is initialized.
        let _ = unsafe { store.SetValue(&PKEY_APP_USER_MODEL_ID, &value) };
        // SAFETY: `store` is a valid COM `IPropertyStore` interface.
        let _ = unsafe { store.Commit() };
    }
    let persist: IPersistFile = link.cast().map_err(|e| e.to_string())?;
    // SAFETY: `persist` is a valid `IPersistFile` interface and path HSTRING outlives call.
    unsafe { persist.Save(&HSTRING::from(lnk_path.as_os_str()), true) }
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn broadcast_env_change() {
    let env_wide = to_wide("Environment");
    // SAFETY: `env_wide` is NUL-terminated UTF-16 valid across synchronous `SendMessageTimeoutW`.
    unsafe {
        let _ = SendMessageTimeoutW(
            windows::Win32::Foundation::HWND(0xffff as _),
            WM_SETTINGCHANGE,
            windows::Win32::Foundation::WPARAM(0),
            windows::Win32::Foundation::LPARAM(env_wide.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            1000,
            None,
        );
    }
}

fn encode_reg_string(value: &str) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    let mut bytes = Vec::with_capacity((value.len() + 1) * 2);
    for w in std::ffi::OsStr::new(value).encode_wide().chain(Some(0)) {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    bytes
}

fn update_user_path(bin_dir: &str, add: bool) -> io::Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (env_key, _) = hkcu.create_subkey("Environment")?;
    let (owner, _) = hkcu.create_subkey(OWNERSHIP_KEY)?;
    let previous_owned: Option<String> = owner.get_value("OwnedPath").ok();
    let vtype = env_key
        .get_raw_value("Path")
        .map(|val| val.vtype)
        .unwrap_or(winreg::enums::RegType::REG_EXPAND_SZ);
    let current: String = env_key.get_value("Path").unwrap_or_default();
    let mut parts: Vec<String> = current
        .split(';')
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && !s.eq_ignore_ascii_case(bin_dir)
                && !previous_owned
                    .as_deref()
                    .is_some_and(|old| s.eq_ignore_ascii_case(old))
        })
        .map(str::to_owned)
        .collect();
    if add {
        parts.push(bin_dir.to_owned());
        env_key.set_raw_value(
            "Path",
            &winreg::RegValue {
                bytes: encode_reg_string(&parts.join(";")).into(),
                vtype,
            },
        )?;
        owner.set_value("OwnedPath", &bin_dir)?;
        broadcast_env_change();
    } else if previous_owned
        .as_deref()
        .is_some_and(|owned| owned.eq_ignore_ascii_case(bin_dir))
    {
        env_key.set_raw_value(
            "Path",
            &winreg::RegValue {
                bytes: encode_reg_string(&parts.join(";")).into(),
                vtype,
            },
        )?;
        let _ = owner.delete_value("OwnedPath");
        broadcast_env_change();
    }
    Ok(())
}

fn set_calculator_key(exe_path: &str, enable: bool) -> io::Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(CALCULATOR_KEY)?;
    let (owner, _) = hkcu.create_subkey(OWNERSHIP_KEY)?;
    let current: Option<String> = key.get_value("ShellExecute").ok();
    let owned: Option<String> = owner.get_value("CalculatorKeyOwned").ok();
    if enable {
        if let Some(cur) = current
            && !cur.eq_ignore_ascii_case(exe_path)
            && !owned
                .as_deref()
                .is_some_and(|v| cur.eq_ignore_ascii_case(v))
        {
            owner.set_value("PreviousCalculatorKey", &cur)?;
        }
        owner.set_value("CalculatorKeyOwned", &exe_path)?;
        key.set_value("ShellExecute", &exe_path)?;
    } else if owned
        .as_deref()
        .is_some_and(|v| v.eq_ignore_ascii_case(exe_path))
    {
        if current
            .as_deref()
            .is_some_and(|v| v.eq_ignore_ascii_case(exe_path))
        {
            match owner.get_value::<String, _>("PreviousCalculatorKey") {
                Ok(prev) => key.set_value("ShellExecute", &prev)?,
                Err(_) => {
                    let _ = key.delete_value("ShellExecute");
                }
            }
        }
        let _ = owner.delete_value("PreviousCalculatorKey");
        let _ = owner.delete_value("CalculatorKeyOwned");
    }
    Ok(())
}

fn install(opts: &Options) -> Result<(), String> {
    let self_exe = env::current_exe().map_err(|e| e.to_string())?;
    let (stub_len, raw_bundle) = read_trailer_payload(&self_exe)?;
    let install_dir = match &opts.dir {
        Some(d) => d.clone(),
        None => default_install_dir()?,
    };
    let data_dir = app_data_dir()?;
    if !opts.silent {
        let answer = msg_box(
            "calculator-rs Setup",
            &format!(
                "Install calculator-rs to:\n{}\n\nYour existing calculations and settings will be preserved.",
                install_dir.display()
            ),
            MB_YESNO.0 | MB_ICONINFORMATION.0,
        );
        if answer != IDYES.0 {
            return Ok(());
        }
    }

    let (version, installed_bytes) = extract_bundle(&raw_bundle, &install_dir, &data_dir)?;
    let bin_dir = install_dir.join("bin");
    let exe_path = bin_dir.join("calculator-rs.exe");
    let exe_str = exe_path.to_string_lossy().into_owned();
    let uninstall_exe = install_dir.join("uninstall.exe");

    // Copy stub-only prefix so uninstall.exe stays ~300 KB.
    let mut src = fs::File::open(&self_exe).map_err(|e| e.to_string())?;
    let mut stub_bytes = vec![0u8; stub_len as usize];
    src.read_exact(&mut stub_bytes).map_err(|e| e.to_string())?;
    let mut out = fs::File::create(&uninstall_exe).map_err(|e| e.to_string())?;
    out.write_all(&stub_bytes).map_err(|e| e.to_string())?;
    drop(out);

    let icon_path = data_dir.join("theme.ico");
    if opts.start_menu {
        create_shortcut(&start_menu_shortcut()?, &exe_path, &install_dir, &icon_path)?;
    }
    if opts.desktop {
        create_shortcut(&desktop_shortcut()?, &exe_path, &install_dir, &icon_path)?;
    }

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (uninst, _) = hkcu
        .create_subkey(UNINSTALL_KEY)
        .map_err(|e| e.to_string())?;
    uninst
        .set_value("DisplayName", &"calculator-rs")
        .map_err(|e| e.to_string())?;
    uninst
        .set_value("DisplayVersion", &version)
        .map_err(|e| e.to_string())?;
    uninst
        .set_value("Publisher", &"Darshan Gowda G S")
        .map_err(|e| e.to_string())?;
    uninst
        .set_value("URLInfoAbout", &"https://github.com/darshan-gowdaa")
        .map_err(|e| e.to_string())?;
    uninst
        .set_value("DisplayIcon", &exe_str)
        .map_err(|e| e.to_string())?;
    uninst
        .set_value("InstallLocation", &install_dir.to_string_lossy().as_ref())
        .map_err(|e| e.to_string())?;
    uninst
        .set_value(
            "UninstallString",
            &format!("\"{}\" --uninstall", uninstall_exe.display()),
        )
        .map_err(|e| e.to_string())?;
    uninst
        .set_value(
            "QuietUninstallString",
            &format!("\"{}\" --uninstall --silent", uninstall_exe.display()),
        )
        .map_err(|e| e.to_string())?;
    uninst
        .set_value("NoModify", &1u32)
        .map_err(|e| e.to_string())?;
    uninst
        .set_value("NoRepair", &1u32)
        .map_err(|e| e.to_string())?;
    let kb = ((installed_bytes + stub_len) / 1024).max(1) as u32;
    uninst
        .set_value("EstimatedSize", &kb)
        .map_err(|e| e.to_string())?;

    let (app_paths, _) = hkcu
        .create_subkey(APP_PATHS_KEY)
        .map_err(|e| e.to_string())?;
    app_paths
        .set_value("", &exe_str)
        .map_err(|e| e.to_string())?;
    app_paths
        .set_value("Path", &bin_dir.to_string_lossy().as_ref())
        .map_err(|e| e.to_string())?;

    // Prefer integrated / power-saving GPU (DXGI adapter 0) on hybrid laptops.
    let (gpu_prefs, _) = hkcu
        .create_subkey(GPU_PREFS_KEY)
        .map_err(|e| e.to_string())?;
    gpu_prefs
        .set_value(&exe_str, &"GpuPreference=1;")
        .map_err(|e| e.to_string())?;

    if opts.user_path {
        let _ = update_user_path(&bin_dir.to_string_lossy(), true);
    }
    if opts.calc_key {
        let _ = set_calculator_key(&exe_str, true);
    }

    if !opts.silent {
        let launch_now = msg_box(
            "calculator-rs Setup",
            &format!("calculator-rs v{version} was installed.\n\nLaunch calculator-rs now?"),
            MB_YESNO.0 | MB_ICONINFORMATION.0,
        );
        if launch_now == IDYES.0 {
            let _ = Command::new(&exe_path).spawn();
        }
    } else if opts.launch {
        let _ = Command::new(&exe_path).spawn();
    }
    Ok(())
}

fn uninstall(opts: &Options) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let install_dir = hkcu
        .open_subkey(UNINSTALL_KEY)
        .ok()
        .and_then(|k| k.get_value::<String, _>("InstallLocation").ok())
        .map(PathBuf::from)
        .or_else(|| opts.dir.clone())
        .unwrap_or_else(|| default_install_dir().unwrap_or_default());
    let exe_path = install_dir.join("bin").join("calculator-rs.exe");
    let exe_str = exe_path.to_string_lossy().into_owned();
    let bin_dir = install_dir.join("bin");

    match fs::remove_file(&exe_path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(format!(
                "Close running calculator-rs windows before uninstalling ({e})."
            ));
        }
    }
    let _ = set_calculator_key(&exe_str, false);
    let _ = update_user_path(&bin_dir.to_string_lossy(), false);
    if let Ok(gpu_prefs) = hkcu.open_subkey_with_flags(GPU_PREFS_KEY, KEY_WRITE) {
        let _ = gpu_prefs.delete_value(&exe_str);
    }
    let _ = hkcu.delete_subkey_all(APP_PATHS_KEY);
    let _ = hkcu.delete_subkey_all(UNINSTALL_KEY);
    let _ = hkcu.delete_subkey(OWNERSHIP_KEY);

    if let Ok(sm) = start_menu_shortcut() {
        let _ = fs::remove_file(sm);
    }
    if let Ok(dk) = desktop_shortcut() {
        let _ = fs::remove_file(dk);
    }
    let _ = fs::remove_file(bin_dir.join("calculator-rs.previous.exe"));
    let _ = fs::remove_file(bin_dir.join("calculator-rs.exe.update-lock"));
    let _ = fs::remove_dir(&bin_dir);
    let _ = fs::remove_file(install_dir.join("calculator-rs-LICENSE.txt"));
    let _ = fs::remove_dir_all(install_dir.join("licenses"));

    if !opts.silent {
        msg_box(
            "calculator-rs Uninstall",
            "calculator-rs has been uninstalled. Your saved calculations in AppData were kept.",
            MB_OK.0 | MB_ICONINFORMATION.0,
        );
    }

    // Schedule removal of uninstall.exe + empty install_dir after this process exits.
    let uninstall_path = install_dir.join("uninstall.exe");
    let cmd = format!(
        "for /L %i in (1,1,10) do @(del /f /q \"{}\" 2>nul & if not exist \"{}\" (rmdir \"{}\" 2>nul & exit) & ping -n 2 127.0.0.1 >nul)",
        uninstall_path.display(),
        uninstall_path.display(),
        install_dir.display()
    );
    use std::os::windows::process::CommandExt;
    let _ = Command::new("cmd")
        .args(["/C", &cmd])
        .creation_flags(0x0800_0000)
        .spawn();
    Ok(())
}

fn main() -> ExitCode {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            msg_box("calculator-rs Setup", &e, MB_OK.0 | MB_ICONERROR.0);
            return ExitCode::FAILURE;
        }
    };
    let result = if opts.uninstall {
        uninstall(&opts)
    } else {
        install(&opts)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if !opts.silent {
                msg_box("calculator-rs Setup", &e, MB_OK.0 | MB_ICONERROR.0);
            } else {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}
