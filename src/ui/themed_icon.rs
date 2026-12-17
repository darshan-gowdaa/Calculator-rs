#[cfg(windows)]
mod windows {
    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::{os::windows::ffi::OsStrExt, path::PathBuf, ptr};
    use windows_sys::Win32::UI::{
        Shell::{SHCNE_UPDATEITEM, SHCNF_PATHW, SHChangeNotify},
        WindowsAndMessaging::{
            DestroyIcon, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_LOADFROMFILE, LoadImageW,
            SendMessageW, WM_SETICON,
        },
    };

    pub(in crate::ui) struct Icons {
        big: HICON,
        small: HICON,
    }

    impl Drop for Icons {
        fn drop(&mut self) {
            // SAFETY: Both handles were created by LoadImageW without LR_SHARED.
            unsafe {
                DestroyIcon(self.big);
            }
            // SAFETY: Both handles were created by LoadImageW without LR_SHARED.
            unsafe {
                DestroyIcon(self.small);
            }
        }
    }

    fn icon_bytes(seed: u32) -> Result<Vec<u8>, String> {
        use gpui_kit_material_color::dynamic::TonalPalette;
        use image::{
            ExtendedColorType,
            codecs::ico::{IcoEncoder, IcoFrame},
            imageops::FilterType,
        };
        let decoded = image::load_from_memory_with_format(
            include_bytes!("../../assets/icon-256.png"),
            image::ImageFormat::Png,
        )
        .map_err(|e| e.to_string())?;
        let mut tinted = if decoded.width() == 256 && decoded.height() == 256 {
            decoded.into_rgba8()
        } else {
            decoded
                .resize_exact(256, 256, FilterType::Lanczos3)
                .to_rgba8()
        };
        let palette = TonalPalette::from_argb(0xff00_0000 | seed);
        let tones: Vec<u32> = (0..=100)
            .map(|tone| palette.tone(f64::from(tone)))
            .collect();
        for pixel in tinted.pixels_mut() {
            let luminance =
                (u32::from(pixel[0]) * 54 + u32::from(pixel[1]) * 183 + u32::from(pixel[2]) * 19)
                    / 256;
            let color = tones[(luminance * 100 / 255) as usize];
            pixel[0] = (color >> 16) as u8;
            pixel[1] = (color >> 8) as u8;
            pixel[2] = color as u8;
        }
        let mut frames = Vec::with_capacity(6);
        for side in [16, 32, 48, 64, 128, 256] {
            let frame = if side == 256 {
                IcoFrame::as_png(tinted.as_raw(), side, side, ExtendedColorType::Rgba8)
            } else {
                let resized = image::imageops::resize(&tinted, side, side, FilterType::Lanczos3);
                IcoFrame::as_png(resized.as_raw(), side, side, ExtendedColorType::Rgba8)
            }
            .map_err(|e| e.to_string())?;
            frames.push(frame);
        }
        let mut output = Vec::new();
        IcoEncoder::new(&mut output)
            .encode_images(&frames)
            .map_err(|e| e.to_string())?;
        Ok(output)
    }

    fn icon_path() -> Result<PathBuf, String> {
        let dirs = directories::ProjectDirs::from("", "", "calculator-rs")
            .ok_or("Could not locate app data.")?;
        std::fs::create_dir_all(dirs.data_dir()).map_err(|e| e.to_string())?;
        Ok(dirs.data_dir().join("theme.ico"))
    }

    pub(in crate::ui) fn prepare(seed: u32) -> Result<PathBuf, String> {
        let path = icon_path()?;
        let sidecar = path.with_extension("ico.color");
        let tag = format!("{seed:06x}");
        if path.is_file()
            && std::fs::read_to_string(&sidecar)
                .ok()
                .is_some_and(|saved| saved.trim() == tag)
        {
            return Ok(path);
        }
        calculator_rs::history::write_file(&path, &icon_bytes(seed)?)?;
        let _ = calculator_rs::history::write_file(&sidecar, tag.as_bytes());
        Ok(path)
    }

    pub(in crate::ui) fn apply_file(
        window: &Window,
        path: &std::path::Path,
    ) -> Result<Icons, String> {
        let handle = HasWindowHandle::window_handle(window).map_err(|e| e.to_string())?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return Err("Missing Windows window handle.".into());
        };
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: `wide` is NUL-terminated UTF-16; the returned HICON is owned by `Icons`.
        let big = unsafe {
            LoadImageW(
                ptr::null_mut(),
                wide.as_ptr(),
                IMAGE_ICON,
                32,
                32,
                LR_LOADFROMFILE,
            )
        };
        if big.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        // SAFETY: `wide` is NUL-terminated UTF-16; the returned HICON is owned by `Icons`.
        let small = unsafe {
            LoadImageW(
                ptr::null_mut(),
                wide.as_ptr(),
                IMAGE_ICON,
                16,
                16,
                LR_LOADFROMFILE,
            )
        };
        if small.is_null() {
            // SAFETY: `big` was validly allocated above and is freed before returning Err.
            unsafe { DestroyIcon(big) };
            return Err(std::io::Error::last_os_error().to_string());
        }
        let hwnd = handle.hwnd.get() as _;
        // SAFETY: `hwnd` is a valid live window handle and `big` is a valid HICON.
        unsafe { SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big as isize) };
        // SAFETY: `hwnd` is a valid live window handle and `small` is a valid HICON.
        unsafe { SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small as isize) };
        // SAFETY: `wide` is NUL-terminated UTF-16 path passed with SHCNF_PATHW.
        unsafe {
            SHChangeNotify(
                SHCNE_UPDATEITEM as i32,
                SHCNF_PATHW,
                wide.as_ptr().cast(),
                ptr::null(),
            );
        }
        Ok(Icons { big, small })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn selected_color_changes_the_encoded_icon() {
            let green = icon_bytes(0x008877).unwrap();
            let purple = icon_bytes(0x6750a4).unwrap();
            assert_ne!(green, purple);
            assert!(image::load_from_memory_with_format(&green, image::ImageFormat::Ico).is_ok());
        }
    }
}

#[cfg(windows)]
pub(super) use windows::{Icons, apply_file, prepare};
