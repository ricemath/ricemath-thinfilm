//! Given src/simd.rs and tools/lint/baseline.txt, when read, then the one documented
//! `unsafe_code` exception on `mod architecture` and the baseline line `src/simd.rs 1` remain.

use std::fs;

const EXPECT: &str = concat!("#", "[expect(");

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("readable file")
}

#[test]
fn simd_rs_keeps_one_documented_unsafe_code_exception() {
    let src = read("src/simd.rs");
    assert_eq!(src.matches(EXPECT).count(), 1);
    let start = src.find(EXPECT).expect("expect attribute");
    let end = start + src[start..].find(")]").expect("attribute end");
    let attr = &src[start..end];
    assert!(attr.contains("unsafe_code"));
    let reason = attr.split("reason = \"").nth(1).expect("reason");
    let reason = reason.split('"').next().unwrap_or("");
    assert_ne!(reason.trim(), "");
    assert!(
        src[end + 2..]
            .trim_start()
            .starts_with("pub(crate) mod architecture;")
    );
}

#[test]
fn baseline_keeps_the_simd_rs_unsafe_code_count() {
    let baseline = read("tools/lint/baseline.txt");
    assert!(baseline.lines().any(|l| l.trim() == "src/simd.rs 1"));
}
