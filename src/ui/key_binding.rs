#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct CalcKeyProbe {
    pub hid_calculator_key: bool,
    pub keyboards: usize,
    pub existing_mapping: Option<String>,
    pub assigned_to_us: bool,
    pub can_restore: bool,
}

impl CalcKeyProbe {
    pub fn keyboard_present(&self) -> bool {
        self.hid_calculator_key || self.keyboards > 0 || self.existing_mapping.is_some()
    }
}

#[cfg(windows)]
mod platform {
    use super::CalcKeyProbe;
    use std::{io, path::Path};
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
    };

    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\AppKey\18";
    const OWNER: &str = r"Software\calculator-rs\Desktop";
    const HID_USAGE_PAGE_CONSUMER: u16 = 0x0C;
    const HID_USAGE_AL_CALCULATOR: u16 = 0x0192;

    fn read(key: &RegKey, name: &str) -> io::Result<Option<String>> {
        match key.get_value(name) {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn same_path(a: &str, b: &str) -> bool {
        a.eq_ignore_ascii_case(b)
    }

    fn change(
        root: &RegKey,
        key_path: &str,
        owner_path: &str,
        exe: &str,
        enable: bool,
    ) -> io::Result<()> {
        let (key, _) = root.create_subkey(key_path)?;
        let (owner, _) = root.create_subkey(owner_path)?;
        let current = read(&key, "ShellExecute")?;
        let current_assoc = read(&key, "Association")?;
        let owned = read(&owner, "CalculatorKeyOwned")?;
        if enable {
            if current
                .as_deref()
                .is_some_and(|value| same_path(value, exe))
                && owned.as_deref().is_some_and(|value| same_path(value, exe))
                && current_assoc.is_none()
            {
                return Ok(());
            }
            if !owned
                .as_deref()
                .is_some_and(|v| current.as_deref().is_some_and(|c| same_path(c, v)))
            {
                if let Some(value) = current {
                    owner.set_value("PreviousCalculatorKey", &value)?;
                } else if read(&owner, "PreviousCalculatorKey")?.is_some() {
                    owner.delete_value("PreviousCalculatorKey")?;
                }
                if let Some(assoc) = current_assoc {
                    owner.set_value("PreviousCalculatorKeyAssociation", &assoc)?;
                } else if read(&owner, "PreviousCalculatorKeyAssociation")?.is_some() {
                    owner.delete_value("PreviousCalculatorKeyAssociation")?;
                }
            }
            if read(&key, "Association")?.is_some() {
                key.delete_value("Association")?;
            }
            owner.set_value("CalculatorKeyOwned", &exe)?;
            key.set_value("ShellExecute", &exe)?;
        } else {
            if !owned.as_deref().is_some_and(|value| same_path(value, exe)) {
                return Err(io::Error::other(
                    "No previous calculator-key assignment was saved by this app.",
                ));
            }
            if !current
                .as_deref()
                .is_some_and(|value| same_path(value, exe))
            {
                return Err(io::Error::other(
                    "The calculator key was changed elsewhere; its current assignment was kept.",
                ));
            }
            match read(&owner, "PreviousCalculatorKey")? {
                Some(previous) => key.set_value("ShellExecute", &previous)?,
                None => key.delete_value("ShellExecute")?,
            }
            if read(&owner, "PreviousCalculatorKey")?.is_some() {
                owner.delete_value("PreviousCalculatorKey")?;
            }
            match read(&owner, "PreviousCalculatorKeyAssociation")? {
                Some(previous) => {
                    key.set_value("Association", &previous)?;
                    owner.delete_value("PreviousCalculatorKeyAssociation")?;
                }
                None => {
                    if read(&key, "Association")?.is_some() {
                        key.delete_value("Association")?;
                    }
                }
            }
            owner.delete_value("CalculatorKeyOwned")?;
        }
        Ok(())
    }

    pub(in crate::ui) fn set(enable: bool) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        let exe = Path::new(&exe)
            .to_str()
            .ok_or("The executable path is not valid Unicode.")?;
        change(&RegKey::predef(HKEY_CURRENT_USER), KEY, OWNER, exe, enable)
            .map_err(|error| error.to_string())
    }

    fn has_hid_calculator_button(preparsed: &[u8]) -> bool {
        use windows_sys::Win32::Devices::HumanInterfaceDevice::{
            HIDP_BUTTON_CAPS, HIDP_CAPS, HidP_GetButtonCaps, HidP_GetCaps, HidP_Input,
        };
        let mut caps = HIDP_CAPS::default();
        // SAFETY: `preparsed` is a valid preparsed-data buffer and `caps` is writable stack storage.
        let status = unsafe { HidP_GetCaps(preparsed.as_ptr() as _, &raw mut caps) };
        if status < 0 {
            return false;
        }
        let count = usize::from(caps.NumberInputButtonCaps);
        if count == 0 {
            return false;
        }
        let mut btn_caps = vec![HIDP_BUTTON_CAPS::default(); count];
        let mut len = caps.NumberInputButtonCaps;
        // SAFETY: `btn_caps` holds `count` writable elements and `preparsed` outlives the call.
        let btn_status = unsafe {
            HidP_GetButtonCaps(
                HidP_Input,
                btn_caps.as_mut_ptr(),
                &raw mut len,
                preparsed.as_ptr() as _,
            )
        };
        if btn_status < 0 {
            return false;
        }
        btn_caps.iter().take(usize::from(len)).any(|cap| {
            if cap.UsagePage != HID_USAGE_PAGE_CONSUMER {
                return false;
            }
            if cap.IsRange {
                // SAFETY: `cap.IsRange` selects the `Range` union variant.
                let range = unsafe { cap.Anonymous.Range };
                (range.UsageMin..=range.UsageMax).contains(&HID_USAGE_AL_CALCULATOR)
            } else {
                // SAFETY: `!cap.IsRange` selects the `NotRange` union variant.
                let single = unsafe { cap.Anonymous.NotRange };
                single.Usage == HID_USAGE_AL_CALCULATOR
            }
        })
    }

    fn scan_hid() -> (usize, bool) {
        use windows_sys::Win32::UI::Input::{
            GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RID_DEVICE_INFO,
            RIDI_DEVICEINFO, RIDI_PREPARSEDDATA, RIM_TYPEHID, RIM_TYPEKEYBOARD,
        };
        let mut count = 0u32;
        let entry_size = std::mem::size_of::<RAWINPUTDEVICELIST>() as u32;
        // SAFETY: null pointer queries the raw input device count into `count`.
        let res =
            unsafe { GetRawInputDeviceList(std::ptr::null_mut(), &raw mut count, entry_size) };
        if res == u32::MAX || count == 0 {
            return (0, false);
        }
        let mut devices = vec![RAWINPUTDEVICELIST::default(); count as usize];
        // SAFETY: `devices` has space for `count` `RAWINPUTDEVICELIST` entries.
        let written =
            unsafe { GetRawInputDeviceList(devices.as_mut_ptr(), &raw mut count, entry_size) };
        if written == u32::MAX {
            return (0, false);
        }
        let mut keyboards = 0usize;
        let mut hid_calc = false;
        for device in devices.into_iter().take(written as usize) {
            if device.dwType == RIM_TYPEKEYBOARD {
                keyboards += 1;
                continue;
            }
            if device.dwType != RIM_TYPEHID {
                continue;
            }
            let mut info = RID_DEVICE_INFO {
                cbSize: std::mem::size_of::<RID_DEVICE_INFO>() as u32,
                ..Default::default()
            };
            let mut info_size = info.cbSize;
            // SAFETY: `info` is sized with `cbSize` and writable for `RIDI_DEVICEINFO`.
            let res = unsafe {
                GetRawInputDeviceInfoW(
                    device.hDevice,
                    RIDI_DEVICEINFO,
                    (&raw mut info).cast(),
                    &raw mut info_size,
                )
            };
            if res == u32::MAX {
                continue;
            }
            // SAFETY: `device.dwType == RIM_TYPEHID` guarantees the `hid` union variant is active.
            let hid = unsafe { info.Anonymous.hid };
            if hid.usUsagePage != HID_USAGE_PAGE_CONSUMER {
                continue;
            }
            let mut pp_size = 0u32;
            // SAFETY: null buffer queries preparsed byte length into `pp_size`.
            unsafe {
                GetRawInputDeviceInfoW(
                    device.hDevice,
                    RIDI_PREPARSEDDATA,
                    std::ptr::null_mut(),
                    &raw mut pp_size,
                );
            }
            if pp_size == 0 {
                continue;
            }
            let mut preparsed = vec![0u8; pp_size as usize];
            // SAFETY: `preparsed` has `pp_size` allocated writable bytes.
            let got = unsafe {
                GetRawInputDeviceInfoW(
                    device.hDevice,
                    RIDI_PREPARSEDDATA,
                    preparsed.as_mut_ptr().cast(),
                    &raw mut pp_size,
                )
            };
            if let Some(slice) = preparsed.get(..got as usize)
                && !slice.is_empty()
                && has_hid_calculator_button(slice)
            {
                hid_calc = true;
            }
        }
        (keyboards, hid_calc)
    }

    pub(in crate::ui) fn probe() -> CalcKeyProbe {
        let (keyboards, hid_calculator_key) = scan_hid();
        let exe = std::env::current_exe()
            .ok()
            .map(|p| p.to_string_lossy().into_owned());
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let read_appkey = |root: &RegKey| -> Option<String> {
            let key = root.open_subkey(KEY).ok()?;
            read(&key, "ShellExecute")
                .ok()
                .flatten()
                .or_else(|| read(&key, "Association").ok().flatten())
        };
        let existing_mapping = read_appkey(&hkcu).or_else(|| read_appkey(&hklm));
        let assigned_to_us = exe
            .as_deref()
            .zip(existing_mapping.as_deref())
            .is_some_and(|(e, cur)| same_path(cur, e));
        let can_restore = hkcu
            .open_subkey(OWNER)
            .ok()
            .and_then(|owner| read(&owner, "CalculatorKeyOwned").ok().flatten())
            .zip(exe.as_deref())
            .is_some_and(|(owned, e)| same_path(&owned, e))
            && assigned_to_us;
        CalcKeyProbe {
            hid_calculator_key,
            keyboards,
            existing_mapping,
            assigned_to_us,
            can_restore,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn assignment_restores_previous_and_respects_later_changes() {
            let root = RegKey::predef(HKEY_CURRENT_USER);
            let name = format!(r"Software\calculator-rs-test-{}", std::process::id());
            let (sandbox, _) = root.create_subkey(&name).unwrap();
            let (key, _) = sandbox.create_subkey("key").unwrap();
            key.set_value("ShellExecute", &"old.exe").unwrap();
            change(&sandbox, "key", "owner", "new.exe", true).unwrap();
            assert_eq!(
                read(&key, "ShellExecute").unwrap().as_deref(),
                Some("new.exe")
            );
            change(&sandbox, "key", "owner", "new.exe", false).unwrap();
            assert_eq!(
                read(&key, "ShellExecute").unwrap().as_deref(),
                Some("old.exe")
            );
            key.delete_value("ShellExecute").unwrap();
            change(&sandbox, "key", "owner", "new.exe", true).unwrap();
            change(&sandbox, "key", "owner", "new.exe", false).unwrap();
            assert!(read(&key, "ShellExecute").unwrap().is_none());
            change(&sandbox, "key", "owner", "new.exe", true).unwrap();
            key.set_value("ShellExecute", &"other.exe").unwrap();
            assert!(change(&sandbox, "key", "owner", "new.exe", false).is_err());
            assert_eq!(
                read(&key, "ShellExecute").unwrap().as_deref(),
                Some("other.exe")
            );
            key.delete_value("ShellExecute").unwrap();
            key.set_value("Association", &"calc.exe").unwrap();
            change(&sandbox, "key", "owner2", "new.exe", true).unwrap();
            assert!(read(&key, "Association").unwrap().is_none());
            change(&sandbox, "key", "owner2", "new.exe", false).unwrap();
            assert_eq!(
                read(&key, "Association").unwrap().as_deref(),
                Some("calc.exe")
            );
            drop(key);
            drop(sandbox);
            root.delete_subkey_all(&name).unwrap();
        }

        #[test]
        fn hardware_and_registry_probe_completes() {
            let result = probe();
            assert!(!result.assigned_to_us || result.existing_mapping.is_some());
        }
    }
}

#[cfg(windows)]
pub(super) use platform::{probe, set};

#[cfg(not(windows))]
pub(super) fn probe() -> CalcKeyProbe {
    CalcKeyProbe::default()
}

#[cfg(not(windows))]
pub(super) fn set(_: bool) -> Result<(), String> {
    Err("Calculator-key assignment is available on Windows.".into())
}
