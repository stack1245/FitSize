# FitSize

목표 용량을 지정해 영상·이미지·PDF를 로컬에서 압축하거나 변환합니다. 원본은 서버로 보내지 않습니다.

## 지원 플랫폼

| 운영체제 | 빌드 타깃 | 배포 파일 |
| --- | --- | --- |
| Windows 10/11 x64 | `x86_64-pc-windows-msvc` | Inno Setup 설치 EXE |
| Windows 10/11 ARM64 | `aarch64-pc-windows-msvc` | Inno Setup 설치 EXE |
| macOS 11.0 이상, Intel 및 Apple Silicon | `universal-apple-darwin` | DMG, FitSize.app.zip |

Windows는 WebView2 Runtime이 필요합니다. 시스템 종류에 따라 x64 또는 ARM64 설치 파일을 선택하십시오. macOS에서는 DMG를 열고 FitSize.app을 응용 프로그램 폴더로 옮기거나 ZIP을 풀어 사용합니다. 서명·공증되지 않은 시험 빌드는 Gatekeeper에서 실행을 제한할 수 있습니다. 각 OS에서 사용할 수 있는 외부 엔진과 패키지 관리자의 최소 버전은 별도입니다.

### Windows 설치와 업그레이드

`FitSize_<버전>_x64-setup.exe` 또는 `FitSize_<버전>_arm64-setup.exe`를 실행합니다. 기본 설치 위치는 `%LOCALAPPDATA%\Programs\FitSize`이며 관리자 권한이 필요 없습니다. 바탕화면 바로가기와 탐색기 우클릭 메뉴는 선택 사항입니다. 우클릭 메뉴는 현재 사용자의 HKCU에 등록되며 앱 설정에서 변경할 수 있습니다. 제거할 때 해당 메뉴도 정리합니다.

설치 프로그램은 WebView2가 없으면 Microsoft의 [런타임 다운로드](https://developer.microsoft.com/microsoft-edge/webview2/)를 안내합니다. 같은 사용자가 다음 버전의 Inno Setup 설치 파일을 실행하면 고정 AppId를 기준으로 업데이트합니다. 이전 설치 방식으로 설치한 경우에는 기존 앱을 먼저 제거하고 새 설치 파일을 실행하십시오.

## 사용

- 1 MB는 1,000,000바이트입니다. 5·10·25 MB 또는 0.1~5000 MB를 지정합니다. 이미 제한 이하면 원본을 유지합니다. 변환과 병합은 별도로 실행합니다.
- 기본 저장 위치는 원본 폴더입니다. 설정에서 변경할 수 있습니다. 같은 이름이 있으면 `_fit`, `_fit_2` 순으로 새 이름을 정합니다. 결과가 제한을 초과하면 저장하지 않습니다.
- 영상은 MP4(H.264, 오디오가 있으면 AAC)로 출력합니다. Windows는 NVENC, QSV, AMF 순서로, macOS는 VideoToolbox를 먼저 시도합니다. 하드웨어 인코더가 실패하면 x264 2-pass로 처리합니다. 예상 영상 비트레이트가 150 kbps 미만이면 실행 여부를 묻습니다.
- JPG, PNG, WebP를 서로 변환합니다. JPEG 변환 시 투명한 곳은 흰색으로 채웁니다. HEIC/HEIF는 설치한 FFmpeg가 디코딩할 수 있는 파일만 처리합니다. 정지 이미지 기준입니다.
- PDF 병합은 목록 순서를 따릅니다. 드래그나 화살표로 순서를 바꿉니다. qpdf는 무손실 재압축 및 병합에 쓰고 Ghostscript는 내장 이미지의 용량을 줄일 때 씁니다. PDF의 구조와 이미지 비중에 따라 압축 효과가 작거나 파일이 커질 수 있습니다.
- Windows에서는 앱 설정에서 탐색기 우클릭 메뉴를 등록합니다. Windows 11에서는 ‘더 많은 옵션 표시’ 아래에 나올 수 있습니다. 앱을 이동하거나 제거하기 전에 해제하십시오. 자동 복사는 마지막 완료 파일을 클립보드에 남깁니다.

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

Ghostscript가 필요하면 [공식 다운로드](https://ghostscript.com/releases/gsdnld.html)에서 운영체제와 호환되는 빌드를 선택하십시오. 특히 Windows 10 ARM64에서 x64 전용 엔진을 사용할 수 없는 경우 PDF 병합과 무손실 압축에는 ARM64용 qpdf를 사용합니다. 실행 파일이 있는 폴더를 PATH에 추가하십시오. 앱은 Program Files 아래의 표준 설치 폴더도 확인합니다.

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

## GitHub Actions 릴리스

[Release 워크플로](.github/workflows/release.yml)는 `v*` 태그 푸시 또는 Actions의 **Run workflow**로 시작합니다. 세 작업은 독립적으로 실행됩니다. 실행 결과의 Artifacts에서 `FitSize-windows-x64`, `FitSize-windows-arm64`, `FitSize-macos-universal`을 내려받습니다. Windows 작업은 ISCC.exe가 없으면 Chocolatey로 Inno Setup을 설치합니다. 각 아키텍처의 설치 EXE와 SHA256SUMS.txt를 업로드합니다. macOS 작업은 lipo로 두 아키텍처를 확인하고 ditto로 앱 번들을 압축합니다. GitHub Release 게시 단계는 없습니다.

| GitHub Actions 시크릿 | 적용 조건 |
| --- | --- |
| `APPLE_CERTIFICATE` (Base64 인코딩한 Developer ID Application .p12), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` | 세 값이 모두 있으면 개발자 인증서로 서명합니다. 빠진 값이 있으면 서명과 공증을 생략합니다. |
| `APPLE_ID`, `APPLE_PASSWORD` (앱 전용 암호), `APPLE_TEAM_ID` | 서명 정보가 완전하고 위 세 값도 있으면 공증을 요청합니다. |

시크릿 값 자체가 잘못됐거나 인증서가 만료된 경우에는 오류를 표시합니다. [Tauri Windows 패키징](https://v2.tauri.app/distribute/windows-installer/)과 [macOS 서명](https://v2.tauri.app/distribute/sign/macos/) 안내도 참고하십시오.
