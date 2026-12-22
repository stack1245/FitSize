use crate::models::*;
use image::{
    codecs::jpeg::JpegEncoder, imageops::FilterType, DynamicImage, ImageDecoder, ImageFormat,
    ImageReader,
};
use std::{io::Cursor, path::Path, process::Command};

fn search(limit: u64, mut trial: impl FnMut(u8) -> Res<Vec<u8>>) -> Res<Option<Vec<u8>>> {
    let (mut lo, mut hi) = (20, 95);
    let mut best = None;
    while lo <= hi {
        let q = (lo + hi) / 2;
        let data = trial(q)?;
        if data.len() as u64 <= limit {
            best = Some(data);
            lo = q + 1;
        } else {
            hi = q - 1;
        }
    }
    Ok(best)
}

fn image_error(e: image::ImageError) -> Failure {
    Failure::new("image", format!("이미지 처리 실패 — {e}"))
}

fn load(task: &Task, path: &Path) -> Res<DynamicImage> {
    if matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "heic" | "heif"
    ) {
        let hint =
            "HEIC 디코딩에 실패했습니다. HEIC 지원 FFmpeg를 설치하거나 PNG로 변환해 주십시오.";
        let exe = engine("ffmpeg", &task.settings).ok_or_else(|| Failure::new("heic", hint))?;
        let dir = tempfile::tempdir()?;
        let png = dir.path().join("decoded.png");
        if task
            .run(
                Command::new(exe)
                    .args([
                        "-nostdin",
                        "-v",
                        "error",
                        "-protocol_whitelist",
                        "file,pipe",
                        "-i",
                    ])
                    .arg(path)
                    .args(["-frames:v", "1"])
                    .arg(&png),
                |_| {},
            )
            .is_err()
        {
            task.check()?;
            return Err(Failure::new("heic", hint));
        }
        return image::open(png).map_err(image_error);
    }
    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()
        .map_err(image_error)?;
    let orientation = decoder.orientation().ok();
    let mut img = DynamicImage::from_decoder(decoder).map_err(image_error)?;
    if let Some(o) = orientation {
        img.apply_orientation(o);
    }
    Ok(img)
}

fn compress(
    img: &DynamicImage,
    format: &str,
    target: Option<u64>,
    check: impl Fn() -> Res<()>,
) -> Res<Option<Vec<u8>>> {
    let limit = target.unwrap_or(u64::MAX);
    if format == "png" {
        let mut data = Cursor::new(Vec::new());
        img.write_to(&mut data, ImageFormat::Png)
            .map_err(image_error)?;
        return Ok((data.position() <= limit).then(|| data.into_inner()));
    }
    let trial = |q: u8| {
        check()?;
        match img {
            DynamicImage::ImageRgb8(rgb) => {
                let mut bytes = Vec::new();
                JpegEncoder::new_with_quality(&mut bytes, q)
                    .encode_image(rgb)
                    .map_err(image_error)?;
                Ok(bytes)
            }
            DynamicImage::ImageRgba8(buf) => {
                let encoded = webp::Encoder::from_rgba(buf.as_raw(), buf.width(), buf.height())
                    .encode_simple(false, q as f32)
                    .map_err(|_| {
                        Failure::new("webp", "WebP 인코딩 실패. 이미지 크기를 확인해 주십시오.")
                    })?;
                Ok(encoded.to_vec())
            }
            _ => Err(Failure::new("image", "지원하지 않는 색상 형식입니다.")),
        }
    };
    if target.is_none() {
        return trial(95).map(Some);
    }
    search(limit, trial)
}

fn prepare(img: DynamicImage, format: &str) -> Res<DynamicImage> {
    match format {
        "jpg" | "jpeg" => {
            if !img.color().has_alpha() {
                return Ok(DynamicImage::ImageRgb8(img.into_rgb8()));
            }
            let mut white =
                image::RgbImage::from_pixel(img.width(), img.height(), image::Rgb([255; 3]));
            for (dst, src) in white.pixels_mut().zip(img.into_rgba8().pixels()) {
                let alpha = u16::from(src[3]);
                for c in 0..3 {
                    dst[c] = 255 - (((255 - u16::from(src[c])) * alpha + 127) / 255) as u8;
                }
            }
            Ok(DynamicImage::ImageRgb8(white))
        }
        "webp" => Ok(DynamicImage::ImageRgba8(img.into_rgba8())),
        "png" => Ok(img),
        _ => Err(Failure::new("format", "JPG, PNG, WebP 중 선택해 주십시오.")),
    }
}

pub fn encode(task: &Task, input: &Path, out: &Path, target: Option<u64>, format: &str) -> Res<()> {
    task.check()?;
    task.progress(5.0, "image", "이미지 읽는 중");
    let original = prepare(load(task, input)?, format)?;
    let (w, h) = (original.width(), original.height());
    let mut edge = w.min(h);
    let mut current = None;
    loop {
        task.check()?;
        let img = current.as_ref().unwrap_or(&original);
        task.progress(
            95.0 - 80.0 * f64::from(edge) / f64::from(w.min(h)),
            "image",
            &format!("{} × {} 압축 중", img.width(), img.height()),
        );
        if let Some(bytes) = compress(img, format, target, || task.check())? {
            task.check()?;
            std::fs::write(out, bytes)?;
            return Ok(());
        }
        if edge <= 320 {
            return Err(Failure::new(
                "target_unreachable",
                "최소 해상도에서도 목표 용량을 초과합니다. 목표를 높여 주십시오.",
            ));
        }
        edge = ((edge as f64 * 0.85).round() as u32).max(320);
        let ratio = edge as f64 / w.min(h) as f64;
        task.check()?;
        current = Some(original.resize_exact(
            (w as f64 * ratio).round() as u32,
            (h as f64 * ratio).round() as u32,
            FilterType::Lanczos3,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires FFmpeg and repeated multi-megapixel JPEG encoding"]
    fn discord_10mb_jpeg_q95_fits() -> Res<()> {
        verify_jpeg(20, true)
    }

    #[test]
    #[ignore = "requires FFmpeg and repeated multi-megapixel JPEG encoding"]
    fn discord_10mb_jpeg_q95_exceeds() -> Res<()> {
        verify_jpeg(100, false)
    }

    fn verify_jpeg(noise: u8, fits: bool) -> Res<()> {
        const LIMIT: usize = 10_000_000;
        let task = Task {
            settings: AppSettings::default(),
            cancel: Default::default(),
            ui: None,
        };
        let dir = tempfile::tempdir()?;
        let input = dir.path().join(format!("noise-{noise}.jpg"));
        let source =
            format!("testsrc2=size=3072x2048,format=yuv444p,noise=alls={noise}:all_seed=42:allf=u");
        // Fine quantization preserves the synthetic texture in the source JPEG.
        let matrix = ["4"; 64].join(",");
        let mut cmd = Command::new(engine("ffmpeg", &task.settings).expect("FFmpeg required"));
        cmd.args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            &source,
            "-frames:v",
            "1",
            "-q:v",
            "1",
            "-intra_matrix",
            &matrix,
            "-huffman",
            "default",
            "-pix_fmt",
            "yuvj444p",
        ])
        .arg(&input);
        eprintln!("{cmd:?}");
        task.run(&mut cmd, |_| {})?;
        let before = std::fs::metadata(&input)?.len();
        assert!(before >= 12 * 1024 * 1024);
        let original = load(&task, &input)?.into_rgb8();
        let encode_at = |q| {
            let mut buf = Vec::new();
            JpegEncoder::new_with_quality(&mut buf, q)
                .encode_image(&original)
                .unwrap();
            buf
        };
        let q95 = encode_at(95);
        eprintln!("noise={noise} input={before} q95={}", q95.len());
        assert_eq!(q95.len() <= LIMIT, fits);
        let result = crate::core::execute(
            &task,
            &JobRequest {
                path: input.to_string_lossy().into_owned(),
                preset: "discord_10mb".into(),
                ..Default::default()
            },
        )?;
        let bytes = std::fs::read(&result.output)?;
        let dimensions = image::image_dimensions(&result.output).map_err(image_error)?;
        assert_eq!(dimensions, original.dimensions());
        assert_eq!((result.before, result.after), (before, bytes.len() as u64));
        assert!(bytes.len() <= LIMIT);
        // Identify the quality from the luminance quantization table, then verify every byte.
        let table = |data: &[u8]| {
            let start = data.windows(2).position(|w| w == [0xff, 0xdb]).unwrap() + 5;
            data[start..start + 64].to_vec()
        };
        let actual = table(&bytes);
        let selected = (20..=95)
            .rev()
            .find(|&q| {
                let mut tiny = Vec::new();
                JpegEncoder::new_with_quality(&mut tiny, q)
                    .encode_image(&image::RgbImage::new(8, 8))
                    .unwrap();
                table(&tiny) == actual
            })
            .unwrap();
        assert_eq!(selected == 95, fits);
        assert!(bytes == if fits { q95 } else { encode_at(selected) });
        let next = encode_at(selected + 1).len();
        eprintln!("noise={noise} {dimensions:?} -> {dimensions:?} input={before} output={} selected=q{selected} q{}={next} bytes", bytes.len(), selected + 1);
        assert!(fits || next > LIMIT);
        Ok(())
    }

    #[test]
    fn highest_fitting_quality() {
        for limit in 0..=100 {
            let mut count = 0;
            let got = search(limit, |q| {
                count += 1;
                Ok(vec![0; q as usize])
            })
            .ok()
            .unwrap();
            assert_eq!(
                got.map(|v| v.len() as u64),
                (limit >= 20).then_some(limit.min(95))
            );
            assert!(count <= 7);
        }
    }
    #[test]
    fn conversions() {
        for fmt in ["jpg", "webp", "png"] {
            let img = prepare(DynamicImage::new_rgba8(16, 16), fmt).ok().unwrap();
            let bytes = compress(&img, fmt, None, || Ok(())).ok().flatten().unwrap();
            let decoded = image::load_from_memory(&bytes).unwrap().to_rgba8();
            if fmt == "jpg" {
                assert_eq!(decoded[(0, 0)].0, [255; 4]);
            } else {
                assert_eq!(decoded[(0, 0)][3], 0);
            }
        }
    }
}
