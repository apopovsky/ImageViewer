use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use crossbeam_channel::Sender;
use image::imageops::FilterType;
use image::{DynamicImage, GrayImage, Luma, Rgba, RgbaImage};

use crate::media::decoder::new_hidden_command;

const ORT_VERSION: &str = "1.20.1";
const ORT_ZIP_URL: &str =
    "https://github.com/microsoft/onnxruntime/releases/download/v1.20.1/onnxruntime-win-x64-1.20.1.zip";
const RMBG_MODEL_URL: &str =
    "https://huggingface.co/briaai/RMBG-1.4/resolve/main/onnx/model_quantized.onnx";
const RMBG_MODEL_FILE: &str = "rmbg-1.4-quantized.onnx";
const ORT_DLL_FILE: &str = "onnxruntime.dll";
const INPUT_SIZE: u32 = 1024;

static ORT_ENV: OnceLock<Result<ort::environment::Environment, String>> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgFillOption {
    Transparent,
    Solid([u8; 3]),
}

pub enum BgRemoveEvent {
    Status(String),
    Done(DynamicImage),
    Error(String),
}

pub fn models_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("ImageViewer").join("models")
}

pub fn is_model_installed() -> bool {
    let dir = models_dir();
    dir.join(ORT_DLL_FILE).is_file() && dir.join(RMBG_MODEL_FILE).is_file()
}

fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Could not create models dir: {e}"))?;
    }
    let tmp = dest.with_extension("download.tmp");
    let _ = fs::remove_file(&tmp);

    let out = new_hidden_command("curl.exe")
        .args(["-fSL", "--retry", "2", "--connect-timeout", "20", "-o"])
        .arg(&tmp)
        .arg(url)
        .output()
        .map_err(|e| format!("Failed to run curl.exe: {e}"))?;

    if !out.status.success() {
        let _ = fs::remove_file(&tmp);
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Download failed ({url}): {}", stderr.trim()));
    }

    let meta = fs::metadata(&tmp).map_err(|e| format!("Downloaded file missing: {e}"))?;
    if meta.len() < 1024 * 100 {
        let _ = fs::remove_file(&tmp);
        return Err("Downloaded file is unexpectedly small or corrupted".to_string());
    }

    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&tmp, dest).map_err(|e| format!("Could not finalize downloaded file: {e}"))?;
    Ok(())
}

fn ensure_onnx_runtime(dir: &Path, tx: &Sender<BgRemoveEvent>) -> Result<PathBuf, String> {
    let dll_path = dir.join(ORT_DLL_FILE);
    if dll_path.is_file() {
        return Ok(dll_path);
    }

    let _ = tx.send(BgRemoveEvent::Status(
        "Downloading ONNX Runtime (~62 MB, first time only)...".to_string(),
    ));
    let zip_path = dir.join("onnxruntime.zip");
    download_file(ORT_ZIP_URL, &zip_path)?;

    let _ = tx.send(BgRemoveEvent::Status(
        "Extracting ONNX Runtime...".to_string(),
    ));
    let entry_inside = format!("onnxruntime-win-x64-{ORT_VERSION}/lib/{ORT_DLL_FILE}");
    let out = new_hidden_command("tar.exe")
        .args(["-xf"])
        .arg(&zip_path)
        .args(["-C"])
        .arg(dir)
        .arg(&entry_inside)
        .output()
        .map_err(|e| format!("Failed to run tar.exe: {e}"))?;

    let _ = fs::remove_file(&zip_path);
    if !out.status.success() {
        return Err(format!(
            "Could not extract onnxruntime.dll: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    let extracted = dir
        .join(format!("onnxruntime-win-x64-{ORT_VERSION}"))
        .join("lib")
        .join(ORT_DLL_FILE);
    if !extracted.is_file() {
        return Err("onnxruntime.dll was not found inside archive".to_string());
    }
    fs::rename(&extracted, &dll_path)
        .map_err(|e| format!("Failed to move onnxruntime.dll: {e}"))?;
    let _ = fs::remove_dir_all(dir.join(format!("onnxruntime-win-x64-{ORT_VERSION}")));
    Ok(dll_path)
}

fn ensure_rmbg_model(dir: &Path, tx: &Sender<BgRemoveEvent>) -> Result<PathBuf, String> {
    let model_path = dir.join(RMBG_MODEL_FILE);
    if model_path.is_file() {
        return Ok(model_path);
    }

    let _ = tx.send(BgRemoveEvent::Status(
        "Downloading RMBG-1.4 AI model (~42 MB, first time only)...".to_string(),
    ));
    download_file(RMBG_MODEL_URL, &model_path)?;
    Ok(model_path)
}

fn init_ort_env(dll_path: &Path) -> Result<ort::environment::Environment, String> {
    ORT_ENV
        .get_or_init(|| {
            ort::init_from(dll_path)
                .map_err(|e| format!("Failed to load ONNX Runtime DLL: {e}"))?
                .build()
                .map_err(|e| format!("Failed to initialize ONNX Runtime environment: {e}"))
        })
        .clone()
}

pub fn remove_background_async(
    img: Arc<DynamicImage>,
    fill: BgFillOption,
    tx: Sender<BgRemoveEvent>,
) {
    std::thread::spawn(move || {
        match run_remove_background(&img, fill, &tx) {
            Ok(out) => {
                let _ = tx.send(BgRemoveEvent::Done(out));
            }
            Err(e) => {
                let _ = tx.send(BgRemoveEvent::Error(e));
            }
        }
    });
}

fn run_remove_background(
    img: &DynamicImage,
    fill: BgFillOption,
    tx: &Sender<BgRemoveEvent>,
) -> Result<DynamicImage, String> {
    let dir = models_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create models directory: {e}"))?;

    let dll_path = ensure_onnx_runtime(&dir, tx)?;
    let model_path = ensure_rmbg_model(&dir, tx)?;

    let _ = tx.send(BgRemoveEvent::Status(
        "Removing background with AI...".to_string(),
    ));
    let env = init_ort_env(&dll_path)?;

    let mut session = ort::session::Session::builder(&env)
        .map_err(|e| format!("ONNX session builder error: {e}"))?
        .with_intra_threads(4)
        .map_err(|e| format!("ONNX threads error: {e}"))?
        .commit_from_file(&model_path)
        .map_err(|e| format!("Could not load RMBG-1.4 model: {e}"))?;

    let orig_rgba = img.to_rgba8();
    let (orig_w, orig_h) = orig_rgba.dimensions();

    // Preprocess to 1024x1024 RGB NCHW normalized by mean=0.5, std=1.0
    let resized = img
        .resize_exact(INPUT_SIZE, INPUT_SIZE, FilterType::Triangle)
        .to_rgb8();
    let plane = (INPUT_SIZE * INPUT_SIZE) as usize;
    let mut input_vec = vec![0.0_f32; 3 * plane];
    for y in 0..INPUT_SIZE as usize {
        for x in 0..INPUT_SIZE as usize {
            let p = resized.get_pixel(x as u32, y as u32);
            let idx = y * (INPUT_SIZE as usize) + x;
            input_vec[idx] = (p[0] as f32 / 255.0) - 0.5;
            input_vec[plane + idx] = (p[1] as f32 / 255.0) - 0.5;
            input_vec[2 * plane + idx] = (p[2] as f32 / 255.0) - 0.5;
        }
    }

    let input_tensor = ort::value::Tensor::from_array((
        [1usize, 3, INPUT_SIZE as usize, INPUT_SIZE as usize],
        input_vec,
    ))
    .map_err(|e| format!("ONNX tensor error: {e}"))?;

    let outputs = session
        .run(ort::inputs![input_tensor])
        .map_err(|e| format!("ONNX inference failed: {e}"))?;

    let (_shape, mask_slice) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| format!("Failed to read mask output: {e}"))?;

    let expected_len = (INPUT_SIZE * INPUT_SIZE) as usize;
    if mask_slice.len() < expected_len {
        return Err("Unexpected mask dimensions from model".to_string());
    }
    let slice = &mask_slice[..expected_len];

    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for &v in slice {
        if v < min_v {
            min_v = v;
        }
        if v > max_v {
            max_v = v;
        }
    }
    let span = (max_v - min_v).max(1e-6);

    let mut mask_small = GrayImage::new(INPUT_SIZE, INPUT_SIZE);
    for (idx, &v) in slice.iter().enumerate() {
        let norm = ((v - min_v) / span).clamp(0.0, 1.0);
        let x = (idx as u32) % INPUT_SIZE;
        let y = (idx as u32) / INPUT_SIZE;
        mask_small.put_pixel(x, y, Luma([(norm * 255.0).round() as u8]));
    }

    let mask_full =
        image::imageops::resize(&mask_small, orig_w, orig_h, FilterType::Triangle);

    let mut out = RgbaImage::new(orig_w, orig_h);
    for y in 0..orig_h {
        for x in 0..orig_w {
            let sp = orig_rgba.get_pixel(x, y);
            let m = mask_full.get_pixel(x, y)[0] as f32 / 255.0;
            let eff_a = (sp[3] as f32 / 255.0) * m;
            match fill {
                BgFillOption::Transparent => {
                    let a_u8 = (eff_a * 255.0).round().clamp(0.0, 255.0) as u8;
                    if a_u8 == 0 {
                        out.put_pixel(x, y, Rgba([0, 0, 0, 0]));
                    } else {
                        out.put_pixel(x, y, Rgba([sp[0], sp[1], sp[2], a_u8]));
                    }
                }
                BgFillOption::Solid([br, bg, bb]) => {
                    let inv = 1.0 - eff_a;
                    let r = (sp[0] as f32 * eff_a + br as f32 * inv).round().clamp(0.0, 255.0) as u8;
                    let g = (sp[1] as f32 * eff_a + bg as f32 * inv).round().clamp(0.0, 255.0) as u8;
                    let b = (sp[2] as f32 * eff_a + bb as f32 * inv).round().clamp(0.0, 255.0) as u8;
                    out.put_pixel(x, y, Rgba([r, g, b, 255]));
                }
            }
        }
    }

    Ok(DynamicImage::ImageRgba8(out))
}
