# 참고 자료와 출처

- 디시인사이드 Sunmi Technology 마이너 갤러리, Rockchip용 백업 가이드 1~4편과 "[번외] 프론트1 기기 펌웨어 복구"
  ("게시글과 파일은 자유롭게 저장, 가공, 2차 배포해도 됩니다.") — 백업 절차, PLF02WH 파티션 표, MaskROM 진입(BOOT ↔ VCC_1V8) 방법.
  https://gall.dcinside.com/mgallery/board/view/?id=sunmitechnology&no=22 (~no=26)
- lineageos4microg/android_vendor_partner_gms, SelfRef/noogle-magisk — microG 를 시스템 앱으로 넣을 때의 권한 XML 참고.
- Sminho/LineageOS-23.2-for-Toss-Device — 이 기기에서 Android 16 / LineageOS 23.2 GSI 가 부팅된다는 보고와 super 4 GiB 확장 방식 참고.
  (그 방법의 LineageOS 20 vendor·Magisk boot 는 쓰지 않습니다.) https://github.com/Sminho/LineageOS-23.2-for-Toss-Device
- kyseong00/toss-front-lineageos-builder (MIT) — PLF02WH 용 super 재구성 방식, 검증된 레이아웃 값, vendor fstab 수정 규칙.
  https://github.com/kyseong00/toss-front-lineageos-builder
- rockchip-linux/rkdeveloptool — Loader/MaskROM 구분 규칙(bcdUSB bit0) 참고. https://github.com/rockchip-linux/rkdeveloptool
- Android liblp / avbtool / mkbootimg (AOSP, Apache-2.0) — super 메타데이터, vbmeta, boot.img 형식. 이 프로젝트는 같은 형식을 Rust 로 새로 구현했습니다.

## 내려받는 파일 (downloads/, 각자의 라이선스)

- RK3399 Loader `rk3399_loader_v1.30.130.bin` — ophub/u-boot 저장소 배포 파일. https://github.com/ophub/u-boot
- LineageOS 23.2 GSI (VANILLA EXT4) — MisterZtr. https://github.com/MisterZtr/LineageOS_gsi
- Magisk (topjohnwu, GPL-3.0) — 빌드할 때 GitHub 최신 정식 릴리스 APK 를 받아, 그 안의 실행 파일로 boot.img 와 plf_magisk 파티션을 만듭니다.
  https://github.com/topjohnwu/Magisk
- microG Services·Companion (microG, Apache-2.0) — Magisk 판에서 고르면 빌드할 때 GitHub 최신 릴리스의 공식 APK 를 받아 모듈로 넣습니다.
  https://github.com/microg/GmsCore
- Shizuku Next (rushiranpise, Apache-2.0; thedjchi/Shizuku → RikkaApps/Shizuku 기반) — Magisk 판에서 고르면 빌드할 때 GitHub 최신 릴리스의 APK 를 받아 넣고, 첫 부팅 때 설치합니다.
  https://github.com/rushiranpise/Shizuku-Next
- Zadig 2.9 (Windows WinUSB 드라이버 설치) — libwdi, GPL-3.0. https://zadig.akeo.ie

## Rust 라이브러리

rockusb·rockfile (Collabora, MIT/Apache-2.0), nusb, ratatui, rsa, sha1/sha2, flate2, ureq, chrono, serde_json, sevenz-rust2, lzma-rust2 — 각 crate 의 라이선스(대부분 MIT/Apache-2.0)를 따릅니다.

순정 이미지는 저장소에 포함하지 않습니다. 사용자의 기기 백업에서만 꺼내 씁니다.
