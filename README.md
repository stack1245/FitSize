# FitSize

100% 로컬 · 광고와 업로드 제로 · 목표 용량 기반 파일 압축·변환기

파일을 끌어 놓고 용량을 선택한 뒤 **압축 시작**을 누르세요. 결과는 원본 옆에 새 파일로 저장됩니다.

## 설치

[GitHub Releases](https://github.com/stack1245/FitSize/releases/latest)에서 운영체제에 맞는 파일을 받으세요.

| 지원 OS | v1.0.0 다운로드 |
| --- | --- |
| Windows 10/11 x64 | [x64 설치 EXE](https://github.com/stack1245/FitSize/releases/latest/download/FitSize-windows-x64-setup.exe) |
| Windows 10/11 ARM64 | [ARM64 설치 EXE](https://github.com/stack1245/FitSize/releases/latest/download/FitSize-windows-arm64-setup.exe) |
| macOS 11 이상 · Intel 및 Apple Silicon | [Universal DMG](https://github.com/stack1245/FitSize/releases/latest/download/FitSize-macos-universal.dmg) · [앱 ZIP](https://github.com/stack1245/FitSize/releases/latest/download/FitSize-macos-universal.app.zip) |

파일의 SHA-256은 [체크섬 목록](https://github.com/stack1245/FitSize/releases/latest/download/SHA256SUMS.txt)과 대조할 수 있습니다. Windows ARM64와 macOS는 실기 실행을 검증하지 않았습니다. 패키지 관리자와 외부 엔진은 별도의 최소 OS 버전을 요구할 수 있습니다.

### Windows

설치 파일을 실행하면 관리자 권한 없이 `%LOCALAPPDATA%\Programs\FitSize`에 설치됩니다. WebView2가 없다면 [Microsoft 런타임](https://developer.microsoft.com/microsoft-edge/webview2/)을 먼저 설치하세요. 설치 중 또는 앱 설정에서 탐색기 우클릭 메뉴를 켤 수 있습니다. Windows 11에서는 **더 많은 옵션 표시** 아래에서 찾으세요.

WinGet 등록이 승인되고 목록에 반영된 후에는 다음 명령으로도 설치할 수 있습니다. 패키지를 찾지 못하면 위 설치 파일을 사용하세요.

```powershell
winget install --id stack1245.FitSize -e
```

### macOS

DMG를 열고 FitSize.app을 응용 프로그램 폴더로 옮기거나 ZIP 압축을 풀어 사용하세요. Homebrew에서는 다음 명령을 사용합니다.

```sh
brew install --cask stack1245/tap/fitsize
```

Homebrew가 외부 탭을 신뢰하지 않아 설치를 거부하면 [FitSize Cask](https://github.com/stack1245/homebrew-tap/blob/main/Casks/fitsize.rb)의 다운로드 주소와 체크섬을 확인하세요. 신뢰할 수 있다고 판단한 경우에만 `brew trust --cask stack1245/tap/fitsize`를 실행하고 위 설치 명령을 다시 실행하세요.

**첫 실행과 Gatekeeper** · v1.0.0은 Apple 개발자 서명과 공증이 없습니다. 출처와 파일 해시를 확인한 뒤 앱을 열어 보세요. 확인되지 않은 개발자라는 이유로 차단되면 **시스템 설정 → 개인정보 보호 및 보안 → 그래도 열기**에서 이 앱만 허용할 수 있습니다. 구버전에서는 **시스템 환경설정 → 보안 및 개인정보 보호 → 일반**을 확인하세요. 악성 소프트웨어나 손상 경고가 나오면 실행을 중단하세요. [Apple의 안전한 앱 열기 안내](https://support.apple.com/ko-kr/102445)

## 사용

- 1 MB는 1,000,000바이트입니다. 5·10·25 MB 또는 0.1~5000 MB를 지정합니다. 이미 제한 이하면 원본을 유지합니다. 변환과 병합은 별도로 실행합니다.
- 기본 저장 위치는 원본 폴더입니다. 설정에서 변경할 수 있습니다. 같은 이름이 있으면 `_fit`, `_fit_2` 순으로 새 이름을 정합니다. 결과가 제한을 초과하면 저장하지 않습니다.
- 영상은 MP4(H.264, 오디오가 있으면 AAC)로 출력합니다. Windows는 NVENC, QSV, AMF 순서로, macOS는 VideoToolbox를 먼저 시도합니다. 하드웨어 인코더가 실패하면 x264 2-pass로 처리합니다. 예상 영상 비트레이트가 150 kbps 미만이면 실행 여부를 묻습니다.
- JPG, PNG, WebP를 서로 변환합니다. JPEG 변환 시 투명한 곳은 흰색으로 채웁니다. HEIC/HEIF는 설치한 FFmpeg가 디코딩할 수 있는 파일만 처리합니다. 정지 이미지 기준입니다.
- PDF 병합은 목록 순서를 따릅니다. 드래그나 화살표로 순서를 바꿉니다. qpdf는 무손실 재압축 및 병합에 쓰고 Ghostscript는 내장 이미지의 용량을 줄일 때 씁니다. PDF의 구조와 이미지 비중에 따라 압축 효과가 작거나 파일이 커질 수 있습니다.
- 자동 복사는 마지막 완료 파일을 클립보드에 남깁니다.

## 외부 엔진 설치

JPG·PNG·WebP는 앱에서 직접 처리합니다. 영상에는 FFmpeg와 ffprobe가 모두 필요합니다. PDF는 qpdf 또는 Ghostscript를 설치하십시오. 이미지가 많은 PDF의 목표 용량 압축에는 Ghostscript를 권장합니다.

### Windows

x64에서는 PowerShell에서 필요한 패키지를 설치합니다.

```powershell
winget install --id Gyan.FFmpeg -e
winget install --id QPDF.QPDF -e
```

ARM64에서는 아래 명령으로 FFmpeg를 설치하고 [qpdf 공식 릴리스](https://github.com/qpdf/qpdf/releases/latest)에서 이름이 `msvc-arm64.exe`로 끝나는 설치 파일을 선택하십시오.

```powershell
winget install --id BtbN.FFmpeg.GPL -e --architecture arm64
```

Windows에서 Ghostscript는 설치 가능한 winget 패키지가 확인되지 않았습니다. 필요한 경우 [공식 다운로드](https://ghostscript.com/releases/gsdnld.html)에서 운영체제와 호환되는 빌드를 선택하십시오. 특히 Windows 10 ARM64에서 x64 전용 엔진을 사용할 수 없는 경우 PDF 병합과 무손실 압축에는 ARM64용 qpdf를 사용합니다. 실행 파일이 있는 폴더를 PATH에 추가하십시오. 앱은 Program Files 아래의 표준 설치 폴더도 확인합니다.

### macOS

```sh
brew install ffmpeg qpdf ghostscript
```

Finder에서 시작한 앱도 PATH와 두 Homebrew 경로 `/opt/homebrew/bin`, `/usr/local/bin`을 확인합니다. 결과 폴더 열기는 Finder에서 파일을 선택하며 파일 복사는 macOS 클립보드에 파일 URL을 기록합니다. 탐색기 우클릭 메뉴는 Windows 전용입니다.

설치 후 앱을 다시 시작하고 설정에서 엔진별 상태를 확인하십시오. FFmpeg 경로를 직접 지정할 때는 ffprobe가 같은 폴더에 있어야 합니다.

## 명령줄

실행 중이면 같은 창에 파일을 추가합니다. Windows는 설치 폴더에서, macOS는 아래 앱 경로로 실행합니다.

```powershell
.\fitsize.exe --preset discord_10mb "D:\동영상.mp4" "D:\사진.jpg"
.\fitsize.exe --preset image_format "D:\사진.png"
```

```sh
/Applications/FitSize.app/Contents/MacOS/fitsize --preset discord_10mb "$HOME/Movies/sample.mp4"
```

지원 프리셋은 discord_10mb, email_25mb, web_5mb, image_format(WebP), pdf_compress, pdf_merge입니다.

## 개발과 빌드

Node.js 22.12 이상, npm, pnpm 10과 Rust stable을 설치하십시오. Windows에는 Visual Studio C++ 데스크톱 빌드 도구 및 Windows SDK, macOS에는 Xcode 명령줄 도구가 필요합니다.

```sh
pnpm install --frozen-lockfile
npm run build
cargo check --locked --manifest-path src-tauri/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri dev
```

실파일 테스트는 FFmpeg, ffprobe, qpdf가 없으면 해당 검사를 건너뜁니다. 대용량 검사는 `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored --nocapture`로 실행합니다. Windows 메뉴 테스트는 기존 등록이 없을 때만 HKCU에 잠시 등록했다가 해제합니다.

### Windows에서 패키지 생성

[Inno Setup 6.3 이상](https://jrsoftware.org/isdl.php)을 설치하십시오. PowerShell 스크립트가 PATH, Program Files 및 사용자 설치 경로에서 ISCC.exe를 찾습니다. 한국어와 영어를 함께 제공하려면 컴파일러의 `Languages\Korean.isl`이 필요합니다. 이 파일이 없으면 경고를 남기고 영어로 빌드합니다.

ARM64도 빌드하려면 Visual Studio Installer에서 MSVC ARM64/ARM64EC C++ 빌드 도구를 추가하십시오. Rust 타깃만으로는 libwebp의 C 코드를 컴파일할 수 없습니다.

```powershell
rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc
.\scripts\build-windows-installer.ps1 -Arch all
```

한 종류만 만들려면 `-Arch x64` 또는 `-Arch arm64`를 사용합니다. 스크립트는 Tauri의 `--no-bundle`로 앱을 빌드하고 PE 아키텍처를 확인한 뒤 [FitSize.iss](installer/windows/FitSize.iss)에 버전, 아키텍처, 앱 경로, 출력 폴더를 전달합니다. Windows에서 Tauri만 실행하면 설치 파일은 생성되지 않습니다.

이미 같은 버전으로 빌드한 실행 파일을 패키징할 때에만 `-SkipBuild`를 사용하십시오. `src-tauri/target/<타깃>/release/fitsize.exe`를 사용하며 x64는 해당 파일이 없을 때 `src-tauri/target/release/fitsize.exe`도 확인합니다.

기본 출력 폴더는 `artifacts/windows/`입니다. `-OutputDir`로 변경할 수 있습니다. `SHA256SUMS.txt`에는 해당 명령으로 생성한 설치 파일의 SHA-256을 기록합니다.

### macOS에서 Universal 패키지 생성

```sh
rustup target add x86_64-apple-darwin aarch64-apple-darwin
pnpm exec tauri build --target universal-apple-darwin --bundles "app,dmg"
```

Universal 앱과 DMG는 `src-tauri/target/universal-apple-darwin/release/bundle/`에 저장됩니다.

## 자동 업데이트

v1.0.0부터 앱을 시작하면 백그라운드에서 GitHub의 [최신 버전 정보](https://github.com/stack1245/FitSize/releases/latest/download/latest.json)를 확인합니다. 이때 작업 파일은 전송하지 않습니다. 인터넷에 연결되지 않아도 압축과 변환은 계속 사용할 수 있습니다.

새 버전이 있으면 변경 사항을 읽고 **지금 업데이트** 또는 **나중에**를 선택하세요. 파일 작업이 끝난 후 업데이트를 시작하면 다운로드, 서명과 버전 검증, 설치, 앱 재시작이 자동으로 진행됩니다. 설정에서 현재 버전을 보거나 직접 확인할 수 있습니다. Homebrew 또는 WinGet으로 업데이트하려면 **자동 업데이트 확인**을 끄고 패키지 관리자를 사용하세요. 이전 버전에는 자동 업데이트 기능이 없으므로 위 설치 파일로 한 번 업그레이드하세요.

## GitHub Actions 릴리스

[Release 워크플로](.github/workflows/release.yml)는 `v*` 태그 푸시 또는 Actions의 **Run workflow**로 시작합니다. 세 작업은 독립적으로 실행됩니다. 실행 결과의 Artifacts에서 `FitSize-windows-x64`, `FitSize-windows-arm64`, `FitSize-macos-universal`을 내려받습니다. Windows 작업은 ISCC.exe가 없으면 Chocolatey로 Inno Setup을 설치합니다. 각 아키텍처의 설치 EXE와 SHA256SUMS.txt를 업로드합니다. macOS 작업은 lipo로 두 아키텍처를 확인하고 ditto로 앱 번들을 압축합니다. 태그가 앱 버전과 일치하고 세 빌드가 모두 통과하면 Windows 설치 파일 2개와 macOS DMG·ZIP·업데이트용 FitSize-macos-universal.app.tar.gz, 업데이트 서명(.sig) 3개, latest.json, SHA256SUMS.txt를 게시합니다. 설치 파일 이름은 고정하고 업데이트 정보에는 버전별 태그 URL을 사용합니다. 수동 실행은 빌드 검증만 수행합니다.

| GitHub Actions 시크릿 | 적용 조건 |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | 태그 게시 단계에서만 사용합니다. 서명할 수 없으면 게시를 중단합니다. |
| `APPLE_CERTIFICATE` (Base64 인코딩한 Developer ID Application .p12), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` | 세 값이 모두 있으면 개발자 인증서로 서명합니다. 빠진 값이 있으면 서명과 공증을 생략합니다. |
| `APPLE_ID`, `APPLE_PASSWORD` (앱 전용 암호), `APPLE_TEAM_ID` | 서명 정보가 완전하고 위 세 값도 있으면 공증을 요청합니다. |

시크릿 값 자체가 잘못됐거나 인증서가 만료된 경우에는 오류를 표시합니다. [Tauri Windows 패키징](https://v2.tauri.app/distribute/windows-installer/)과 [macOS 서명](https://v2.tauri.app/distribute/sign/macos/) 안내도 참고하십시오.

### 업데이트 설치 방식

[Tauri updater](https://v2.tauri.app/plugin/updater/)의 [2.14.1 구현](https://docs.rs/tauri-plugin-updater/2.14.1/src/tauri_plugin_updater/updater.rs.html)에서 download()는 파일과 서명된 버전을 검증합니다. Windows 기본 EXE 설치 경로는 NSIS용 /UPDATE 옵션을 추가하므로 FitSize는 검증된 바이트만 임시 EXE로 기록하고 [Inno Setup 옵션](https://jrsoftware.org/inno-setup/documentation/topic_setupcmdline.htm) `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /FITSIZEUPDATE=1`로 실행합니다. 설치 성공 후 Inno Setup이 앱만 다시 시작합니다. macOS에서는 updater가 Universal 앱을 교체한 뒤 앱이 재시작됩니다. 업데이트 서명은 Apple의 코드 서명이나 공증과 별개입니다.

## 라이선스 및 저작권

Copyright © 2026 stack1245. All rights reserved.

공식 배포본은 개인 용도와 조직 내부 업무에 무료로 사용할 수 있습니다. 자세한 조건은 [FitSize 사용 허가서](LICENSE.md)를 참고하십시오.
