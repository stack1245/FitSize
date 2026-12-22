FitSize가 시작할 때 새 버전을 확인합니다. 지금 업데이트를 선택하면 서명을 검증하고 설치한 뒤 자동으로 다시 시작합니다. 설정에서 자동 확인을 끄거나 직접 확인할 수 있습니다. 파일 압축과 변환은 기기 안에서 처리합니다.

## 다운로드

| 운영체제 | 설치 파일 |
| --- | --- |
| Windows 10/11 x64 | [x64 설치 프로그램](https://github.com/stack1245/FitSize/releases/download/v@VERSION@/FitSize-windows-x64-setup.exe) |
| Windows 10/11 ARM64 | [ARM64 설치 프로그램](https://github.com/stack1245/FitSize/releases/download/v@VERSION@/FitSize-windows-arm64-setup.exe) |
| macOS 11 이상 · Intel 및 Apple Silicon | [Universal DMG](https://github.com/stack1245/FitSize/releases/download/v@VERSION@/FitSize-macos-universal.dmg) · [앱 ZIP](https://github.com/stack1245/FitSize/releases/download/v@VERSION@/FitSize-macos-universal.app.zip) |

[SHA256SUMS.txt](https://github.com/stack1245/FitSize/releases/download/v@VERSION@/SHA256SUMS.txt)에서 받은 파일의 이름을 찾고 Windows의 `Get-FileHash <파일명>` 또는 macOS의 `shasum -a 256 <파일명>` 결과와 대조하세요.

## 주요 기능

- 5·10·25 MB 또는 직접 입력한 용량에 맞춰 동영상과 이미지를 압축합니다.
- JPG·PNG·WebP 변환, PDF 압축과 순서 지정 병합을 지원합니다.
- 원본을 유지하고 결과를 새 파일에 저장합니다. Windows에서는 탐색기 우클릭으로도 시작할 수 있습니다.

기존 v0.1.0 사용자는 위 설치 파일로 한 번 업그레이드하세요. .app.tar.gz, .sig, latest.json은 앱의 업데이트용입니다.

## 설치 전 확인

- 영상에는 FFmpeg와 ffprobe, PDF에는 qpdf 또는 Ghostscript가 필요합니다.
- Windows ARM64와 macOS는 실기 실행을 검증하지 않았습니다. macOS 앱은 개발자 서명과 공증이 없어 Gatekeeper에서 차단될 수 있습니다.
- [설치 방법 및 외부 엔진 안내](https://github.com/stack1245/FitSize/blob/v@VERSION@/README.md)를 확인하세요.
