use crate::{core::execute, models::*};
use std::{fs, process::Command, sync::atomic::Ordering, thread, time::Duration};

fn exercise(video: bool, cancel: bool) -> Res<()> {
    let task = Task {
        settings: AppSettings::default(),
        cancel: Default::default(),
        ui: None,
    };
    let Some(exe) = engine("ffmpeg", &task.settings) else {
        eprintln!("Skipping media smoke test: FFmpeg unavailable");
        return Ok(());
    };
    if video && engine("ffprobe", &task.settings).is_none() {
        eprintln!("Skipping video smoke test: ffprobe unavailable");
        return Ok(());
    }
    let dir = tempfile::tempdir()?;
    let input = dir
        .path()
        .join(if video { "sample.avi" } else { "sample.png" });
    let mut generate = Command::new(&exe);
    generate.args(["-v", "error", "-f", "lavfi", "-i"]);
    if video {
        generate.args([
            "testsrc2=size=640x360:rate=30:duration=4",
            "-c:v",
            "rawvideo",
        ]);
    } else {
        generate.args([
            "testsrc=size=2048x2048",
            "-frames:v",
            "1",
            "-compression_level",
            "0",
        ]);
    }
    task.run(generate.arg(&input), |_| {})?;
    let original = fs::read(&input)?;
    assert!(original.len() > 10_000_000);
    let request = JobRequest {
        path: input.to_string_lossy().into_owned(),
        preset: "discord_10mb".into(),
        ..Default::default()
    };
    if cancel {
        let flag = task.cancel.clone();
        let worker = thread::spawn(move || execute(&task, &request));
        // Wait for the output container header, so cancellation happens during encoding.
        let mut writing = false;
        while !worker.is_finished() {
            writing = fs::read_dir(dir.path())?.flatten().any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".fitsize.tmp")
                    && fs::metadata(entry.path()).is_ok_and(|m| m.len() > 0)
            });
            if writing {
                flag.store(true, Ordering::Release);
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let result = worker.join().expect("encoding worker panicked");
        assert!(writing);
        assert_eq!(result.err().expect("job should cancel").code, "cancelled");
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
    } else {
        let result = execute(&task, &request)?;
        let size = fs::metadata(&result.output)?.len();
        eprintln!("{}: {} -> {size} bytes", request.path, original.len());
        assert!((1..=10_000_000).contains(&size));
        if !video {
            let decoded = image::open(&result.output)
                .expect("decode compressed PNG")
                .into_rgb8();
            assert_eq!(decoded.dimensions(), (2048, 2048));
            assert!(
                decoded
                    == image::load_from_memory(&original)
                        .expect("decode source PNG")
                        .into_rgb8()
            );
            eprintln!("PNG 2048x2048: decoded RGB pixels identical");
        }
        assert_eq!(fs::read_dir(dir.path())?.count(), 2);
        task.run(
            Command::new(exe)
                .args(["-v", "error", "-xerror", "-i"])
                .arg(result.output)
                .args(["-f", "null", "-"]),
            |_| {},
        )?;
    }
    assert!(original == fs::read(input)?);
    Ok(())
}

#[test]
fn discord_video() -> Res<()> {
    exercise(true, false)
}

#[test]
#[ignore = "Requires FFmpeg, ffprobe and 500 MB temporary storage"]
fn textured_fhd() -> Res<()> {
    let task = Task {
        settings: Default::default(),
        cancel: Default::default(),
        ui: None,
    };
    let dir = tempfile::tempdir()?;
    let input = dir.path().join("texture.mp4");
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-v","error","-f","lavfi","-i","perlin=s=2560x1440:r=1:octaves=8:persistence=0.72:xscale=18:yscale=12:random_mode=seed:seed=42,trim=end_frame=1,format=yuv420p,eq=contrast=2.1,colorbalance=rs=-0.25:gs=0.06:bh=0.16,format=yuv420p,loop=loop=383:size=1:start=0,settb=1/24,setpts=N,fps=24,crop=1920:1080:x='320+316*sin(n/75)':y='180+176*cos(n/54)',noise=alls=14:allf=t+u:all_seed=42","-f","lavfi","-i","anoisesrc=color=pink:sample_rate=48000:seed=42","-t","16","-c:v","libx264","-preset","ultrafast","-threads","4","-crf","13","-c:a","aac","-b:a","160k"]).arg(&input);
    eprintln!("{cmd:?}");
    task.run(&mut cmd, |_| {})?;
    let result = execute(
        &task,
        &JobRequest {
            path: input.display().to_string(),
            preset: "discord_10mb".into(),
            ..Default::default()
        },
    )?;
    eprintln!(
        "FHD input={} output={} retry={}",
        result.before, result.after, result.retried
    );
    for path in [&input, &result.output] {
        let details = task.run(
            Command::new("ffprobe")
                .args([
                    "-v",
                    "error",
                    "-show_entries",
                    "stream=codec_name,width,height,nb_frames,bit_rate,duration",
                    "-of",
                    "json",
                ])
                .arg(path),
            |_| {},
        )?;
        let doc: serde_json::Value = serde_json::from_str(&details)?;
        eprintln!("{doc}");
        let v = &doc["streams"][0];
        assert_eq!(v["width"], 1920);
        assert_eq!(v["height"], 1080);
        assert_eq!(v["nb_frames"], "384");
        assert_eq!(doc["streams"][1]["codec_name"], "aac");
    }
    let stats = dir.path().join("ssim.txt");
    task.run(
        Command::new("ffmpeg")
            .current_dir(dir.path())
            .args(["-v", "error", "-i"])
            .arg(&input)
            .arg("-i")
            .arg(&result.output)
            .args([
                "-lavfi",
                "ssim=stats_file=ssim.txt",
                "-an",
                "-f",
                "null",
                "-",
            ]),
        |_| {},
    )?;
    let values: Vec<f64> = fs::read_to_string(stats)?
        .split_whitespace()
        .filter_map(|s| s.strip_prefix("All:")?.parse().ok())
        .collect();
    assert_eq!(values.len(), 384);
    eprintln!(
        "FHD mean SSIM={:.6}",
        values.iter().sum::<f64>() / values.len() as f64
    );
    assert!(result.before > 10_000_000);
    assert!((8_000_000..=9_900_000).contains(&result.after));
    Ok(())
}

#[test]
fn discord_image() -> Res<()> {
    exercise(false, false)
}

#[test]
fn cancel_video() -> Res<()> {
    exercise(true, true)
}

#[test]
fn pdf_roundtrip() -> Res<()> {
    let task = Task {
        settings: Default::default(),
        cancel: Default::default(),
        ui: None,
    };
    let Some(q) = engine("qpdf", &task.settings) else {
        return Ok(());
    };
    let dir = tempfile::tempdir()?;
    let mut paths = Vec::new();
    for width in [401, 502] {
        let p = dir.path().join(format!("문서 {width}.pdf"));
        let mut data = "%PDF-1.4\n".to_string();
        let mut offsets = String::new();
        for (i, obj) in [
            "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
            "<< /Type /Pages /Count 1 /Kids [3 0 R] >>".into(),
            format!("<< /Type /Page /Parent 2 0 R /Resources << >> /MediaBox [0 0 {width} 800] >>"),
        ]
        .iter()
        .enumerate()
        {
            offsets += &format!("{:010} 00000 n \n", data.len());
            data += &format!("{} 0 obj\n{obj}\nendobj\n", i + 1);
        }
        data+=&format!("xref\n0 4\n0000000000 65535 f \n{offsets}trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",data.len());
        fs::write(&p, data)?;
        paths.push(p.to_string_lossy().into_owned());
    }
    let result = execute(
        &task,
        &JobRequest {
            preset: "pdf_merge".into(),
            paths,
            ..Default::default()
        },
    )?;
    let json = task.run(Command::new(q).arg("--json").arg(result.output), |_| {})?;
    assert!(json.contains("401") && json.contains("502"));
    let doc: serde_json::Value = serde_json::from_str(&json)?;
    assert_eq!(doc["pages"].as_array().map(Vec::len), Some(2));
    Ok(())
}
