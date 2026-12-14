use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::process::Command;
use std::sync::{Arc, Mutex};

use crossbeam_channel::{unbounded, Receiver, Sender};
use eframe::egui::{self, ColorImage, TextureHandle};
use image::{Rgba, RgbaImage};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapStyle {
    Dark,
    Osm,
}

impl MapStyle {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Osm,
            Self::Osm => Self::Dark,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Osm => "OSM",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MapKey {
    /// Latitude rounded to 1e-4 deg (~11m) for stable caching
    pub lat_e4: i32,
    /// Longitude rounded to 1e-4 deg
    pub lon_e4: i32,
    pub zoom: u8,
    pub style: MapStyle,
}

impl MapKey {
    pub fn new(lat: f64, lon: f64, zoom: u8, style: MapStyle) -> Self {
        Self {
            lat_e4: (lat * 10_000.0).round() as i32,
            lon_e4: (lon * 10_000.0).round() as i32,
            zoom: zoom.clamp(3, 17),
            style,
        }
    }
}

pub enum MapState {
    Loading,
    Ready(TextureHandle),
    Failed(String),
}

struct MapResult {
    key: MapKey,
    outcome: Result<ColorImage, String>,
}

type TileKey = (u8, i64, i64);

pub struct GpsMapCache {
    textures: HashMap<MapKey, MapState>,
    in_flight: HashSet<MapKey>,
    raw_tiles: Arc<Mutex<HashMap<TileKey, Arc<RgbaImage>>>>,
    tx: Sender<MapResult>,
    rx: Receiver<MapResult>,
    pub zoom: u8,
    pub style: MapStyle,
}

impl Default for GpsMapCache {
    fn default() -> Self {
        Self::new()
    }
}

impl GpsMapCache {
    pub fn new() -> Self {
        let (tx, rx) = unbounded();
        Self {
            textures: HashMap::new(),
            in_flight: HashSet::new(),
            raw_tiles: Arc::new(Mutex::new(HashMap::new())),
            tx,
            rx,
            zoom: 14,
            style: MapStyle::Dark,
        }
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        let mut received = false;
        while let Ok(res) = self.rx.try_recv() {
            self.in_flight.remove(&res.key);
            match res.outcome {
                Ok(img) => {
                    let tex_name = format!(
                        "gps_map_{}_{}_{}_{:?}",
                        res.key.lat_e4, res.key.lon_e4, res.key.zoom, res.key.style
                    );
                    let handle = ctx.load_texture(tex_name, img, egui::TextureOptions::LINEAR);
                    self.textures.insert(res.key, MapState::Ready(handle));
                }
                Err(err) => {
                    self.textures.insert(res.key, MapState::Failed(err));
                }
            }
            received = true;
        }
        if received {
            ctx.request_repaint();
        }
    }

    pub fn get_or_request(&mut self, lat: f64, lon: f64, ctx: &egui::Context) -> &MapState {
        let key = MapKey::new(lat, lon, self.zoom, self.style);
        if !self.textures.contains_key(&key) && !self.in_flight.contains(&key) {
            self.in_flight.insert(key);
            self.textures.insert(key, MapState::Loading);

            let tx = self.tx.clone();
            let raw_tiles = Arc::clone(&self.raw_tiles);
            let ctx_clone = ctx.clone();

            std::thread::spawn(move || {
                let outcome = build_map_image(lat, lon, key.zoom, key.style, &raw_tiles);
                let _ = tx.send(MapResult { key, outcome });
                ctx_clone.request_repaint();
            });
        }
        self.textures.get(&key).unwrap()
    }

    pub fn retry(&mut self, lat: f64, lon: f64) {
        let key = MapKey::new(lat, lon, self.zoom, self.style);
        self.textures.remove(&key);
        self.in_flight.remove(&key);
    }
}

fn lat_lon_to_tile_xy(lat: f64, lon: f64, zoom: u8) -> (f64, f64) {
    let lat_clamped = lat.clamp(-85.05112878, 85.05112878);
    let n = (1u64 << zoom) as f64;
    let x = (lon + 180.0) / 360.0 * n;
    let lat_rad = lat_clamped.to_radians();
    let y = (1.0 - (lat_rad.tan() + 1.0 / lat_rad.cos()).ln() / PI) * 0.5 * n;
    (x, y)
}

fn fetch_tile_bytes(z: u8, x: i64, y: i64) -> Result<Vec<u8>, String> {
    let url = format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png");
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-fsSL",
        "--max-time",
        "8",
        "-A",
        "ImageViewer/0.1 (Windows Desktop Photo Viewer; +https://github.com/apopovsky/ImageViewer)",
        &url,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    match cmd.output() {
        Ok(out) if out.status.success() && !out.stdout.is_empty() => Ok(out.stdout),
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if stderr.is_empty() {
                format!("HTTP error ({})", out.status)
            } else {
                stderr
            })
        }
        Err(e) => Err(e.to_string()),
    }
}

/// Convert a light OpenStreetMap RGB pixel into a clean darkroom-style map pixel
/// (equivalent to CSS `invert(93%) hue-rotate(180deg) brightness(92%) contrast(92%)`).
fn to_dark_map_pixel(px: Rgba<u8>) -> Rgba<u8> {
    let r = (255 - px[0]) as f32 / 255.0;
    let g = (255 - px[1]) as f32 / 255.0;
    let b = (255 - px[2]) as f32 / 255.0;

    // 180-degree hue rotation in RGB space (preserves luminance, keeps water blue & parks green)
    let nr = (-0.574 * r + 1.430 * g + 0.144 * b).clamp(0.0, 1.0);
    let ng = (0.426 * r + 0.430 * g + 0.144 * b).clamp(0.0, 1.0);
    let nb = (0.426 * r + 1.430 * g - 0.856 * b).clamp(0.0, 1.0);

    // Subtle darkroom toning so it blends seamlessly with Studio Pro #1B1B20 / #222228
    let tone = |v: f32| -> u8 { (((v - 0.5) * 0.90 + 0.46).clamp(0.0, 1.0) * 255.0) as u8 };
    Rgba([tone(nr), tone(ng), tone(nb), px[3]])
}

fn get_or_fetch_tile(
    z: u8,
    x: i64,
    y: i64,
    cache: &Arc<Mutex<HashMap<TileKey, Arc<RgbaImage>>>>,
) -> Result<Arc<RgbaImage>, String> {
    let n = 1i64 << z;
    let wrapped_x = x.rem_euclid(n);
    let clamped_y = y.clamp(0, n - 1);
    let tk = (z, wrapped_x, clamped_y);

    if let Ok(guard) = cache.lock() {
        if let Some(img) = guard.get(&tk) {
            return Ok(Arc::clone(img));
        }
    }

    let bytes = fetch_tile_bytes(z, wrapped_x, clamped_y)?;
    let decoded = image::load_from_memory(&bytes)
        .map_err(|e| format!("Decode error: {e}"))?
        .to_rgba8();
    let arc = Arc::new(decoded);

    if let Ok(mut guard) = cache.lock() {
        if guard.len() > 96 {
            guard.clear();
        }
        guard.insert(tk, Arc::clone(&arc));
    }
    Ok(arc)
}

fn build_map_image(
    lat: f64,
    lon: f64,
    zoom: u8,
    style: MapStyle,
    tile_cache: &Arc<Mutex<HashMap<TileKey, Arc<RgbaImage>>>>,
) -> Result<ColorImage, String> {
    const OUT_W: u32 = 340;
    const OUT_H: u32 = 190;
    const TILE_SIZE: i64 = 256;

    let (fx, fy) = lat_lon_to_tile_xy(lat, lon, zoom);
    let center_px_x = (fx * TILE_SIZE as f64).round() as i64;
    let center_px_y = (fy * TILE_SIZE as f64).round() as i64;

    let top_left_px_x = center_px_x - (OUT_W as i64 / 2);
    let top_left_px_y = center_px_y - (OUT_H as i64 / 2);

    let min_tx = top_left_px_x.div_euclid(TILE_SIZE);
    let max_tx = (top_left_px_x + OUT_W as i64 - 1).div_euclid(TILE_SIZE);
    let min_ty = top_left_px_y.div_euclid(TILE_SIZE);
    let max_ty = (top_left_px_y + OUT_H as i64 - 1).div_euclid(TILE_SIZE);

    let mut canvas = RgbaImage::from_pixel(OUT_W, OUT_H, Rgba([22, 22, 26, 255]));
    let mut any_ok = false;
    let mut last_err = String::new();

    for ty in min_ty..=max_ty {
        for tx in min_tx..=max_tx {
            match get_or_fetch_tile(zoom, tx, ty, tile_cache) {
                Ok(tile) => {
                    any_ok = true;
                    let tile_origin_x = tx * TILE_SIZE - top_left_px_x;
                    let tile_origin_y = ty * TILE_SIZE - top_left_px_y;

                    let tw = tile.width() as i64;
                    let th = tile.height() as i64;

                    let dst_x0 = tile_origin_x.max(0);
                    let dst_y0 = tile_origin_y.max(0);
                    let dst_x1 = (tile_origin_x + tw).min(OUT_W as i64);
                    let dst_y1 = (tile_origin_y + th).min(OUT_H as i64);

                    for dy in dst_y0..dst_y1 {
                        let sy = (dy - tile_origin_y) as u32;
                        for dx in dst_x0..dst_x1 {
                            let sx = (dx - tile_origin_x) as u32;
                            let px = *tile.get_pixel(sx, sy);
                            let out_px = match style {
                                MapStyle::Dark => to_dark_map_pixel(px),
                                MapStyle::Osm => px,
                            };
                            canvas.put_pixel(dx as u32, dy as u32, out_px);
                        }
                    }
                }
                Err(e) => {
                    last_err = e;
                }
            }
        }
    }

    if !any_ok {
        return Err(if last_err.is_empty() {
            "Failed to load map tiles".to_string()
        } else {
            last_err
        });
    }

    Ok(ColorImage::from_rgba_unmultiplied(
        [OUT_W as usize, OUT_H as usize],
        canvas.as_raw(),
    ))
}
