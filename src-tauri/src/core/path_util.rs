use crate::models::*;
use std::path::{Path, PathBuf};
pub fn commit(tmp: tempfile::TempPath, input: &Path, ext: &str) -> Res<PathBuf> {
    let mut temp = tmp;
    let dir = temp
        .parent()
        .ok_or_else(|| Failure::new("path", "출력 위치 오류"))?
        .to_owned();
    let stem = input
        .file_stem()
        .ok_or_else(|| Failure::new("path", "파일명 오류"))?
        .to_string_lossy();
    for i in 1..=u32::MAX {
        let suffix = if i == 1 {
            String::new()
        } else {
            format!("_{i}")
        };
        let out = dir.join(format!("{stem}_fit{suffix}.{ext}"));
        match temp.persist_noclobber(&out) {
            Ok(()) => return Ok(out),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => temp = e.path,
            Err(e) => return Err(e.error.into()),
        }
    }
    Err(Failure::new("collision", "출력 파일명 중복"))
}
#[test]
fn collision() -> Res<()> {
    let d = tempfile::tempdir()?;
    let input = d.path().join("a.jpg");
    std::fs::write(&input, b"original")?;
    for name in ["a_fit.jpg", "a_fit_2.jpg", "a_fit_3.jpg"] {
        let tmp = tempfile::NamedTempFile::new_in(d.path())?.into_temp_path();
        assert_eq!(commit(tmp, &input, "jpg")?, d.path().join(name));
    }
    assert_eq!(std::fs::read(input)?, b"original");
    Ok(())
}
