use std::io::Cursor;

pub fn process_mpc_snapshot(raw_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let img = image::load_from_memory(raw_bytes)
        .map_err(|e| format!("Failed to decode MPC snapshot image: {}", e))?;

    // DirectShow inverts the image vertically (bottom-up DIB)
    let flipped = img.flipv();

    let mut jpeg_bytes = Vec::new();
    let mut cursor = Cursor::new(&mut jpeg_bytes);
    flipped
        .write_to(&mut cursor, image::ImageFormat::Jpeg)
        .map_err(|e| format!("Failed to encode flipped snapshot to JPEG: {}", e))?;

    // Copy to clipboard if possible
    let rgba = flipped.to_rgba8();
    let (width, height) = (rgba.width() as usize, rgba.height() as usize);
    let image_data = arboard::ImageData {
        width,
        height,
        bytes: std::borrow::Cow::Borrowed(&rgba),
    };

    if let Ok(mut clipboard) = arboard::Clipboard::new() {
        let _ = clipboard.set_image(image_data);
    }

    Ok(jpeg_bytes)
}

