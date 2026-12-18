# TODO

## Docs
- [ ] README: add screenshots.

## Needs a real device
- [ ] Magisk build first boot (plf-boot.sh / plf-hide.sh, Zygisk, DenyList, prop hiding).
- [ ] plf-microg: microG self-check (signature spoofing, push, location).
- [ ] plf-audio-fix: hiss gone at 300 ms, no clipped starts or pops.
- [ ] plf-black-backlight: backlight off on an all-black screen, back on quickly; CPU cost of screencap polling.
- [ ] Shizuku Next: auto-install, pre-granted root works.
- [ ] Windows: run the release `.exe`, Zadig driver flow.

## Releases
- [ ] First CI run on `main`: check the musl (static Linux) and Windows builds.
- Work on `dev`; merge to `main` to build. A release is published once per version: bump `version` in Cargo.toml.
