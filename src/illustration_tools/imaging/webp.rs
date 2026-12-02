//! Pack files as lossy WebP with alpha through libwebp, with the settings the original tooling
//! used through Pillow (`save(…, "WEBP", quality=85, method=6)`): colour at quality 85, alpha
//! compressed losslessly (`alpha_quality` 100), the colour of fully transparent pixels free for
//! the encoder (`exact` off). Deterministic: the same pixels give the same bytes.

use image::RgbaImage;
use libwebp_sys::{WebPConfig, WebPEncode, WebPMemoryWrite, WebPMemoryWriter, WebPMemoryWriterClear, WebPMemoryWriterInit, WebPPicture, WebPPictureFree, WebPPictureImportRGBA, WebPValidateConfig};

/// Lossy quality (Pillow's `quality=85`).
pub const WEBP_QUALITY: f32 = 85.0;
/// Encoder effort, 0 (fast) to 6 (smallest; Pillow's `method=6`).
pub const WEBP_METHOD: i32 = 6;

/// Effort of lossless files: the method (0 to 6) and how hard it tries (0 to 100). The most
/// effort: the screenshots are built into the app, and this makes them about a fifth smaller.
const LOSSLESS_METHOD: i32 = 6;
const LOSSLESS_EFFORT: f32 = 100.0;

/// A libwebp picture, freed when dropped.
struct Picture(WebPPicture);

impl Drop for Picture {
    fn drop(&mut self) {
        // SAFETY: the picture was initialised by `WebPPicture::new`; freeing an empty one is a no-op.
        unsafe { WebPPictureFree(&mut self.0) }
    }
}

/// A libwebp memory writer, its buffer freed when dropped.
struct Writer(WebPMemoryWriter);

impl Drop for Writer {
    fn drop(&mut self) {
        // SAFETY: the writer was initialised by `WebPMemoryWriterInit`.
        unsafe { WebPMemoryWriterClear(&mut self.0) }
    }
}

/// The encoder settings (lossless: the quality is an effort then).
fn config(lossless: bool) -> Result<WebPConfig, String> {
    let mut config = WebPConfig::new().map_err(|()| "libwebp: no default encoder configuration".to_string())?;
    config.lossless = i32::from(lossless);
    config.quality = if lossless { LOSSLESS_EFFORT } else { WEBP_QUALITY };
    config.method = if lossless { LOSSLESS_METHOD } else { WEBP_METHOD };
    config.alpha_compression = 1;
    config.alpha_quality = 100;
    config.exact = 0;
    // SAFETY: `config` is a fully initialised configuration.
    if unsafe { WebPValidateConfig(&config) } == 0 {
        return Err("libwebp: invalid encoder configuration".into());
    }
    Ok(config)
}

/// `image` as a lossy WebP with alpha.
pub fn encode_webp(image: &RgbaImage) -> Result<Vec<u8>, String> {
    encode(image, &config(false)?)
}

/// `image` as a lossless WebP (the documentation's screenshots).
pub fn encode_webp_lossless(image: &RgbaImage) -> Result<Vec<u8>, String> {
    encode(image, &config(true)?)
}

fn encode(image: &RgbaImage, config: &WebPConfig) -> Result<Vec<u8>, String> {
    let (width, height) = (i32::try_from(image.width()).map_err(|e| e.to_string())?, i32::try_from(image.height()).map_err(|e| e.to_string())?);
    let mut picture = Picture(WebPPicture::new().map_err(|()| "libwebp: cannot start a picture".to_string())?);
    (picture.0.use_argb, picture.0.width, picture.0.height) = (1, width, height);
    // SAFETY: an RgbaImage holds exactly width * height * 4 bytes, rows of width * 4 bytes.
    if unsafe { WebPPictureImportRGBA(&mut picture.0, image.as_raw().as_ptr(), width * 4) } == 0 {
        return Err("libwebp: cannot import the pixels".into());
    }
    // SAFETY: an all-zero writer is a valid starting point, and `WebPMemoryWriterInit` resets it.
    let mut writer = Writer(unsafe { std::mem::zeroed() });
    // SAFETY: `writer.0` is a valid writer to initialise.
    unsafe { WebPMemoryWriterInit(&mut writer.0) };
    picture.0.writer = Some(WebPMemoryWrite);
    picture.0.custom_ptr = (&mut writer.0 as *mut WebPMemoryWriter).cast();
    // SAFETY: the configuration and picture are initialised, and the writer outlives the call.
    if unsafe { WebPEncode(config, &mut picture.0) } == 0 {
        return Err(format!("libwebp: {:?}", picture.0.error_code));
    }
    // SAFETY: after a successful encode the writer holds `size` bytes at `mem`.
    Ok(unsafe { std::slice::from_raw_parts(writer.0.mem, writer.0.size) }.to_vec())
}
