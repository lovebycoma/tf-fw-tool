# AGENTS.md — guide for agents and developers working in this repository

A Rust TUI tool that lets "anyone, easily" install **LineageOS 23.2 (+ Magisk)** on the Toss Front 1.5 (Sunmi **PLF02WH**, RK3399, stock Android 11)
(executable `1p5-lineageos`, GitHub repository name `tf-fw-tool`). Users download and run a single executable from GitHub Releases (Linux `1p5-lineageos-linux-x86_64`, Windows `1p5-lineageos-windows-x86_64.exe`). For development: `cargo run --release`.
The screen is a paged numbered menu (crossterm, not a full-screen TUI): from the first screen's **procedure** (numbered steps + tools), a single digit key opens a step screen (description + `1` run / `0` back),
and `Enter` runs the first step, in order, that is not done yet. The run log is plain terminal output (scrollback); questions appear in place as a numbered choice (digit, immediate), a multi-select (`[x]` list, digit = toggle, Enter = confirm) or text input (+Enter). There is no separate documentation — **the on-screen text (src/i18n/ko.ftl) is the entire explanation**.

## Structure

```text
Cargo.toml        single package (tf-lineageos: lib + executable 1p5-lineageos)
src/main.rs       the procedure (step/tool list, install flow flash). Everything else is a lib (src/lib.rs) module
src/build/        mod.rs(GSI/image building, 7z extraction, RECIPE) magisk.rs(inject Magisk on the PC) github.rs(fetch latest release, verify digest)
                  modules.rs(built-in module zips) microg.rs(microG module) apps.rs(selectable apps: Shizuku Next) fstab.rs(vendor/ramdisk fstab rules)
                  Extra in mod.rs = list of modules/apps chosen at build time
src/device/       mod.rs(connection: MaskROM+RAM Loader setup, temporary udev on Linux, Zadig on Windows; write_verify, backup, restore,
                  Device = keeps the connection between steps: auto-connects if absent, dropped on device error; choose_backup)
                  usb.rs(rockusb, nusb, own transfer timeouts. Mode detection via bcdUSB bit0 (1=Loader, 0=MaskROM), sends no command)
                  diag.rs(boot diagnostics, read-only)
src/format/       gpt.rs(read, grow super, same-disk check) lp.rs(super, liblp v10.0 read/write = lpunpack/lpmake)
                  ext4.rs(read-only + "overwrite a file of the same size", replaces debugfs) bootimg.rs(boot.img v0-2, newc cpio, gzip)
                  avb.rs(vbmeta create/sign(SHA256_RSA4096)/parse, replaces avbtool)
src/ui.rs         screen runtime (numbered menu, crossterm): App<S>{steps, tools} → Step::run(&Ctx, &mut S) on a thread. Ctx = log, progress, questions, panel, suspend.
                  S (app state) holds results between steps (connected device, backup, build …). headless() is for tests
src/i18n.rs       key = value language files, Korean built in, tr!() macro
src/i18n/ko.ftl   all on-screen text (the only language file; for another language copy it to <code>.ftl in the same folder and translate)
src/download.rs   downloads with pinned SHA-256 (resumable), only into downloads/
src/pins.rs       device constants (RAM Loader, Zadig, KNOWN_LAYOUT, stock super size)
src/paths.rs host.rs fmt.rs hash.rs   folder layout, host (USB permissions, drivers, free space), display formatting, SHA-256
data/magisk/      plf.rc, plf-boot.sh, plf-hide.sh (boot scripts placed in ramdisk overlay.d, embedded in the binary)
data/modules/     plf-audio-fix, plf-black-backlight (selectable modules for the Magisk build, written by us, embedded in the binary)
tests/            artifacts.rs(byte comparison with old tool outputs) i18n_keys.rs(ko.ftl format, missing keys, unused keys)
src/terminal.rs   when opened without a terminal (double-click in a file manager), relaunch in the default terminal; on error exit keep the window until Enter
.github/workflows/release.yml  only on push to main: checks + Linux (static musl) and Windows builds + Release v<version> (once per version)
```

Folders created at runtime (git-ignored): `downloads/` (**all** external files and tools go here), `backup/` (device backups, private),
`output/` (builds `lineageos-<version>-<variant>-<time>/` — older builds from the same backup are deleted; the Magisk build includes `modules/<id>.zip` (for installing via the Magisk app);
`diag/<time>/` latest 5; `logs/` created on a step's first run, latest 20; `avb-key.pem`), `.work/` (temporary).
`tests/data/` (git-ignored) holds old-tool builds for byte comparison. The root is located by `paths::get()`.

## Device facts (verified on real hardware — always take these into account before changing anything)

- Target is PLF02WH only. Partition table is `pins::KNOWN_LAYOUT`. Always prefer the device's own GPT.
- Stock build 799: U-Boot is locked + dm-verity enforcing. Fix: vbmeta flags=1 (signed with a local key) + boot ramdisk fstab change +
  **wiping the security partition** (U-Boot: "Can't read lock state, assume unlocked"). On 799 the reset button does not enter Loader,
  so it can only be entered via MaskROM (BOOT ↔ VCC_1V8 pads). The connection guide shows both methods (reset button / pads) without distinguishing Type.
- The stock Loader (U-Boot rockusb) returns 0xCC for some regions → in Loader mode, Go Maskrom and then load `rk3399_loader_v1.30.130.bin`
  into RAM; only read/write through that. Never write the eMMC bootloader (idbloader/uboot/trust) during installation.
- The MaskROM bootrom does not answer bulk commands before the RAM Loader (waits forever) → mode detection uses descriptors only.
- Stock vendor SELinux is 30.0 (Android 11). If the GSI lacks `mapping/30.0.cil` and `com.android.vndk.v30.apex`, init fails →
  the build checks both and refuses. Even among Android 16 GSIs it varies per build:
  MisterZtr 23.2 (2026-05-24, "Android 11 vendor support") ships mappings 28.0–34.0 and VNDK v28–v34 (verified).
  **Android 17 (LineageOS 24) only has mappings 31.0+ and VNDK v31+**, so it is not possible (real-device init failure + verified on eyzner 24.0-20261029 ext4).
  Sminho/LineageOS-23.2-for-Toss-Device runs 23.2 using a LineageOS 20 (Android 13) vendor + Magisk boot instead of stock —
  not used because it is a community image of unclear origin (with that vendor (33.0), Android 17 would be possible mapping-wise, but on hold for the same reason).
- **LineageOS 23.2 (MisterZtr VANILLA EXT4) verified booting and working on real hardware with the stock vendor and kernel** (2026-12).
- Magisk build (build/magisk.rs, same result as boot_patch.sh, in Rust): ramdisk gets magiskinit, magisk.xz, init-ld.xz, .backup (init.xz, .rmlist, .magisk:
  KEEPVERITY/KEEPFORCEENCRYPT=true — we already fixed fstab; PREINITDEVICE=userdata — /data is unencrypted ext4, so Magisk picks it too).
  The boot partition is 40 MiB and the stock boot is 37.5 MiB, so the APK and /data/adb/magisk executables (about 14 MB) go into the super logical partition **plf_magisk**
  (first 4 KiB = index + 4 KiB-aligned files, sha256) — first-stage init maps all logical partitions in super via dm.
  overlay.d/plf.rc is appended to the end of init.rc (before Magisk's rc); on post-fs-data, plf-boot.sh: fills /data/adb/magisk (instead of the app's "additional setup"),
  on first boot sets zygisk=1 and denylist=1 via `magisk --daemon` + `--sqlite`, on every boot uses resetprop to make ro.debuggable, build type/tags and verifiedboot
  properties look stock. On boot_completed, plf-hide.sh: installs the Magisk app (+ chosen apps) once (pm install, stdin), and every 30 seconds adds user apps not granted root
  to the DenyList (apps the user removed are recorded and not re-added). Magisk v31 has no automatic stub install, so we install the app.
  Scripts run by init are `#!/system/bin/sh` files in MAGISKTMP (magisk_file label) — the magisk domain is permissive.
- Magisk build extras (build::Extra): chosen in the build step after the variant (Magisk) via `ctx.choose_many` (digit = toggle, default = the `modules=`/`apps=`
  of the last Magisk build's manifest, or everything the first time). Only chosen items are downloaded (unchosen microG/Shizuku are not), and the chosen list goes into Addons::key,
  so a different selection does not use the cache. The vanilla build has no boot scripts, so nothing is chosen.
- Modules (build/modules.rs, files in data/modules/): put into plf_magisk as `mod-<id>.zip`; plf-boot.sh extracts them to /data/adb/modules/<id>
  when the plf_magisk index changes (first boot, reinstall) (before Magisk's post-fs-data, so they apply from the first boot; permissions and system_file label same as a Magisk app install).
  A module the user deleted is not re-added until its content changes; a disabled module stays disabled across updates.
  - plf-audio-fix: ~3 s of noise after sound ends = during AudioFlinger output standby (ro.audio.flinger_standbytime_ms, default 3000) the ES8316 driver
    keeps the speaker amp (spk-con GPIO, off when muted) on. 300 ms via the module's system.prop (rewritten from /data/adb/plf/audio-fix.conf by post-fs-data.sh,
    which also calls resetprop). service.sh writes the effective AudioFlinger "Standby delay" into the module description (visible in the Magisk app, no adb needed).
    v1 (resetprop only) did not work on real hardware: hiss still ~3 s, cause unknown (2026-12-18). Stock 799 has no fix for this either:
    same HAL (vendor), stock libaudioflinger uses the AOSP 3 s default, nothing touches the Sunmi es8316 driver's spk_gain/hp_gain.
  - plf-black-backlight: when the whole screen is black, set /sys/class/backlight/backlight/brightness (0–255) to 0. cmp of raw screencap against a black reference
    file (header skipped, alpha ff/00) — stops at the first differing byte, so normal screens are cheap. No existing module does this (surveyed 2026-12).
  - plf-microg: official APKs from the latest microg/GmsCore release (com.google.android.gms-*, com.android.vending-*, excluding -hw) as priv-app
    + privapp/default-permissions/sysconfig XML, lib/arm64 extracted, ro.control_privapp_permissions=log. For signature spoofing, the GSI (userdebug)
    services.jar has LineageOS's microG-only spoofing (isMicrogSigned, fake-signature), so officially signed APKs suffice (verified; not verified on real hardware).
- Apps (build/apps.rs): put into plf_magisk as `app-<id>.apk` + `app-<id>.conf` (package=, root=). When the index changes, plf-boot.sh extracts to `/data/adb/plf/apps/` only apps
  without an install record (`/data/adb/plf/app-<id>.installed`); plf-hide.sh installs them once after the Magisk app the same way (pm install, stdin);
  if root=1, using the uid from `pm list packages -U`, runs `magisk --sqlite "REPLACE INTO policies (uid,policy,until,logging,notification) VALUES(uid,2,0,1,1)"`
  (v31.1 db.rs: policy 2 = allow, until 0 = forever), records it and deletes the APK. Apps the user uninstalled are not reinstalled. Since the uid has root, it is also excluded from the automatic DenyList.
  - Shizuku Next (rushiranpise/Shizuku-Next, latest release `shizuku-v*-next.apk`, excluding -debug): package moe.shizuku.privileged.api (same as original Shizuku,
    verified on the v14.0.46-next APK). Root is pre-granted but it is not started — a freshly installed app defaults to wireless debugging (Android 11+) as its start method,
    so the user must tap "Start" (via root) once in the app (after that, the app's start-on-boot setting). Not verified on real hardware.
- The stock 4.19 kernel has no EROFS → ext4 GSIs only. The 23.2 GSI (2.73 GB) does not fit in the 2 GiB super, so the GPT is modified to grow super
  (userdata shrinks; restored on recovery). resize2fs -M only saves ~100 MB, so we don't do it.
- The vendor image has no shared_blocks, so fstab is **padded to the same length and only its data blocks** are overwritten (preserves SELinux labels).

## Principles (user decisions)

- No GApps (the device is slow). microG is included as a selectable module in the Magisk build (on by default). Build variants: Magisk (root + Zygisk/DenyList/property hiding auto-configured, default) and vanilla.
  Only one LineageOS GSI, the latest (`build::GSI`, pinned SHA-256) — when updating, check for the 30.0 mapping, VNDK v30 and absence of su, and bump RECIPE.
  There is no first step (version selection): '준비' ("Prepare") only fetches the RAM Loader; '빌드' ("Build") asks for the variant, downloads GSI and Magisk and builds (skipped if a build with the same inputs exists).
- **Magisk, microG and Shizuku Next are always the latest stable release** (build/github.rs): at build time query the GitHub API (releases/latest), verify with the asset digest (sha256) GitHub provides,
  and leave `<apk>.sha256` alongside. When offline, use the newest downloaded APK (re-verified via the sidecar). When a new version appears or modules/apps/the chosen list change (addons_sha256), the cached build is rebuilt.
- Never change the host system permanently. If unavoidable, only while running (`/run/udev/rules.d`, `host::cleanup` on exit).
- No Python. Works on Linux and Windows without external executables.
- Every download is SHA-256 verified (Magisk, microG, Shizuku Next via GitHub digest; everything else pinned in code). Every device write is read back and SHA-256 compared (`Session::write_verify`).
- Before writing to the device, always `ctx.confirm_word(…, "FLASH"/"RESTORE")`. Backups from another device are rejected by GPT disk GUID and layout (`same_family`).
- The backup format (`EFI_part.img`, `<partition>.img`, `gpt_tail.img`, `SHA256SUMS`, `partitions.tsv`, `info.txt`) stays compatible with earlier backups.
- When the build method changes, bump `build::RECIPE` (so cached results are not reused).

## Code rules

- Identifiers and comments: identifiers and comments are in English, and this AGENTS.md is written in English too. Keep comments short; do not repeat the code, state only reasons and facts (device quirks, formats, safety).
- User-facing text that cannot be translated through language files (module.prop, device-side logs) is written in English.
- **All user-visible text goes through `tr!("key", args…)` + `src/i18n/ko.ftl`**. When adding or removing keys, update ko.ftl as well
  (`tests/i18n_keys.rs` catches missing and unused keys). Low-level errors in format modules (gpt/lp/ext4/avb/bootimg) stay in English,
  with a translated context attached higher up. The confirmation words (FLASH/RESTORE) are not translated.
- Step functions are `fn(&Ctx, &mut State) -> Result<Vec<String>>` (returned strings are result lines). **Any step must be runnable on its own**:
  if a previous step's result is not in State, find it on disk (backup, build, cache), or for the device let `Device::with` auto-connect,
  or if it cannot be found, return an error telling which step to run first (`ui-need-*`). Caches (build RECIPE, downloaded files) make repeated runs fast.
- In long loops use `ctx.check()?` (cancellation point); report progress with `ctx.progress()`.
  Never cancel while writing to the device (no check in write loops).
- `cargo fmt` (rustfmt.toml: 140 columns), keep `cargo clippy --all-targets` at zero warnings.

## Tests

```sh
cargo test --release                # unit + byte comparison with old tool outputs (skipped if no local backup/build)
cargo test --release -- --ignored   # real build with local backup + GSI + latest Magisk (+ all extras) (no device needed, ~15 s; PLF_TEST_VARIANT=vanilla)
```

`tests/artifacts.rs` checks byte-for-byte equality with old outputs made by gpt.py / lpmake / avbtool / mkbootimg
(`tests/data/lineage-22.2-vanilla-20261128-211934`, `backup/20261128-193859`) — GPT, super and vbmeta are fully identical.
Check the screen with tmux (keys: digit = pick menu item, Enter = next step, 0 = back/cancel/quit): `tmux new -d -s t -x 112 -y 34 target/release/1p5-lineageos; tmux send-keys -t t 4; tmux capture-pane -t t -p`.
ko.ftl must be one line = one key (newlines as `\n`). The `i18n_keys` test checks format, missing keys and unused keys.
Windows has only been compile-checked via `x86_64-pc-windows-gnu` cross-build (not verified on real Windows).

## Branches and releases

- Commit messages follow Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `ci:`, `chore:` …, with a scope like `feat(build):` when useful, `!` for breaking changes).
- Work on the `dev` branch. Only on merge (push) to `main` does GitHub Actions check, build and create Release `v<Cargo version>` (skipped if it already exists → bump the version to release again).
- The repository is public. README.md is the user guide (Korean); keep it in step with the on-screen text.

## Status (2026-11-29)

- Format implementations verified by byte comparison with the old tools; build pipeline verified end to end without a device.
- Verified on real hardware: LineageOS 23.2 vanilla install, boot and operation (2026-12).
- **Not verified on real hardware**: first boot of the Magisk build (modules plf-audio-fix / plf-black-backlight / plf-microg, Shizuku Next install and root grant, plf-boot.sh / plf-hide.sh, Zygisk/DenyList/property hiding), running on Windows.
  For Magisk build problems, check `dmesg | grep plf-magisk`, `/data/adb/plf/`, `/cache/magisk.log`.
  If problems occur during the first real-device test, check `output/logs/*.log`.
