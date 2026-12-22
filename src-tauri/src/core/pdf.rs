use crate::models::*;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

fn qpdf_command(exe: &Path, files: &[PathBuf], out: &Path) -> Command {
    let mut cmd = Command::new(exe);
    cmd.args([
        "--object-streams=generate",
        "--compress-streams=y",
        "--recompress-flate",
        "--compression-level=9",
    ]);
    if files.len() > 1 {
        cmd.args(["--empty", "--pages"]).args(files).arg("--");
    } else {
        cmd.arg(&files[0]);
    }
    cmd.arg(out);
    cmd
}

fn verify(out: &Path, limit: u64) -> Res<bool> {
    let mut file = fs::File::open(out)?;
    let mut header = [0; 5];
    file.read_exact(&mut header)?;
    if &header != b"%PDF-" {
        return Err(Failure::new("pdf", "출력 파일이 PDF 형식이 아닙니다."));
    }
    Ok(file.metadata()?.len() <= limit)
}

pub fn encode(task: &Task, paths: &[String], out: &Path, target: Option<u64>) -> Res<()> {
    task.check()?;
    if paths.is_empty() {
        return Err(Failure::new("input", "PDF를 선택해 주십시오."));
    }
    let files = paths
        .iter()
        .map(std::path::absolute)
        .collect::<std::io::Result<Vec<_>>>()?;
    let gs = engine("gs", &task.settings);
    let limit = target.unwrap_or(u64::MAX);
    if let Some(exe) = engine("qpdf", &task.settings)
        .filter(|_| files.len() > 1 || target.is_some() || gs.is_none())
    {
        task.progress(
            12.0,
            "pdf",
            if files.len() > 1 {
                "PDF 순서대로 병합 중"
            } else {
                "PDF 무손실 압축 중"
            },
        );
        task.run(&mut qpdf_command(&exe, &files, out), |_| {})?;
        task.check()?;
        if verify(out, limit)? {
            return Ok(());
        }
        if gs.is_none() {
            return Err(Failure::new("target_unreachable","무손실 압축 후에도 용량을 초과합니다. Ghostscript를 설치하거나 목표를 높여 주십시오."));
        }
    }
    let exe = gs.ok_or_else(|| {
        Failure::new(
            "missing_engine",
            "Ghostscript 또는 qpdf를 설치하고 FitSize를 다시 시작해 주십시오.",
        )
    })?;
    // Keep user-supplied paths out of Ghostscript's output filename pattern.
    let dir = tempfile::tempdir()?;
    let presets: &[&str] = if target.is_some() {
        &["printer", "ebook", "screen"]
    } else {
        &["ebook"]
    };
    for (index, preset) in presets.iter().enumerate() {
        task.check()?;
        task.progress(
            25.0 + index as f64 * 30.0,
            "pdf",
            &format!("PDF 이미지 압축 중 ({preset})"),
        );
        let name = format!("result-{index}.pdf");
        let mut cmd = Command::new(&exe);
        cmd.current_dir(dir.path())
            .args([
                "-dSAFER",
                "-dBATCH",
                "-dNOPAUSE",
                "-dQUIET",
                "-sDEVICE=pdfwrite",
            ])
            .arg(format!("-dPDFSETTINGS=/{preset}"))
            .args([
                "-dDetectDuplicateImages=true",
                "-dSubsetFonts=true",
                "-dEmbedAllFonts=true",
            ])
            .arg(format!("-sOutputFile={name}"))
            .arg("-f")
            .args(&files);
        task.run(&mut cmd, |_| {})?;
        task.check()?;
        let result = dir.path().join(name);
        if verify(&result, limit)? {
            fs::copy(result, out)?;
            return task.check();
        }
    }
    Err(Failure::new(
        "target_unreachable",
        "PDF 압축 후에도 목표 용량을 초과합니다. 목표를 높여 주십시오.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_keeps_page_order() {
        let files = [
            "둘째 문서.pdf".into(),
            "첫째.pdf".into(),
            "둘째 문서.pdf".into(),
        ];
        let cmd = qpdf_command(Path::new("qpdf"), &files, Path::new("out.pdf"));
        let args: Vec<_> = cmd.get_args().map(|s| s.to_str().unwrap()).collect();
        assert!(args.ends_with(&[
            "--empty",
            "--pages",
            "둘째 문서.pdf",
            "첫째.pdf",
            "둘째 문서.pdf",
            "--",
            "out.pdf"
        ]));
    }
    #[test]
    fn strict_limit_and_header() {
        let f = tempfile::NamedTempFile::new().unwrap();
        fs::write(f.path(), b"%PDF-1.7").unwrap();
        assert!(matches!(verify(f.path(), 8), Ok(true)));
        assert!(matches!(verify(f.path(), 7), Ok(false)));
        fs::write(f.path(), b"invalid").unwrap();
        assert!(verify(f.path(), 8).is_err());
    }
}
