use std::error::Error;
use std::path::Path;

use fast_image_resize as fir;
use fast_image_resize::FilterType;
use fast_image_resize::IntoImageView;
use fast_image_resize::PixelType;
use fast_image_resize::ResizeAlg;
use fast_image_resize::ResizeOptions;
use fast_image_resize::images::Image;
use image::DynamicImage;
use image::GenericImageView;
use image::ImageEncoder;
use image::ImageReader;
use image::codecs::jpeg::JpegEncoder;

use crate::nav;

pub fn generate<P>(image_path: P, resizer: &mut fir::Resizer) -> Result<Vec<u8>, Box<dyn Error>>
where
    P: AsRef<Path>,
{
    let max = 256;
    let img = ImageReader::open(image_path)?
        .with_guessed_format()?
        .decode()?;

    // Always 3 bytes per pixel, regardless of the source format
    let rgb = img.to_rgb8();
    let (w, h) = rgb.dimensions();

    let scale = (max as f32 / w as f32).min(max as f32 / h as f32).min(1.0);
    let dw = ((w as f32 * scale).round() as u32).max(1);
    let dh = ((h as f32 * scale).round() as u32).max(1);

    let src_img = Image::from_vec_u8(w, h, rgb.into_raw(), PixelType::U8x3)?;
    let mut dst = Image::new(dw, dh, PixelType::U8x3);

    let opts = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear));
    resizer.resize(&src_img, &mut dst, &opts)?;

    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, 80).write_image(
        dst.buffer(),
        dw,
        dh,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(bytes)
}

pub fn is_supported(e: &nav::Entry) -> bool {
    matches!(
        e.ext().map(|s| s.to_lowercase()).as_deref(),
        Some("jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp")
    )
}
