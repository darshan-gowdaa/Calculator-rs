use std::path::Path;

/// Pick a representative, reasonably saturated color from an image.
pub(super) fn image_seed(path: &Path) -> Result<u32, String> {
    let image = image::ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?
        .thumbnail(128, 128)
        .to_rgba8();
    let mut buckets = [0u32; 4096];
    for p in image.pixels().filter(|p| p[3] >= 128) {
        let (r, g, b) = (p[0] as usize, p[1] as usize, p[2] as usize);
        let chroma = r.max(g).max(b) - r.min(g).min(b);
        let weight = 32 + chroma as u32;
        buckets[(r >> 4) << 8 | (g >> 4) << 4 | (b >> 4)] += weight;
    }
    let (index, count) = buckets
        .iter()
        .enumerate()
        .max_by_key(|(_, count)| *count)
        .ok_or("Image has no colors")?;
    if *count == 0 {
        return Err("Image has no opaque colors".into());
    }
    Ok((((index >> 8) & 15) as u32 * 17) << 16
        | (((index >> 4) & 15) as u32 * 17) << 8
        | ((index & 15) as u32 * 17))
}

#[cfg(windows)]
pub(super) fn desktop_wallpaper() -> Result<std::path::PathBuf, String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETDESKWALLPAPER, SystemParametersInfoW,
    };
    let mut path = vec![0u16; 32768];
    // SAFETY: `path` has length 32,768 u16 elements and `SPI_GETDESKWALLPAPER` writes NUL-terminated UTF-16.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            u32::try_from(path.len()).unwrap_or(u32::MAX),
            path.as_mut_ptr().cast(),
            0,
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let len = path.iter().position(|c| *c == 0).unwrap_or(path.len());
    if len == 0 {
        return Err("No desktop wallpaper is set".into());
    }
    Ok(std::path::PathBuf::from(String::from_utf16_lossy(
        &path[..len],
    )))
}

#[cfg(windows)]
pub(super) fn choose_color(seed: u32, owner: isize) -> Option<u32> {
    use windows_sys::Win32::UI::Controls::Dialogs::{
        CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW,
    };
    let mut custom = [0u32; 16];
    let bgr = ((seed & 0xff) << 16) | (seed & 0xff00) | ((seed >> 16) & 0xff);
    let mut dialog = CHOOSECOLORW {
        lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: owner as _,
        rgbResult: bgr,
        lpCustColors: custom.as_mut_ptr(),
        Flags: CC_RGBINIT | CC_FULLOPEN,
        ..Default::default()
    };
    // SAFETY: `dialog` has `lStructSize` set and valid stack storage for `custom`.
    if unsafe { ChooseColorW(&raw mut dialog) } == 0 {
        return None;
    }
    let color = dialog.rgbResult;
    Some(((color & 0xff) << 16) | (color & 0xff00) | ((color >> 16) & 0xff))
}

#[cfg(test)]
mod tests {
    #[test]
    fn extracts_color_from_image() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("wallpaper.png");
        image::RgbaImage::from_pixel(8, 8, image::Rgba([255, 0, 0, 255]))
            .save(&path)
            .unwrap();
        assert_eq!(super::image_seed(&path).unwrap(), 0xff0000);
    }
}
