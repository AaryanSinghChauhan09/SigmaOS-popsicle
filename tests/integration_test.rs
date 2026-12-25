use std::fs;
use std::path::Path;

use sigmaos_popsicle_lib::{flash_targets, sha256_hex, validate_safe_path, PopsicleError};

#[test]
fn multi_target_flash_respects_dry_run_and_verifies_sha256_on_apply() {
    // Arrange
    let root = std::env::temp_dir().join("sigmaos_popsicle_test");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create temp dir");
    let img = root.join("sigmaos.iso");
    fs::write(&img, b"abc").expect("write sample image");
    let expected = sha256_hex(b"abc");
    let t1 = root.join("usb1.img");
    let t2 = root.join("usb2.img");
    let targets = vec![t1.clone(), t2.clone()];

    // Act
    let dry = flash_targets(&img, Some(&expected), &targets, true).expect("dry run succeeds");
    let dry_exists = t1.exists() || t2.exists();
    let applied = flash_targets(&img, Some(&expected), &targets, false).expect("apply succeeds");
    let both_exist = t1.exists() && t2.exists();
    let _ = fs::remove_dir_all(&root);

    // Assert
    assert_eq!(dry.len(), 2);
    assert!(!dry_exists);
    assert!(both_exist);
    assert_eq!(applied[0].bytes_written, 3);
    assert_eq!(applied[1].bytes_written, 3);
}

#[test]
fn rejects_checksum_mismatch_and_path_traversal() {
    // Arrange
    let root = std::env::temp_dir().join("sigmaos_popsicle_bad_sha");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create temp dir");
    let img = root.join("sigmaos.iso");
    fs::write(&img, b"abc").expect("write sample image");
    let t1 = root.join("usb1.img");

    // Act
    let sha_err = flash_targets(&img, Some("0000"), &[t1], true).expect_err("mismatch must fail");
    let trav_err = validate_safe_path(Path::new("../bad.iso")).expect_err("traversal must fail");
    let _ = fs::remove_dir_all(&root);

    // Assert
    assert!(matches!(sha_err, PopsicleError::ChecksumMismatch { .. }));
    assert!(matches!(trav_err, PopsicleError::UnsafePath(_)));
}
