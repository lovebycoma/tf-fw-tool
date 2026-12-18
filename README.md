> [!CAUTION]
> **면책 조항:** 이 프로젝트는 개인이 만든 비공식 도구이며, 토스(비바리퍼블리카)·Sunmi와 관계가 없습니다. 어떠한 보증도 하지 않으며, 이 도구를 써서 생기는 데이터 손실, 부팅 실패, 기기 손상, 보증·계약상 불이익의 책임은 모두 사용자에게 있습니다. 토스 프론트 **1.5세대(PLF02WH) 전용**입니다. 1세대(PLF00WH)와 2세대에는 쓰지 마세요.

<div align="center">

# 토스 프론트 1.5 펌웨어 도구

토스 프론트 1.5세대에 LineageOS 23.2를 올리는 실행 파일 하나.

</div>

&nbsp;

| | |
| --- | --- |
| 대상 기기 | 토스 프론트 1.5세대 (Sunmi PLF02WH, RK3399, 순정 Android 11) |
| 설치되는 OS | LineageOS 23.2 (Android 16) GSI — Magisk 판 또는 vanilla 판. GApps 없음 |
| PC | Linux 또는 Windows (x86-64), 여유 공간 약 25 GB |
| 필요한 것 | Micro USB(5핀) 데이터 케이블, 기기 전원 어댑터, 금속 핀셋(필요할 때만) |

rkdeveloptool, android-tools, Python 같은 다른 도구는 필요 없습니다. 필요한 파일은 프로그램이 `downloads/`에 받고 SHA-256으로 확인합니다.

## 목차

- [설치](#설치)
- [단계](#단계)
- [Magisk 판](#magisk-판)
- [되돌리기와 진단](#되돌리기와-진단)
- [문제 해결](#문제-해결)
- [제약](#제약)
- [동작 방식](#동작-방식)
- [개발](#개발)
- [라이선스와 출처](#라이선스와-출처)

## 설치

1. [Releases](../../releases/latest)에서 파일 하나를 받아 빈 폴더에 둡니다.
   - Linux: `1p5-lineageos-linux-x86_64`
   - Windows: `1p5-lineageos-windows-x86_64.exe`
2. 실행합니다. Windows는 더블클릭, Linux는:

   ```sh
   chmod +x 1p5-lineageos-linux-x86_64
   ./1p5-lineageos-linux-x86_64
   ```

3. 첫 화면에서 **Enter**를 누르면 아직 끝나지 않은 다음 단계가 실행됩니다. 화면 안내대로 단계마다 Enter를 누릅니다.

`downloads/`, `backup/`, `output/` 폴더는 실행 파일 옆에 만들어집니다.

| 키 | 동작 |
| --- | --- |
| Enter | 다음 단계 실행 |
| 숫자 | 그 단계의 설명 보기 |
| 1 | 설명 화면에서 그 단계만 실행 |
| 0 | 뒤로, 취소, 종료 |
| Esc, Ctrl+C | 실행 중 중단 (안전한 지점에서 멈춤) |

단계는 따로 실행할 수 있습니다. 앞 단계의 결과는 디스크에서 찾아 쓰고, 이미 받거나 만든 것은 다시 하지 않습니다.

## 단계

| 단계 | 동작 | 기기 |
| --- | --- | --- |
| 1. 준비 | RAM Loader를 받습니다. | 불필요 |
| 2. 기기 연결 | 기기를 MaskROM + RAM Loader 상태로 연결합니다. eMMC에는 쓰지 않습니다. | 필요 |
| 3. 백업 | eMMC 전체를 `backup/<시각>/`에 저장합니다. | 필요 |
| 4. 빌드 | 종류(Magisk / vanilla)를 고르고, 최신 GSI·Magisk를 받아 백업의 순정 vendor와 합쳐 `output/`에 만듭니다. | 불필요 |
| 5. 설치 | `FLASH`를 입력하면 기기에 쓰고, 다시 읽어 확인한 뒤 재부팅합니다. | 필요 |

### 기기 연결

1. 기기의 전원 케이블을 뽑습니다.
2. 아래 덮개를 열고 Micro USB 데이터 케이블로 기기와 PC를 연결합니다. 뒤쪽 USB-C는 전원용입니다.
3. 둘 중 한 방법으로 켭니다.
   - **A. 초기화 버튼:** 덮개 안의 초기화 버튼을 누른 채로 전원 케이블을 꽂습니다.
   - **B. BOOT 패드:** PSAM 카드 슬롯 사이 금색 패드 두 개(왼쪽 VCC_1V8, 오른쪽 BOOT)를 금속 핀셋으로 이은 채로 전원 케이블을 꽂고, 화면의 상태가 바뀌면 뗍니다.
4. 전원 버튼에 불이 들어오고 화면이 검은 채면 정상입니다. 인식되면 자동으로 넘어갑니다.

> [!IMPORTANT]
> 펌웨어 799는 A로 들어가지 않습니다. 초기화·데이터 삭제 화면이 뜨면 아무것도 누르지 말고 전원을 뽑은 뒤 B를 쓰세요. B에서 VCC_1V8이 다른 곳(GND 등)에 닿으면 전원 단락입니다.

- Linux: USB 권한이 없으면 실행하는 동안만 쓰는 udev 규칙을 추가합니다(sudo, 종료 시 삭제).
- Windows: 처음 한 번 WinUSB 드라이버가 필요합니다. 프로그램이 Zadig를 받아 실행하고 방법을 안내합니다.

### 백업

userdata(약 12 GB)는 뺄 수 있습니다. 빼도 순정 복구는 되며, 그때는 공장 초기화 상태로 돌아갑니다.

> [!WARNING]
> `backup/`이 순정으로 돌아가는 유일한 수단입니다. 다른 곳에도 복사해 두세요. eMMC 전체(userdata를 넣었다면 개인 데이터 포함)가 들어 있으므로 공유하거나 이슈에 올리지 마세요.

### 설치

기기의 앱과 데이터가 모두 지워집니다. 부트로더는 건드리지 않습니다. 첫 부팅은 5~10분 걸립니다(/data 포맷).

## Magisk 판

최신 Magisk로 루팅하고 루팅 숨기기를 설정한 상태로 설치됩니다.

- 첫 부팅 뒤 Magisk 앱이 자동으로 설치됩니다.
- Zygisk와 DenyList가 켜져 있습니다. 루트 권한을 준 앱 외에는 모든 앱이 DenyList에 들어가고, 새 앱은 30초마다 확인해 추가합니다.
- 루트가 필요한 앱은 Magisk 앱 → DenyList 설정에서 빼면 루트를 요청할 수 있습니다.
- Magisk 앱을 숨기려면 Magisk 앱 → 설정 → '앱 숨기기'.

빌드할 때 아래 항목을 숫자 키로 고릅니다. 처음에는 전부 선택되어 있고, 이후에는 직전 빌드의 선택이 기본값입니다. 고른 것만 받습니다.

| 이름 | 종류 | 동작 |
| --- | --- | --- |
| microG | 모듈, 최신 릴리스 | GApps 없이 구글 서비스(푸시, 위치, 계정)를 대신합니다. microG 설정 → 자체 점검에서 확인. |
| 스피커 잡음 수정 | 모듈 | 소리가 끝난 뒤 약 3초간 나는 잡음을 없앱니다(오디오 출력 대기 3초 → 0.3초). |
| 검은 화면 백라이트 끄기 | 모듈 | 화면 전체가 검정이면 백라이트를 끄고, 내용이 나타나면 다시 켭니다. |
| Shizuku Next | 앱, 최신 릴리스 | 루트 권한이 미리 허락된 상태로 설치됩니다. 앱에서 루트로 '시작'을 한 번 누릅니다. |

- 모듈은 첫 부팅부터 적용됩니다. Magisk 앱 → 모듈에서 끄거나 지울 수 있습니다.
- 모듈 설정 파일: 기기의 `/data/adb/plf/` (`audio-fix.conf`, `black-backlight.conf`)
- 다른 Magisk 기기에는 `output/<빌드>/modules/*.zip`을 Magisk 앱 → 모듈 → 저장소에서 설치로 넣을 수 있습니다.

## 되돌리기와 진단

첫 화면의 도구 목록에 있습니다. 부팅되지 않는 기기에서도 동작합니다.

**순정으로 되돌리기** — 백업으로 파티션 표, super, boot, recovery, vbmeta, dtbo, misc, metadata, security를 되돌리고 userdata를 비웁니다. 백업에 userdata가 있으면 그것도 되돌릴 수 있습니다. 확인 문구는 `RESTORE`입니다.

**부팅 문제 진단** — 읽기만 합니다. 부팅 진행 상황(1단계 마운트, /data 포맷), 설치된 빌드, 순정 recovery 로그(last_kmsg)를 `output/diag/`에 저장합니다. last_kmsg를 남기려면 재부팅 순간 초기화 버튼을 눌러 순정 recovery에 들어갔다가(데이터 삭제 선택 금지) 재부팅으로 나온 뒤, 전원을 뽑고 진단을 실행합니다.

## 문제 해결

| 증상 | 조치 |
| --- | --- |
| 기기가 인식되지 않음 | 데이터 케이블인지 확인합니다(같은 케이블로 다른 Micro USB 기기가 잡히는지). 허브·전면 포트 대신 본체 뒤쪽 포트(USB 2.0 권장)에 직접 꽂습니다. 전원을 완전히 뽑고 다시 하거나 방법 B를 씁니다. |
| 초기화·데이터 삭제 화면이 뜸 | 아무것도 누르지 말고 전원을 뽑은 뒤 방법 B. |
| 15분이 지나도 부팅되지 않음 | 부팅 문제 진단, 또는 순정으로 되돌리기. |
| Magisk 판 문제 | 기기에서 `dmesg \| grep plf-magisk`, `/data/adb/plf/`, `/cache/magisk.log` 확인. |

이슈에는 `output/logs/`의 로그와 `output/diag/`의 진단 결과를 첨부해 주세요.

## 제약

- **GApps 미포함.** 기기 성능 때문입니다. 필요하면 Magisk 판에 microG를 넣습니다.
- **LineageOS 24(Android 17) 불가.** 순정 vendor는 Android 11(SELinux 30.0)인데 Android 17 GSI에는 30.0 매핑과 VNDK v30이 없습니다. 실기기에서 init 실패를 확인했습니다.
- **ext4 GSI만 가능.** 순정 4.19 커널에 EROFS가 없습니다.
- **userdata 감소.** GSI(2.73 GB)가 순정 super(2 GiB)에 들어가지 않아 super를 약 3 GiB로 키우고 그만큼 userdata가 줄어듭니다. 되돌리면 원래대로 돌아옵니다.

## 동작 방식

순정 커널, vendor, odm은 백업에서 그대로 가져오고 system만 GSI로 바꿉니다.

- **GSI 확인:** `mapping/30.0.cil`과 VNDK v30이 없는 GSI는 빌드하지 않습니다.
- **잠금 해제:** 순정 799는 U-Boot 잠금과 dm-verity가 켜져 있습니다. vbmeta flags=1(로컬 키로 서명), boot ramdisk·vendor fstab의 검증 옵션 제거, security 파티션 비우기(U-Boot가 잠금 상태를 읽지 못하면 잠기지 않은 것으로 봄)로 해제합니다.
- **super 확장:** 기기의 GPT를 고쳐 super를 키웁니다.
- **Magisk:** boot_patch.sh와 같은 작업을 PC에서 합니다. boot 파티션(40 MiB)에 여유가 없어서 Magisk 앱·실행 파일과 고른 모듈·앱은 super 안의 `plf_magisk` 파티션에 넣고, 첫 부팅 때 기기 스크립트가 꺼내 설정합니다.
- **외부 도구 없음:** GPT, super(liblp), ext4, boot.img, vbmeta(AVB)를 Rust로 구현했습니다.

| 안전장치 | 내용 |
| --- | --- |
| 부트로더 | eMMC의 idbloader, uboot, trust는 쓰지 않습니다. 읽기·쓰기는 RAM에 올린 Loader로만 합니다. |
| 기록 검증 | 쓴 내용은 모두 다시 읽어 SHA-256으로 비교합니다. 기록 중에는 중단하지 않습니다. |
| 확인 문구 | 설치는 `FLASH`, 복구는 `RESTORE`를 입력해야 씁니다. |
| 백업 대조 | GPT 디스크 GUID와 파티션 배치가 다른 기기의 백업은 거부합니다. |
| 다운로드 | Magisk, microG, Shizuku Next는 GitHub가 제공하는 SHA-256으로, 나머지는 코드에 고정된 SHA-256으로 확인합니다. |
| PC | 시스템 설정을 영구적으로 바꾸지 않습니다. |
| 네트워크 | GitHub 릴리스 확인과 파일 다운로드에만 씁니다. 기기·사용자 정보는 보내지 않습니다. |

프로그램을 지우려면 실행 파일과 `downloads/`, `output/`, `.work/`를 지웁니다. `backup/`은 순정 복구가 더 필요 없을 때만 지웁니다.

## 개발

```sh
cargo build --release
cargo test --release
```

Rust 1.93 이상. 구조와 기기 관련 사실은 [AGENTS.md](AGENTS.md), 남은 작업은 [TODO.md](TODO.md). 화면 문구는 [src/i18n/ko.ftl](src/i18n/ko.ftl)에 있으며, 같은 폴더에 `<언어 코드>.ftl`로 복사해 번역하면 다른 언어를 추가할 수 있습니다.

## 라이선스와 출처

코드는 [MIT](LICENSE). 내려받는 파일(LineageOS GSI, Magisk, microG, Shizuku Next, RAM Loader, Zadig)은 각자의 라이선스를 따릅니다. 참고 자료와 출처는 [NOTICE.md](NOTICE.md).
