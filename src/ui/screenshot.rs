use super::app::Calc;
use gpui::{Context, Window};

impl Calc {
    pub fn capture_screenshot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = self.screenshot.take() {
            if let Err(error) = save(window, &path) {
                eprintln!("Could not save screenshot: {error}");
                crate::SCREENSHOT_FAILED.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            cx.quit();
        }
    }
}

#[cfg(not(windows))]
fn save(_: &Window, _: &std::path::Path) -> Result<(), String> {
    Err("Screenshot export is available on Windows.".into())
}

#[cfg(windows)]
fn save(window: &Window, path: &std::path::Path) -> Result<(), String> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::{
        Foundation::RECT,
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
            DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDC, ReleaseDC, SRCCOPY,
            SelectObject,
        },
        Storage::Xps::PrintWindow,
        UI::WindowsAndMessaging::GetClientRect,
    };

    let handle = HasWindowHandle::window_handle(window).map_err(|e| e.to_string())?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return Err("Missing Win32 window handle.".into());
    };
    let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;

    let mut rect = RECT::default();
    // SAFETY: `hwnd` is a valid live Win32 HWND and `rect` is writable stack storage.
    let rect_ok = unsafe { GetClientRect(hwnd, &raw mut rect) };
    if rect_ok == 0 || rect.right <= 0 || rect.bottom <= 0 {
        return Err("Could not read the window size.".into());
    }
    let (width, height) = (rect.right, rect.bottom);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(std::mem::size_of::<BITMAPINFOHEADER>()).unwrap_or(0),
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };

    // SAFETY: Passing null creates a memory DC compatible with the current screen.
    let dc = unsafe { CreateCompatibleDC(std::ptr::null_mut()) };
    if dc.is_null() {
        return Err("Could not create a screenshot context.".into());
    }
    let mut data = std::ptr::null_mut();
    // SAFETY: `dc`, `info`, and `&raw mut data` are valid pointers; DIB lives until `DeleteObject`.
    let bitmap = unsafe {
        CreateDIBSection(
            dc,
            &raw const info,
            DIB_RGB_COLORS,
            &raw mut data,
            std::ptr::null_mut(),
            0,
        )
    };
    if bitmap.is_null() || data.is_null() {
        if !bitmap.is_null() {
            // SAFETY: `bitmap` is a valid GDI handle owned by this scope.
            unsafe { DeleteObject(bitmap) };
        }
        // SAFETY: `dc` is a valid memory DC owned by this scope.
        unsafe { DeleteDC(dc) };
        return Err("Could not allocate a screenshot bitmap.".into());
    }

    // SAFETY: `dc` and `bitmap` are both valid; `previous` is restored before deleting `dc`.
    let previous = unsafe { SelectObject(dc, bitmap) };
    // PW_CLIENTONLY | PW_RENDERFULLCONTENT includes DirectComposition.
    // SAFETY: `hwnd` and `dc` are valid handles.
    let mut captured = unsafe { PrintWindow(hwnd, dc, 3) } != 0;
    let pixel_count = usize::try_from(width)
        .ok()
        .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
        .unwrap_or(0);
    // SAFETY: GDI flushes writes to the `width * height * 4` byte DIB buffer before reading.
    unsafe { GdiFlush() };
    let has_content = {
        // SAFETY: `data` points to `pixel_count` BGRA pixels owned by `bitmap`.
        let slice = unsafe { std::slice::from_raw_parts(data.cast::<[u8; 4]>(), pixel_count) };
        slice.iter().any(|bgra| bgra[..3] != [0, 0, 0])
    };
    if !captured || !has_content {
        // SAFETY: `hwnd` is live and returned DC is released below.
        let source = unsafe { GetDC(hwnd) };
        if !source.is_null() {
            // SAFETY: `dc` and `source` are valid DCs of size at least `width x height`.
            captured = unsafe { BitBlt(dc, 0, 0, width, height, source, 0, 0, SRCCOPY) } != 0;
            // SAFETY: `source` was obtained from `GetDC(hwnd)`.
            unsafe { ReleaseDC(hwnd, source) };
        } else {
            captured = false;
        }
    }
    // SAFETY: Flush GDI pipeline before reading final DIB memory.
    unsafe { GdiFlush() };
    let pixels: Vec<u8> = {
        // SAFETY: `bitmap` is still selected and `data` contains `pixel_count` BGRA pixels.
        let slice = unsafe { std::slice::from_raw_parts(data.cast::<[u8; 4]>(), pixel_count) };
        let mut out = Vec::with_capacity(pixel_count * 3);
        for bgra in slice {
            out.extend_from_slice(&[bgra[2], bgra[1], bgra[0]]);
        }
        out
    };
    // SAFETY: Restores original object into `dc`.
    unsafe { SelectObject(dc, previous) };
    // SAFETY: `bitmap` is deselected and valid.
    unsafe { DeleteObject(bitmap) };
    // SAFETY: `dc` is no longer in use.
    unsafe { DeleteDC(dc) };

    if !captured || !pixels.iter().any(|&value| value != 0) {
        return Err("Windows did not return a rendered frame.".into());
    }
    let w = u32::try_from(width).map_err(|_| "Invalid screenshot width.".to_owned())?;
    let h = u32::try_from(height).map_err(|_| "Invalid screenshot height.".to_owned())?;
    image::save_buffer(path, &pixels, w, h, image::ColorType::Rgb8).map_err(|e| e.to_string())
}
