//! Byte-for-byte comparison with real outputs of the old tools (gpt.py, lpmake, avbtool, mkbootimg).
//! Device backups (backup/) and old builds (tests/data/, git-ignored) are not in the repo; tests skip when missing.
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use tf_lineageos::format::{avb, bootimg, ext4, gpt, lp};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
fn find(rel: &str) -> Option<PathBuf> {
    let p = root().join(rel);
    p.exists().then_some(p)
}
const BK: &str = "backup/20261128-193859";
const OLD: &str = "tests/data/lineage-22.2-vanilla-20261128-211934";

fn head(p: &Path, n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    File::open(p).unwrap().read_exact(&mut b).unwrap();
    b
}

#[test]
fn gpt_parse_and_resize() {
    let (Some(bk), Some(old)) = (find(BK), find(OLD)) else { return };
    let g = gpt::Gpt::parse(&head(&bk.join("EFI_part.img"), 34 * 512)).unwrap();
    assert_eq!(g.tsv(), std::fs::read_to_string(bk.join("partitions.tsv")).unwrap());
    let tail = std::fs::read(bk.join("gpt_tail.img")).unwrap();
    let (prim, back, parts) = g.resized(&tail, "super", 5242880).unwrap();
    assert_eq!(prim, std::fs::read(old.join("gpt/primary.img")).unwrap());
    assert_eq!(back, std::fs::read(old.join("gpt/backup.img")).unwrap());
    assert_eq!(gpt::tsv(&parts), std::fs::read_to_string(old.join("partitions.tsv")).unwrap());
    let g2 = gpt::Gpt::parse(&prim).unwrap();
    g2.same_family(&g).unwrap();
}

#[test]
fn lp_roundtrip_matches_lpmake() {
    let Some(old) = find(OLD) else { return };
    let sup = old.join("super.img");
    let md = lp::Metadata::read(&mut File::open(&sup).unwrap()).unwrap();
    let tmp = std::env::temp_dir().join("plf-lp-test");
    std::fs::create_dir_all(&tmp).unwrap();
    let mut parts = Vec::new();
    let mut imgs = Vec::new();
    for p in &md.partitions {
        let d = tmp.join(format!("{}.img", p.name));
        lp::extract(&sup, p, &d, &mut |_, _| Ok(())).unwrap();
        parts.push((p.name.clone(), p.size()));
        imgs.push(d);
    }
    let (g, gmax) = md.groups[1].clone();
    let refs: Vec<(&str, u64)> = parts.iter().map(|(n, s)| (n.as_str(), *s)).collect();
    let layout = lp::plan(md.block_devices[0].2, &g, gmax, &refs).unwrap();
    assert_eq!(layout.head(), head(&sup, 1 << 20), "metadata area differs from lpmake");
    let out = tmp.join("super.img");
    let paths: Vec<&Path> = imgs.iter().map(|p| p.as_path()).collect();
    layout.write(&out, &paths, &mut |_, _| Ok(())).unwrap();
    let a = tf_lineageos::hash::sha256_file(&out, &mut |_| Ok(())).unwrap();
    let b = tf_lineageos::hash::sha256_file(&sup, &mut |_| Ok(())).unwrap();
    assert_eq!(a, b, "super.img differs from lpmake");
    std::fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn vbmeta_matches_avbtool() {
    let (Some(bk), Some(old)) = (find(BK), find(OLD)) else { return };
    let Some(keyp) = find("output/avb-key.pem") else { return };
    let (key, created) = avb::load_or_create_key(&keyp).unwrap();
    assert!(!created);
    let oldv = std::fs::read(old.join("vbmeta.img")).unwrap();
    let info = avb::parse(&oldv).unwrap();
    assert_eq!(info.flags, 1);
    let boot = std::fs::read(old.join("boot.img")).unwrap();
    let dtbo = std::fs::read(bk.join("dtbo.img")).unwrap();
    let stock = avb::parse(&std::fs::read(bk.join("vbmeta.img")).unwrap()).unwrap();
    let dsize = stock.hashes.iter().find(|h| h.partition == "dtbo").unwrap().image_size as usize;
    let d = [
        avb::HashDesc::with_salt("boot", &boot, info.hashes[0].salt.clone()),
        avb::HashDesc::with_salt("dtbo", &dtbo[..dsize], info.hashes[1].salt.clone()),
    ];
    assert_eq!(d[0], info.hashes[0]);
    assert_eq!(d[1], info.hashes[1]);
    let mut v = avb::make_vbmeta(&key, &d, 1, 4096).unwrap();
    avb::verify(&v, &key).unwrap();
    v.resize(oldv.len(), 0);
    assert_eq!(v, oldv, "vbmeta differs from avbtool");
}

#[test]
fn bootimg_roundtrip() {
    let (Some(bk), Some(old)) = (find(BK), find(OLD)) else { return };
    let stock = std::fs::read(bk.join("boot.img")).unwrap();
    let s = bootimg::BootImage::parse(&stock).unwrap();
    let ser = s.to_bytes();
    assert_eq!(&ser[..], &stock[..ser.len()], "unmodified boot.img must serialize identically");
    let o = bootimg::BootImage::parse(&std::fs::read(old.join("boot.img")).unwrap()).unwrap();
    assert_eq!((&s.kernel, &s.second, &s.dtb), (&o.kernel, &o.second, &o.dtb));
    let new_fstab = bootimg::ramdisk_file(&o, "fstab.rk30board").unwrap();
    let r = bootimg::replace_ramdisk_file(&s, "fstab.rk30board", &new_fstab).unwrap();
    let a = bootimg::cpio_parse(&bootimg::gunzip(&r.ramdisk).unwrap()).unwrap();
    let b = bootimg::cpio_parse(&bootimg::gunzip(&o.ramdisk).unwrap()).unwrap();
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!((&x.name, x.fields, &x.data), (&y.name, y.fields, &y.data));
    }
}

#[test]
fn ext4_reads_stock_vendor() {
    let Some(bk) = find(BK) else { return };
    let sup = bk.join("super.img");
    let md = lp::Metadata::read(&mut File::open(&sup).unwrap()).unwrap();
    let tmp = std::env::temp_dir().join("plf-ext4-test.img");
    lp::extract(&sup, md.part("vendor").unwrap(), &tmp, &mut |_, _| Ok(())).unwrap();
    let mut fs = ext4::Ext4::open(File::open(&tmp).unwrap()).unwrap();
    let props = fs.read_file("/build.prop").unwrap();
    assert_eq!(ext4::prop(&props, "ro.product.vendor.device").as_deref(), Some("TOSS_Front"));
    let sep = fs.read_file("/etc/selinux/plat_sepolicy_vers.txt").unwrap();
    assert_eq!(String::from_utf8_lossy(&sep).trim(), "30.0");
    let fstab = fs.read_file("/etc/fstab.rk30board").unwrap();
    assert!(String::from_utf8_lossy(&fstab).contains("/data"));
    assert!(fs.exists("/etc/firmware/BCM4345C0.hcd").unwrap());
    // Read back after a same-size overwrite.
    drop(fs);
    let mut fs = ext4::Ext4::open(std::fs::OpenOptions::new().read(true).write(true).open(&tmp).unwrap()).unwrap();
    let mut changed = fstab.clone();
    changed[0] = b'#';
    fs.overwrite_same_size("/etc/fstab.rk30board", &changed).unwrap();
    assert_eq!(fs.read_file("/etc/fstab.rk30board").unwrap(), changed);
    std::fs::remove_file(&tmp).unwrap();
}
