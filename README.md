# 토스 프론트 1.5 펌웨어 도구

토스 프론트 1.5세대(Sunmi **PLF02WH**, Rockchip RK3399, 순정 Android 11)에 **LineageOS 23.2** (+ Magisk) 를 쉽게 설치하는 프로그램입니다.
번호 메뉴 화면에서 진행 절차를 **Enter** 로 차례대로 진행하거나, 원하는 단계만 번호로 골라 실행할 수 있습니다. 언제든 순정으로 되돌릴 수 있습니다.

테스트된 환경
- 펌웨어 799

| 설치되는 것 | 실행 |
|---|---|
| LineageOS 23.2 (Android 16) GSI. **Magisk 판**(최신 Magisk, 루팅 숨기기 자동 설정 + 빌드 때 골라 넣는 모듈·앱: 최신 microG, 스피커 잡음 수정, 검은 화면 백라이트 끄기, 최신 Shizuku Next) 또는 vanilla 판(루트 없음). 구글 앱(GApps) 없음 | [Releases](../../releases) 에서 받기 |

> **PLF00WH(1세대)와 2세대에는 쓰지 마세요.** 이 프로젝트는 어떠한 보증도 하지 않습니다. 데이터 손실·부팅 실패·기기 손상의 책임은 사용자에게 있습니다.

## 준비물

- PC: Linux 또는 Windows (x86-64), 여유 공간 약 25 GB
- Micro USB(5핀) **데이터** 케이블 (충전 전용 케이블은 인식되지 않습니다)
- 기기 전원 어댑터, 금속 핀셋 (필요할 때만)
- 이 프로그램: [Releases](../../releases) 에서 Linux 는 `1p5-lineageos-linux-x86_64`, Windows 는 `1p5-lineageos-windows-x86_64.exe` 하나만 받으면 됩니다 (설치 필요 없음).

그 밖의 도구(rkdeveloptool, android-tools, RKDevTool, Python 등)는 필요 없습니다. 필요한 파일은 프로그램이 `downloads/` 에 받고 SHA-256 으로 확인합니다.

## 사용법

1. 받은 파일을 빈 폴더에 두고 실행합니다: Linux `chmod +x 1p5-lineageos-linux-x86_64 && ./1p5-lineageos-linux-x86_64`, Windows 는 `.exe` 더블클릭. 필요한 폴더(downloads/, backup/, output/)는 실행 파일 옆에 만들어집니다.
2. 첫 화면에서 **Enter** 를 누르면 아직 끝나지 않은 첫 단계가 실행됩니다. 단계 번호(숫자 키, Enter 없이)를 누르면 그 단계의 설명이 나오고 **1**(실행)로 그 단계만 실행합니다. **0** 은 뒤로·취소·종료입니다. 실행 중 중단은 Esc 또는 Ctrl+C (확인 후 안전한 지점에서 멈춤).
   - 준비 → 기기 연결 → 백업 → 빌드(Magisk / vanilla 고르기, Magisk 판은 넣을 모듈·앱 고르기, GSI·Magisk 등 내려받기) → 설치
3. 백업 단계는 기기 전체를 `backup/` 에 저장합니다. **이 폴더는 순정으로 돌아가는 유일한 수단입니다.** 다른 곳에도 복사해 두고, 다른 사람과 공유하지 마세요.
4. 설치 단계에서 확인 문구(`FLASH`)를 입력하면 기록하고, 다시 읽어 확인한 뒤 재부팅합니다.

되돌리기: 도구의 **순정으로 되돌리기**. 부팅이 안 될 때는 **부팅 문제 진단** 으로 원인을 볼 수 있습니다.

- Linux: USB 권한이 없으면 실행하는 동안만 임시 규칙을 추가합니다(sudo, 끝나면 자동 삭제). 시스템 설정은 영구적으로 바꾸지 않습니다.
- Windows: 처음 한 번 WinUSB 드라이버가 필요합니다. 프로그램이 Zadig 를 받아 실행하고 방법을 안내합니다.

## 폴더

```text
.github/                Release 빌드 (main 브랜치에 push 할 때)
src/                    프로그램 소스 (build/ 이미지 만들기, device/ USB·백업·복구, format/ GPT·super·ext4·boot.img·AVB, ui.rs 화면)
src/i18n/ko.ftl         화면 문구 (다른 언어는 같은 폴더에 복사해 번역)
data/                   기기에 들어가는 부팅 스크립트·Magisk 모듈
tests/                  테스트
downloads/              내려받은 파일·도구 (자동)
backup/                 기기 백업 (자동, 비공개)
output/                 빌드 결과, 진단, 로그 (자동)
```

이미 Magisk 가 있는 기기에는 Magisk 앱 → 모듈 → 저장소에서 설치 로 `output/<빌드>/modules/*.zip` 모듈을 넣을 수 있습니다.

문제가 생기면 `output/logs/` 의 로그 파일을 첨부해 주세요. 개발자용 설명은 [AGENTS.md](AGENTS.md), 출처는 [NOTICE.md](NOTICE.md).
