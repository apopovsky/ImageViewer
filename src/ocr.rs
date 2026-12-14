use image::DynamicImage;

#[cfg(windows)]
pub fn recognize_text(img: &DynamicImage) -> Result<String, String> {
    use image::imageops::FilterType;
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Security::Cryptography::CryptographicBuffer;

    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .or_else(|_| {
            let langs = OcrEngine::AvailableRecognizerLanguages()?;
            if langs.Size()? > 0 {
                let first = langs.GetAt(0)?;
                OcrEngine::TryCreateFromLanguage(&first)
            } else {
                Err(windows::core::Error::from_win32())
            }
        })
        .map_err(|e| format!("Windows OCR engine unavailable: {e}"))?;

    let max_dim = OcrEngine::MaxImageDimension().unwrap_or(4096).max(512);
    let rgba_owned = if img.width() > max_dim || img.height() > max_dim {
        img.resize(max_dim, max_dim, FilterType::Triangle).to_rgba8()
    } else {
        img.to_rgba8()
    };

    let (w, h) = rgba_owned.dimensions();
    if w == 0 || h == 0 {
        return Ok(String::new());
    }

    // Convert RGBA8 to BGRA8 for Windows SoftwareBitmap
    let raw = rgba_owned.as_raw();
    let mut bgra = Vec::with_capacity(raw.len());
    for px in raw.chunks_exact(4) {
        bgra.push(px[2]);
        bgra.push(px[1]);
        bgra.push(px[0]);
        bgra.push(px[3]);
    }

    let ibuf = CryptographicBuffer::CreateFromByteArray(&bgra)
        .map_err(|e| format!("Failed to create OCR buffer: {e}"))?;
    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
        &ibuf,
        BitmapPixelFormat::Bgra8,
        w as i32,
        h as i32,
    )
    .map_err(|e| format!("Failed to create OCR bitmap: {e}"))?;

    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("Failed to start OCR: {e}"))?
        .get()
        .map_err(|e| format!("OCR recognition failed: {e}"))?;

    let lines = result
        .Lines()
        .map_err(|e| format!("Failed to read OCR lines: {e}"))?;
    let count = lines.Size().unwrap_or(0);
    let mut out_lines = Vec::with_capacity(count as usize);
    for i in 0..count {
        if let Ok(line) = lines.GetAt(i) {
            if let Ok(txt) = line.Text() {
                let s = txt.to_string();
                if !s.trim().is_empty() {
                    out_lines.push(s);
                }
            }
        }
    }

    Ok(out_lines.join("\n"))
}

#[cfg(not(windows))]
pub fn recognize_text(_img: &DynamicImage) -> Result<String, String> {
    Err("Native OCR is only supported on Windows".to_string())
}
