# AGENTS.md — 이 저장소에서 일하는 에이전트·개발자용 안내

토스 프론트 1.5 (Sunmi **PLF02WH**, RK3399, 순정 Android 11) 에 **LineageOS 23.2 (+ Magisk)** 를
"누구나 쉽게" 설치하는 Rust TUI 도구 (실행 파일 `1p5-lineageos`, GitHub 저장소 이름 `tf-fw-tool`). 사용자는 GitHub Releases 의 실행 파일 하나(Linux `1p5-lineageos-linux-x86_64`, Windows `1p5-lineageos-windows-x86_64.exe`)만 받아 실행한다. 개발은 `cargo run --release`.
화면은 페이지식 번호 메뉴(crossterm, 전체 화면 TUI 아님)다: 첫 화면의 **진행 절차**(번호 붙은 단계 + 도구)에서 숫자 키 하나로 단계 화면(설명 + `1` 실행 / `0` 뒤로)을 열고,
`Enter` 는 순서상 아직 끝나지 않은 첫 단계를 실행한다. 실행 기록은 일반 터미널 출력(스크롤백)이고, 질문은 그 자리에 번호 선택(숫자 바로), 여러 개 고르기(`[x]` 목록, 숫자 = 켜기/끄기, Enter = 확인) 또는 입력(+Enter)으로 나온다. 별도 문서는 없다 — **설명은 화면 문구(src/i18n/ko.ftl)가 전부**다.

## 구조

```text
Cargo.toml        패키지 하나 (tf-lineageos: lib + 실행 파일 1p5-lineageos)
src/main.rs       진행 절차(단계·도구 목록, 설치 흐름 flash). 나머지는 전부 lib(src/lib.rs) 모듈
src/build/        mod.rs(GSI·이미지 만들기, 7z 풀기, RECIPE) magisk.rs(PC 에서 Magisk 넣기) github.rs(최신 릴리스 받기, digest 확인)
                  modules.rs(내장 모듈 zip) microg.rs(microG 모듈) apps.rs(고를 수 있는 앱: Shizuku Next) fstab.rs(vendor/ramdisk fstab 규칙)
                  mod.rs 의 Extra = 빌드 때 고르는 모듈·앱 목록
src/device/       mod.rs(연결: MaskROM+RAM Loader 준비, Linux 임시 udev, Windows Zadig; write_verify, 백업, 복구,
                  Device = 단계 사이 연결 보관: 없으면 자동 연결, 기기 오류 나면 버림; choose_backup)
                  usb.rs(rockusb, nusb, 자체 시간제한 전송. 모드 판별은 bcdUSB bit0 (1=Loader, 0=MaskROM), 명령 안 보냄)
                  diag.rs(부팅 진단, 읽기 전용)
src/format/       gpt.rs(읽기·super 키우기·같은 디스크 판정) lp.rs(super, liblp v10.0 읽기/쓰기 = lpunpack/lpmake)
                  ext4.rs(읽기 전용 + "같은 크기 파일 덮어쓰기", debugfs 대체) bootimg.rs(boot.img v0-2, newc cpio, gzip)
                  avb.rs(vbmeta 생성·서명(SHA256_RSA4096)·파싱, avbtool 대체)
src/ui.rs         화면 런타임(번호 메뉴, crossterm): App<S>{steps, tools} → Step::run(&Ctx, &mut S) 를 스레드에서. Ctx = 로그·진행률·질문·패널·suspend.
                  S(앱 상태)는 단계 사이 결과(연결된 기기, 백업, 빌드 …)를 담는다. headless() 는 테스트용
src/i18n.rs       key = value 언어 파일, 한국어 내장, tr!() 매크로
src/i18n/ko.ftl   화면 문구 전부 (유일한 언어 파일, 다른 언어는 같은 폴더에 <코드>.ftl 로 복사해 번역)
src/download.rs   고정 SHA-256 다운로드 (이어받기), downloads/ 에만
src/pins.rs       기기 고정값 (RAM Loader, Zadig, KNOWN_LAYOUT, 순정 super 크기)
src/paths.rs host.rs fmt.rs hash.rs   폴더 구조, 호스트(USB 권한·드라이버·여유 공간), 표시 형식, SHA-256
data/magisk/      plf.rc, plf-boot.sh, plf-hide.sh (ramdisk overlay.d 에 들어가는 부팅 스크립트, 바이너리에 내장)
data/modules/     plf-audio-fix, plf-black-backlight (Magisk 판에 고를 수 있는 모듈, 직접 만든 것, 바이너리에 내장)
tests/            artifacts.rs(예전 도구 결과와 바이트 비교) i18n_keys.rs(ko.ftl 형식·빠진 키·안 쓰는 키)
src/terminal.rs   터미널 없이 열면(파일 관리자에서 더블클릭) 기본 터미널로 다시 실행, 오류로 끝나면 Enter 까지 창 유지
.github/workflows/release.yml  main 에 push 할 때만: 검사 + Linux(musl 정적)·Windows 빌드 + Release v<버전> (버전당 한 번)
```

실행 중 만드는 폴더 (git 제외): `downloads/`(외부 파일·도구 **전부** 여기), `backup/`(기기 백업, 비공개),
`output/`(빌드 `lineageos-<버전>-<종류>-<시각>/` — 같은 백업의 예전 빌드는 지움, Magisk 판은 `modules/<id>.zip`(Magisk 앱 설치용) 포함;
`diag/<시각>/` 최근 5개; `logs/` 단계를 처음 실행할 때 만들고 최근 20개; `avb-key.pem`), `.work/`(임시).
`tests/data/`(git 제외) 는 바이트 비교용 예전 도구 빌드. 루트는 `paths::get()` 이 찾는다.

## 기기 사실 (실기기에서 확인한 것 — 바꾸기 전에 반드시 고려)

- 대상은 PLF02WH 만. 파티션 표는 `pins::KNOWN_LAYOUT`. 항상 기기 자신의 GPT 를 우선한다.
- 순정 빌드 799: U-Boot 가 잠금 + dm-verity enforcing. 해결: vbmeta flags=1(로컬 키 서명) + boot ramdisk fstab 수정 +
  **security 파티션 비우기**(U-Boot: "Can't read lock state, assume unlocked"). 799 는 초기화 버튼 Loader 진입이 안 돼
  MaskROM(BOOT ↔ VCC_1V8 패드) 으로만 들어간다. 연결 안내는 두 방법(초기화 버튼 / 패드)을 Type 구분 없이 보여 준다.
- 순정 Loader(U-Boot rockusb)는 일부 영역을 0xCC 로 돌려준다 → Loader 모드면 Go Maskrom 후 `rk3399_loader_v1.30.130.bin` 을
  RAM 에 올려서만 읽고 쓴다. eMMC 의 부트로더(idbloader/uboot/trust)는 설치 때 절대 쓰지 않는다.
- MaskROM bootrom 은 RAM Loader 전에는 bulk 명령에 답하지 않는다(무한 대기) → 모드 판별은 설명자로만.
- 순정 vendor SELinux 30.0 (Android 11). GSI 에 `mapping/30.0.cil` 과 `com.android.vndk.v30.apex` 가 없으면 init 실패 →
  빌드가 둘 다 확인해 거부한다. Android 16 GSI 라도 빌드마다 다르다:
  MisterZtr 23.2 (2026-05-24, "Android 11 vendor 지원") 는 28.0~34.0 매핑·VNDK v28~v34 를 넣어 두었다(확인함).
  **Android 17(LineageOS 24) 은 매핑 31.0~, VNDK v31~ 뿐**이라 불가(실기기 init 실패 + eyzner 24.0-20261029 ext4 확인).
  Sminho/LineageOS-23.2-for-Toss-Device 는 순정 대신 LineageOS 20(Android 13) vendor + Magisk boot 를 써서 23.2 를 올린다 —
  출처가 불분명한 커뮤니티 이미지라 쓰지 않는다(그 vendor(33.0)라면 Android 17 도 매핑상 가능하지만 같은 이유로 보류).
- **LineageOS 23.2 (MisterZtr VANILLA EXT4) 가 순정 vendor·커널로 실기기 부팅·동작 확인**(2026-12).
- Magisk 판 (build/magisk.rs, boot_patch.sh 와 같은 결과를 Rust 로): ramdisk 에 magiskinit·magisk.xz·init-ld.xz·.backup(init.xz, .rmlist, .magisk:
  KEEPVERITY/KEEPFORCEENCRYPT=true — fstab 은 우리가 이미 고침, PREINITDEVICE=userdata — 암호화 안 된 ext4 /data 라 Magisk 도 그걸 고름).
  boot 파티션 40 MiB 에 순정 boot 가 37.5 MiB 라 APK·/data/adb/magisk 실행 파일(약 14 MB)은 super 의 논리 파티션 **plf_magisk**
  (첫 4 KiB 목록 + 4 KiB 정렬 파일, sha256)에 넣는다 — 1단계 init 이 super 의 모든 논리 파티션을 dm 으로 연결한다.
  overlay.d/plf.rc 가 init.rc 끝(Magisk rc 보다 앞)에 붙어 post-fs-data 에 plf-boot.sh: /data/adb/magisk 채우기(앱의 '추가 설정' 대신),
  첫 부팅 때 `magisk --daemon` + `--sqlite` 로 zygisk=1·denylist=1, 매 부팅 resetprop 으로 ro.debuggable·build type/tags·verifiedboot
  속성을 순정처럼. boot_completed 에 plf-hide.sh: Magisk 앱(+ 고른 앱)을 한 번 설치(pm install, stdin), 30초마다 루트 허락받지 않은 사용자 앱을
  DenyList 에 추가(사용자가 뺀 앱은 기록해 두고 다시 넣지 않음). Magisk v31 은 stub 자동 설치가 없어 앱은 우리가 깐다.
  init 이 실행하는 스크립트는 MAGISKTMP(magisk_file 라벨)의 `#!/system/bin/sh` 파일 — magisk 도메인은 permissive.
- Magisk 판 추가 항목 (build::Extra): 빌드 단계에서 종류(Magisk) 다음에 `ctx.choose_many` 로 고른다(숫자 = 켜기/끄기, 기본 = 지난번 Magisk 판
  manifest 의 `modules=`·`apps=`, 처음이면 전부). 고른 것만 받고(안 고른 microG·Shizuku 는 내려받지 않음) 고른 목록은 Addons::key 에 들어가
  다른 선택이면 캐시를 쓰지 않는다. vanilla 판은 부팅 스크립트가 없어 고르지 않는다.
- 모듈 (build/modules.rs, 파일은 data/modules/): plf_magisk 에 `mod-<id>.zip` 으로 넣고, plf-boot.sh 가 plf_magisk 목록이 바뀌었을 때(첫 부팅·재설치)
  /data/adb/modules/<id> 에 푼다(Magisk 의 post-fs-data 보다 먼저라 첫 부팅부터 적용, 권한·system_file 라벨은 Magisk 앱 설치와 같게).
  사용자가 지운 모듈은 내용이 바뀌기 전엔 다시 넣지 않고, 끈(disable) 모듈은 업데이트해도 꺼진 채로 둔다.
  - plf-audio-fix: 소리 끝난 뒤 ~3초 잡음 = AudioFlinger 출력 대기(ro.audio.flinger_standbytime_ms 기본 3000) 동안 ES8316 드라이버가
    스피커 앰프(spk-con GPIO, mute 때 꺼짐)를 켜 둠. post-fs-data 에 resetprop 300 ms (/data/adb/plf/audio-fix.conf). 실기기 미검증.
  - plf-black-backlight: 화면 전체가 검정이면 /sys/class/backlight/backlight/brightness(0~255) 를 0 으로. screencap 원본을 검정 기준
    파일과 cmp(머리 건너뜀, 알파 ff/00) — 다른 바이트에서 바로 멈춰 보통 화면은 가볍다. 같은 기능의 기존 모듈은 없음(2026-12 조사).
  - plf-microg: microg/GmsCore 최신 릴리스의 공식 APK(com.google.android.gms-*, com.android.vending-*, -hw 제외)를 priv-app 으로
    + privapp/default-permissions/sysconfig XML, lib/arm64 풀어 둠, ro.control_privapp_permissions=log. 서명 스푸핑은 GSI(userdebug)
    services.jar 에 LineageOS 의 microG 전용 스푸핑(isMicrogSigned, fake-signature)이 있어 공식 키 APK 면 된다(확인함, 실기기 미검증).
- 앱 (build/apps.rs): plf_magisk 에 `app-<id>.apk` + `app-<id>.conf`(package=, root=). plf-boot.sh 가 목록이 바뀌었을 때 아직 설치 기록
  (`/data/adb/plf/app-<id>.installed`)이 없는 앱만 `/data/adb/plf/apps/` 로 꺼내고, plf-hide.sh 가 Magisk 앱 다음에 같은 방식(pm install, stdin)으로
  한 번 설치, root=1 이면 `pm list packages -U` 의 uid 로 `magisk --sqlite "REPLACE INTO policies (uid,policy,until,logging,notification) VALUES(uid,2,0,1,1)"`
  (v31.1 db.rs: policy 2 = 허락, until 0 = 영구), 기록하고 APK 삭제. 사용자가 지운 앱은 다시 깔지 않는다. 루트를 받은 uid 라 자동 DenyList 에서도 빠진다.
  - Shizuku Next (rushiranpise/Shizuku-Next, 최신 릴리스 `shizuku-v*-next.apk`, -debug 제외): 패키지 moe.shizuku.privileged.api (원래 Shizuku 와 같음,
    v14.0.46-next APK 확인). 루트만 미리 허락하고 시작은 하지 않는다 — 새로 깐 앱의 시작 방법 기본값이 무선 디버깅(Android 11+)이라
    사용자가 앱에서 루트로 '시작' 을 한 번 눌러야 한다(그 뒤 앱 설정의 부팅 때 자동 시작). 실기기 미검증.
- 순정 커널 4.19 에 EROFS 없음 → ext4 GSI 만. 23.2 GSI(2.73 GB)는 2 GiB super 에 안 들어가 GPT 를 고쳐 super 를 키운다
  (userdata 가 줄어듦, 복구 시 원래대로). resize2fs -M 으로 줄여도 ~100 MB 라 하지 않는다.
- vendor 이미지는 shared_blocks 가 없어 fstab 을 **같은 길이로 패딩해 데이터 블록만** 덮어쓴다(SELinux 라벨 보존).

## 원칙 (사용자 결정)

- GApps 는 넣지 않는다(기기가 느림). microG 는 Magisk 판에서 고를 수 있는 모듈(기본 켬)로 넣는다. 빌드 종류는 Magisk(루팅 + Zygisk·DenyList·속성 숨기기 자동 설정, 기본)와 vanilla 둘.
  LineageOS GSI 는 최신 하나(`build::GSI`, 고정 SHA-256)만 — 갱신할 때 30.0 매핑·VNDK v30·su 없음을 확인하고 RECIPE 를 올린다.
  첫 단계(버전 선택)는 없다: '준비' 는 RAM Loader 만, '빌드' 가 종류를 묻고 GSI·Magisk 를 받아 만든다(같은 조건 빌드가 있으면 건너뜀).
- **Magisk·microG·Shizuku Next 는 항상 최신 정식 릴리스** (build/github.rs): 빌드 때 GitHub API(releases/latest)로 묻고, GitHub 가 주는 asset digest(sha256)로 확인,
  `<apk>.sha256` 을 옆에 남긴다. 오프라인이면 받아 둔 가장 새 APK(sidecar 로 재확인). 새 버전이 나오거나 모듈·앱·고른 목록이 바뀌면(addons_sha256) 캐시된 빌드를 다시 만든다.
- 호스트 시스템을 영구적으로 바꾸지 않는다. 불가피하면 실행 중에만(`/run/udev/rules.d`, 종료 시 `host::cleanup`).
- Python 은 쓰지 않는다. 외부 실행 파일 없이 Linux·Windows 에서 동작.
- 모든 다운로드는 SHA-256 확인 (Magisk·microG·Shizuku Next 는 GitHub digest, 나머지는 코드에 고정). 모든 기기 기록은 다시 읽어 SHA-256 비교(`Session::write_verify`).
- 기기 쓰기 전에는 반드시 `ctx.confirm_word(…, "FLASH"/"RESTORE")`. 다른 기기의 백업은 GPT 디스크 GUID·배치(`same_family`)로 거부.
- 백업 형식(`EFI_part.img`, `<파티션>.img`, `gpt_tail.img`, `SHA256SUMS`, `partitions.tsv`, `info.txt`)은 이전 백업과 호환을 유지한다.
- 빌드 방식이 바뀌면 `build::RECIPE` 를 올린다(캐시된 결과를 다시 쓰지 않게).

## 코드 규칙

- 식별자·주석: 식별자와 주석은 영어. 주석은 간결하게, 코드를 되풀이하지 말고 이유·사실(기기 특성, 형식, 안전)만 짧게.
- 언어 파일로 번역할 수 없는 사용자 문구(module.prop, 기기 쪽 로그)는 영어로 쓴다.
- **사용자에게 보이는 문구는 전부 `tr!("key", args…)` + `src/i18n/ko.ftl`**. 키를 추가·삭제하면 ko.ftl 도 함께 고친다
  (`tests/i18n_keys.rs` 가 빠진 키·안 쓰는 키를 잡는다). 형식 모듈(gpt/lp/ext4/avb/bootimg)의 저수준 오류는 영어 그대로 두고
  상위에서 번역된 context 를 붙인다. 확인 단어(FLASH/RESTORE)는 번역하지 않는다.
- 단계 함수는 `fn(&Ctx, &mut State) -> Result<Vec<String>>` (돌려준 문자열은 결과 줄). **어떤 단계든 단독 실행될 수 있어야 한다**:
  앞 단계 결과가 State 에 없으면 디스크(백업·빌드·캐시)에서 찾거나, 기기는 `Device::with` 가 자동 연결하거나,
  찾을 수 없으면 어느 단계를 먼저 하라는 오류(`ui-need-*`)를 낸다. 캐시(build RECIPE, 받아 둔 파일)로 반복 실행을 빠르게 한다.
- 오래 걸리는 반복에서 `ctx.check()?`(중단 지점), 진행률은 `ctx.progress()`.
  기기에 쓰는 중에는 중단하지 않는다(쓰기 루프에 check 없음).
- `cargo fmt` (rustfmt.toml: 140열), `cargo clippy --all-targets` 경고 0 유지.

## 테스트

```sh
cargo test --release                # 단위 + 이전 도구 결과와의 바이트 비교 (로컬 백업·빌드가 없으면 건너뜀)
cargo test --release -- --ignored   # 로컬 백업 + GSI + 최신 Magisk(+ 모든 추가 항목)로 실제 빌드 (기기 불필요, ~15초; PLF_TEST_VARIANT=vanilla)
```

`tests/artifacts.rs` 는 gpt.py / lpmake / avbtool / mkbootimg 로 만든 예전 결과물
(`tests/data/lineage-22.2-vanilla-20261128-211934`, `backup/20261128-193859`)과 바이트 단위로 같은지 본다 — GPT·super·vbmeta 는 완전히 같다.
화면은 tmux 로 확인 (키: 숫자 = 메뉴 고르기, Enter = 다음 단계, 0 = 뒤로/취소/종료): `tmux new -d -s t -x 112 -y 34 target/release/1p5-lineageos; tmux send-keys -t t 4; tmux capture-pane -t t -p`.
ko.ftl 은 한 줄 = 한 키여야 한다 (줄바꿈은 `\n`). `i18n_keys` 테스트가 형식·빠진 키·안 쓰는 키를 검사한다.
Windows 는 `x86_64-pc-windows-gnu` 교차 빌드로 컴파일만 확인했다(실기 Windows 미검증).

## 브랜치·릴리스

- 커밋 메시지는 Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `ci:`, `chore:` …, 필요하면 `feat(build):` 처럼 범위, 호환이 깨지면 `!`).
- 작업은 `dev` 브랜치. `main` 에 merge(push)할 때만 GitHub Actions 가 검사·빌드하고 Release `v<Cargo 버전>` 을 만든다(이미 있으면 건너뜀 → 새로 내려면 버전을 올린다).
- 저장소는 아직 private (README 를 마친 뒤 public, TODO.md).

## 상태 (2026-11-29)

- 포맷 구현은 예전 도구와 바이트 비교로 검증, 빌드 파이프라인은 기기 없이 끝까지 검증.
- 실기기 확인: LineageOS 23.2 vanilla 설치·부팅·동작 (2026-12).
- **실기기 미검증**: Magisk 판 첫 부팅(모듈 plf-audio-fix / plf-black-backlight / plf-microg, Shizuku Next 설치·루트 허락, plf-boot.sh / plf-hide.sh, Zygisk·DenyList·속성 숨기기), Windows 실행.
  Magisk 판 문제는 `dmesg | grep plf-magisk`, `/data/adb/plf/`, `/cache/magisk.log` 를 본다.
  첫 실기기 테스트에서 문제가 나면 `output/logs/*.log` 를 본다.
