//! Generated number forms inherit plain documentation; hand-written functions need their own.

#[cfg(test)]
mod common;

#[test]
fn php_documentation_reader_excludes_only_generated_declarations() {
    // Given generated and hand-written forms, only generated declarations leave the page inventory.
    // The crate archive has neither repository tools nor Python on its test PATH.
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/gen_php.py")
        .is_file()
    {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "the gate needs tools/gen_php.py"
        );
        return;
    }
    let output = std::process::Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "-I",
            "-c",
            r"
import runpy
import tempfile
from pathlib import Path

reader = runpy.run_path('tools/gen_php.py')['crate_functions']
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    (root / 'src/generated/nested').mkdir(parents=True)
    (root / 'src/lib.rs').write_text('''pub use optics::{plain, plain_ratio, plain_f32,
handmade_ratio, handmade_f32};''')
    (root / 'src/generated/forms.rs').write_text('pub fn plain_ratio<T>() {}')
    (root / 'src/generated/nested/forms.rs').write_text('pub const fn plain_f32() {}')
    assert reader(root) == ['plain', 'handmade_ratio', 'handmade_f32'], reader(root)
    (root / 'src/generated/forms.rs').unlink()
    assert 'plain_ratio' in reader(root), 'a suffix alone must not exclude a function'
",
        ])
        .output()
        .expect("run the PHP documentation reader regression test");
    assert!(
        output.status.success(),
        "PHP documentation reader failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
