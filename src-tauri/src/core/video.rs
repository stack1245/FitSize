use crate::models::*;
use serde_json::Value;
use std::{path::Path, process::Command};

#[cfg(windows)]
const CODECS: &[&str] = &["h264_nvenc", "h264_qsv", "h264_amf", "libx264"];
#[cfg(any(target_os = "macos", test))]
const MAC_CODECS: &[&str] = &["h264_videotoolbox", "libx264"];
#[cfg(target_os = "macos")]
const CODECS: &[&str] = MAC_CODECS;
#[cfg(not(any(windows, target_os = "macos")))]
const CODECS: &[&str] = &["libx264"];

struct Info {
    duration: f64,
    width: Option<u32>,
    height: Option<u32>,
    audio: u64,
}

fn parse(json: &str) -> Res<Info> {
    let data: Value = serde_json::from_str(json)?;
    let invalid = || {
        Failure::new(
            "invalid_video",
            "영상 트랙 또는 재생 시간을 확인할 수 없습니다.",
        )
    };
    let streams = data["streams"].as_array().ok_or_else(invalid)?;
    let video = streams
        .iter()
        .find(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1)
        .ok_or_else(invalid)?;
    let duration = [&data["format"], video]
        .into_iter()
        .filter_map(|s| s["duration"].as_str()?.parse::<f64>().ok())
        .find(|d| d.is_finite() && *d > 0.)
        .ok_or_else(invalid)?;
    let audio = streams
        .iter()
        .find(|s| s["codec_type"] == "audio")
        .map_or(0, |s| {
            s["bit_rate"]
                .as_str()
                .and_then(|v| v.parse().ok())
                .filter(|v| *v > 0)
                .unwrap_or(128_000)
        });
    let dimension = |key: &str| video[key].as_u64().and_then(|v| u32::try_from(v).ok());
    Ok(Info {
        duration,
        width: dimension("width"),
        height: dimension("height"),
        audio,
    })
}

fn inspect(path: &Path, settings: &AppSettings, task: Option<&Task>) -> Res<Info> {
    let mut cmd = Command::new(engine("ffprobe", settings).ok_or_else(|| {
        Failure::new(
            "missing_engine",
            "FFprobe를 설치하거나 FFmpeg 경로를 확인하십시오.",
        )
    })?);
    cmd.args(["-v","error","-show_entries","format=duration:stream=codec_type,width,height,duration,bit_rate:stream_disposition=attached_pic","-of","json","-protocol_whitelist","file,pipe","-i"]).arg(path);
    if let Some(task) = task {
        return parse(&task.run(&mut cmd, |_| {})?);
    }
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x08000000);
    let result = cmd.output()?;
    if !result.status.success() {
        return Err(Failure::new(
            "invalid_video",
            format!(
                "영상 분석 실패: {}",
                String::from_utf8_lossy(&result.stderr)
            ),
        ));
    }
    parse(&String::from_utf8_lossy(&result.stdout))
}

pub fn probe(path: &Path, settings: &AppSettings, file: &mut FileProbe) -> Res<()> {
    let info = inspect(path, settings, None)?;
    file.bytes = path.metadata()?.len();
    file.duration_sec = Some(info.duration);
    file.width = info.width;
    file.height = info.height;
    file.audio_bps = Some(info.audio);
    if file.bytes > 10_000_000 && low(budget(10_000_000, info.duration), info.audio) {
        file.warning = Some("10 MB 기준 화질이 매우 낮아질 수 있습니다.".into());
    }
    Ok(())
}

fn budget(target: u64, duration: f64) -> u64 {
    (target as f64 * 0.95 * 8.0 / duration) as u64
}
fn low(total: u64, source: u64) -> bool {
    rates(total, source).0 < 150_000
}
fn rates(total: u64, source: u64) -> (u64, u64) {
    let audio = source.min(128_000).min(total / 5);
    (total - audio, audio)
}

fn hardware_options(cmd: &mut Command, codec: &str, video: u64) {
    // NVENC performs both passes internally for each frame.
    if codec == "h264_nvenc" {
        cmd.args(["-rc", "vbr", "-multipass", "fullres"]);
    }
    cmd.arg("-maxrate")
        .arg(video.to_string())
        .arg("-bufsize")
        .arg(video.saturating_mul(2).to_string());
}

fn transcode(
    task: &Task,
    input: &Path,
    out: &Path,
    codec: &str,
    info: &Info,
    total: u64,
    retry: bool,
) -> Res<()> {
    let (video, audio) = rates(total, info.audio);
    let exe = engine("ffmpeg", &task.settings).ok_or_else(|| {
        Failure::new("missing_engine", "FFmpeg를 설치하거나 경로를 확인하십시오.")
    })?;
    let logs = tempfile::tempdir()?;
    let passes = if codec == "libx264" { 2 } else { 1 };
    for pass in 1..=passes {
        task.check()?;
        let mut cmd = Command::new(&exe);
        cmd.args([
            "-nostdin",
            "-y",
            "-v",
            "error",
            "-progress",
            "pipe:1",
            "-nostats",
            "-protocol_whitelist",
            "file,pipe",
            "-i",
        ])
        .arg(input)
        .args([
            "-map",
            "0:V:0",
            "-vf",
            "pad=ceil(iw/2)*2:ceil(ih/2)*2",
            "-pix_fmt",
            "yuv420p",
            "-c:v",
            codec,
            "-b:v",
        ])
        .arg(video.to_string());
        if passes == 2 {
            cmd.arg("-pass")
                .arg(pass.to_string())
                .arg("-passlogfile")
                .arg(logs.path().join("stats"));
        } else {
            hardware_options(&mut cmd, codec, video);
        }
        if pass < passes {
            cmd.args(["-an", "-f", "null", "-"]);
        } else {
            if audio > 0 {
                cmd.args(["-map", "0:a:0", "-c:a", "aac", "-b:a"])
                    .arg(audio.to_string());
            } else {
                cmd.arg("-an");
            }
            cmd.args([
                "-map_metadata",
                "-1",
                "-map_chapters",
                "-1",
                "-movflags",
                "+faststart",
                "-f",
                "mp4",
            ])
            .arg(out);
        }
        let stage = if retry { "retry" } else { "encode" };
        let msg = format!("영상 압축 {codec} ({pass}/{passes})");
        let report = |ratio: f64| {
            task.progress(
                99. * ((pass - 1) as f64 + ratio) / passes as f64,
                stage,
                &msg,
            )
        };
        report(0.);
        task.run(&mut cmd, |line| {
            if let Some(us) = line
                .trim()
                .strip_prefix("out_time_us=")
                .and_then(|v| v.parse::<i64>().ok())
            {
                report((us as f64 / 1e6 / info.duration).clamp(0., 1.));
            }
        })?;
    }
    Ok(())
}

fn codecs_for_attempt<'a>(codecs: &'a [&'a str], retry: bool) -> &'a [&'a str] {
    if retry {
        &codecs[codecs.len() - 1..]
    } else {
        codecs
    }
}

pub fn encode(task: &Task, input: &Path, out: &Path, target: u64, force: bool) -> Res<bool> {
    task.check()?;
    let info = inspect(input, &task.settings, Some(task))?;
    let mut total = budget(target, info.duration);
    if low(total, info.audio) && !force {
        return Err(Failure::new(
            "low_quality",
            "영상 비트레이트가 150 kbps 미만입니다. 목표 용량을 늘리거나 강제 실행하십시오.",
        ));
    }
    for retry in [false, true] {
        if rates(total, info.audio).0 < 1000 {
            break;
        }
        // A hardware encoder may be listed even when the driver cannot open it.
        for &codec in codecs_for_attempt(CODECS, retry) {
            match transcode(task, input, out, codec, &info, total, retry) {
                Ok(()) => {
                    #[cfg(test)]
                    eprintln!("encoder={codec} duration={} total_target_bps={total} video_audio_bps={:?} retry={retry}",info.duration,rates(total,info.audio));
                    break;
                }
                Err(e) if codec == "libx264" => return Err(e),
                Err(_) => task.check()?,
            }
        }
        task.check()?;
        let actual = out.metadata()?.len();
        if actual == 0 {
            return Err(Failure::new("empty_output", "영상 출력이 비어 있습니다."));
        }
        if actual <= target {
            return Ok(retry);
        }
        total = (total as f64 * target as f64 / actual as f64 * 0.95) as u64;
    }
    Err(Failure::new(
        "target_too_small",
        "목표 용량을 맞출 수 없습니다. 용량을 늘려 주십시오.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mac_encoder_order() {
        assert_eq!(
            codecs_for_attempt(MAC_CODECS, false),
            &["h264_videotoolbox", "libx264"]
        );
        assert_eq!(codecs_for_attempt(MAC_CODECS, true), &["libx264"]);
    }

    #[test]
    fn nvenc_two_pass_and_decimal_budgets() {
        assert_eq!(budget(10_000_000, 4.), 19_000_000);
        let total = budget(10_000_000, 16.);
        assert_eq!(total, 4_750_000);
        let (v, a) = rates(total, 160089);
        assert_eq!((v, a), (4_622_000, 128_000));
        for codec in ["h264_nvenc", "h264_amf", "h264_qsv"] {
            let mut cmd = Command::new("ffmpeg");
            hardware_options(&mut cmd, codec, v);
            let args: Vec<_> = cmd.get_args().map(|s| s.to_string_lossy()).collect();
            let opts = if codec == "h264_nvenc" {
                "-rc vbr -multipass fullres -maxrate 4622000 -bufsize 9244000"
            } else {
                "-maxrate 4622000 -bufsize 9244000"
            };
            assert_eq!(args.join(" "), opts);
        }
    }

    #[test]
    fn budgets() {
        assert_eq!(budget(10_000_000, 100.), 760_000);
        assert!(low(149_999, 0));
        assert!(!low(150_000, 0));
        assert_eq!(rates(760_000, 128_000), (632_000, 128_000));
        assert_eq!(rates(180_000, 192_000), (144_000, 36_000));
        assert_eq!(rates(180_000, 0), (180_000, 0));
    }
    #[test]
    fn streams() -> Res<()> {
        let silent = parse(r#"{"streams":[{"codec_type":"video","duration":"2.5"}]}"#)?;
        assert_eq!((silent.audio, silent.duration), (0, 2.5));
        let info = parse(
            r#"{"format":{"duration":"12"},"streams":[{"codec_type":"video","disposition":{"attached_pic":1}},{"codec_type":"video","width":720},{"codec_type":"audio"}]}"#,
        )?;
        assert_eq!((info.width, info.audio), (Some(720), 128_000));
        assert!(parse(r#"{"streams":[{"codec_type":"video","duration":"NaN"}]}"#).is_err());
        Ok(())
    }
}
