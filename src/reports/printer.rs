use std::path::Path;
use typst::layout::PagedDocument;

/// Compiles a PagedDocument to PDF bytes.
pub fn document_to_pdf(doc: &PagedDocument) -> Result<Vec<u8>, String> {
    typst_pdf::pdf(doc, &typst_pdf::PdfOptions::default())
        .map_err(|errs| format!("PDF export failed: {:?}", errs))
}

/// Renders the first page (or specified 0-based page index) of a compiled Typst document to PNG bytes
/// for crisp live in-app preview inside Iced.
pub fn render_page_png(doc: &PagedDocument, page_index: usize, ppi: f32) -> Result<Vec<u8>, String> {
    let page = doc
        .pages
        .get(page_index)
        .ok_or_else(|| format!("Page {page_index} does not exist"))?;
    let pixmap = typst_render::render(page, ppi / 72.0);
    pixmap
        .encode_png()
        .map_err(|e| format!("PNG encode error: {e}"))
}

/// Saves PDF bytes to disk.
pub fn save_pdf<P: AsRef<Path>>(path: P, pdf_bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(path, pdf_bytes).map_err(|e| e.to_string())
}

/// Opens or sends a PDF to the OS print handler.
/// On Windows (including Windows 7 32-bit), uses `ShellExecuteW` with `"print"` (or `"open"` if `open_only`).
pub fn dispatch_pdf_to_os<P: AsRef<Path>>(path: P, print_directly: bool) -> Result<(), String> {
    let path_ref = path.as_ref();
    #[cfg(target_os = "windows")]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let verb_str = if print_directly { "print" } else { "open" };
        let verb: Vec<u16> = OsStr::new(verb_str).encode_wide().chain(Some(0)).collect();
        let file: Vec<u16> = path_ref.as_os_str().encode_wide().chain(Some(0)).collect();
        let res = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if (res as isize) <= 32 {
            // Fallback to open if default PDF viewer doesn't register a print verb
            if print_directly {
                return dispatch_pdf_to_os(path_ref, false);
            }
            return Err("Could not open PDF viewer on Windows".into());
        }
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let cmd = if print_directly { "lp" } else { "xdg-open" };
        let _ = std::process::Command::new(cmd).arg(path_ref).spawn();
        Ok(())
    }
}
