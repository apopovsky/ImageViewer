use image::{Rgba, RgbaImage};

pub const EMOJI_PALETTE: &[&str] = &[
    "😀", "😂", "😍", "😎", "🤩", "🥳", "🤔", "😱",
    "👍", "👎", "👏", "🙌", "🔥", "⭐", "❤️", "💯",
    "✅", "❌", "⚠️", "❗", "💡", "🎯", "🚀", "🎉",
    "📌", "📍", "📷", "🎬", "👀", "💬", "➡️", "⬆️",
];

/// Alpha-blend `src` over `dst` at `(dst_x, dst_y)` (can be negative / partially out of bounds).
pub fn composite_rgba(dst: &mut RgbaImage, src: &RgbaImage, dst_x: i32, dst_y: i32) {
    let (dw, dh) = dst.dimensions();
    let (sw, sh) = src.dimensions();
    for sy in 0..sh {
        let ty = dst_y + sy as i32;
        if ty < 0 || ty >= dh as i32 {
            continue;
        }
        for sx in 0..sw {
            let tx = dst_x + sx as i32;
            if tx < 0 || tx >= dw as i32 {
                continue;
            }
            let sp = src.get_pixel(sx, sy);
            let sa = sp[3] as f32 / 255.0;
            if sa <= 0.0 {
                continue;
            }
            let dp = dst.get_pixel(tx as u32, ty as u32);
            let da = dp[3] as f32 / 255.0;
            let out_a = sa + da * (1.0 - sa);
            if out_a <= 0.0 {
                continue;
            }
            let r = ((sp[0] as f32 * sa + dp[0] as f32 * da * (1.0 - sa)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8;
            let g = ((sp[1] as f32 * sa + dp[1] as f32 * da * (1.0 - sa)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8;
            let b = ((sp[2] as f32 * sa + dp[2] as f32 * da * (1.0 - sa)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8;
            let a = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
            dst.put_pixel(tx as u32, ty as u32, Rgba([r, g, b, a]));
        }
    }
}

/// Renders text or full-color Windows emojis onto a tight transparent RGBA bitmap using Direct2D + DirectWrite.
#[cfg(windows)]
pub fn render_text_bitmap(
    text: &str,
    font_size_px: f32,
    color: [u8; 4],
    is_emoji: bool,
) -> Result<RgbaImage, String> {
    use windows::core::{PCWSTR, HSTRING};
    use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_POINT_2F};
    use windows::Win32::Graphics::Direct2D::{
        D2D1CreateFactory, ID2D1Factory, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
        D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_RENDER_TARGET_PROPERTIES,
    };
    use windows::Win32::Graphics::DirectWrite::{
        DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL,
        DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL,
        DWRITE_TEXT_METRICS,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
        WICBitmapCacheOnLoad, WICRect,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };

    if text.trim().is_empty() {
        return Err("Empty text".to_string());
    }

    let font_size = font_size_px.clamp(10.0, 512.0);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let wic_factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("WIC factory error: {e}"))?;

        let d2d_factory: ID2D1Factory =
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                .map_err(|e| format!("D2D1 factory error: {e}"))?;

        let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
            .map_err(|e| format!("DirectWrite factory error: {e}"))?;

        let family = if is_emoji {
            HSTRING::from("Segoe UI Emoji")
        } else {
            HSTRING::from("Segoe UI")
        };
        let locale = HSTRING::from("en-us");
        let weight = if is_emoji {
            DWRITE_FONT_WEIGHT_NORMAL
        } else {
            DWRITE_FONT_WEIGHT_BOLD
        };

        let text_format = dwrite_factory
            .CreateTextFormat(
                PCWSTR(family.as_ptr()),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                font_size,
                PCWSTR(locale.as_ptr()),
            )
            .map_err(|e| format!("CreateTextFormat error: {e}"))?;

        let wide_text: Vec<u16> = text.encode_utf16().collect();
        let layout = dwrite_factory
            .CreateTextLayout(&wide_text, &text_format, 4096.0, 2048.0)
            .map_err(|e| format!("CreateTextLayout error: {e}"))?;

        let mut metrics = DWRITE_TEXT_METRICS::default();
        layout
            .GetMetrics(&mut metrics)
            .map_err(|e| format!("GetMetrics error: {e}"))?;

        let pad = (font_size * 0.18).ceil().max(4.0);
        let bmp_w = ((metrics.widthIncludingTrailingWhitespace.ceil() + pad * 2.0) as u32).clamp(8, 4096);
        let bmp_h = ((metrics.height.ceil() + pad * 2.0) as u32).clamp(8, 2048);

        let wic_bitmap = wic_factory
            .CreateBitmap(bmp_w, bmp_h, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)
            .map_err(|e| format!("CreateBitmap error: {e}"))?;

        let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            ..Default::default()
        };

        let render_target = d2d_factory
            .CreateWicBitmapRenderTarget(&wic_bitmap, &rt_props)
            .map_err(|e| format!("CreateWicBitmapRenderTarget error: {e}"))?;

        let brush_color = D2D1_COLOR_F {
            r: color[0] as f32 / 255.0,
            g: color[1] as f32 / 255.0,
            b: color[2] as f32 / 255.0,
            a: color[3] as f32 / 255.0,
        };
        let brush = render_target
            .CreateSolidColorBrush(&brush_color, None)
            .map_err(|e| format!("CreateSolidColorBrush error: {e}"))?;

        render_target.BeginDraw();
        render_target.Clear(Some(&D2D1_COLOR_F {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        }));
        render_target.DrawTextLayout(
            D2D_POINT_2F { x: pad, y: pad },
            &layout,
            &brush,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
        );
        render_target
            .EndDraw(None, None)
            .map_err(|e| format!("EndDraw error: {e}"))?;

        let stride = bmp_w * 4;
        let mut pbgra = vec![0u8; (stride * bmp_h) as usize];
        let rc = WICRect {
            X: 0,
            Y: 0,
            Width: bmp_w as i32,
            Height: bmp_h as i32,
        };
        wic_bitmap
            .CopyPixels(&rc, stride, &mut pbgra)
            .map_err(|e| format!("CopyPixels error: {e}"))?;

        // Convert premultiplied BGRA to straight RGBA
        let mut rgba = Vec::with_capacity(pbgra.len());
        for px in pbgra.chunks_exact(4) {
            let a = px[3];
            if a == 0 {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            } else if a == 255 {
                rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
            } else {
                let af = a as f32 / 255.0;
                let r = ((px[2] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                let g = ((px[1] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                let b = ((px[0] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                rgba.extend_from_slice(&[r, g, b, a]);
            }
        }

        RgbaImage::from_raw(bmp_w, bmp_h, rgba)
            .ok_or_else(|| "Failed to build rendered text image".to_string())
    }
}

#[cfg(not(windows))]
pub fn render_text_bitmap(
    _text: &str,
    _font_size_px: f32,
    _color: [u8; 4],
    _is_emoji: bool,
) -> Result<RgbaImage, String> {
    Err("Text rendering requires Windows Direct2D".to_string())
}
