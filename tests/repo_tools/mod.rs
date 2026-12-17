//! Skip rule for the tests of the repository tools. Library tests do not use it.

use std::io::Write;
use std::process::{Command, Stdio};

/// Reports whether `program` starts and succeeds with `args`. If not, writes the skip reason.
pub(crate) fn available(program: &str, args: &[&str]) -> bool {
    let found = Command::new(program)
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if !found {
        // A direct write stays visible when the test harness captures the output.
        let reason = writeln!(
            std::io::stderr(),
            "SKIPPED: this test of the repository tools needs `{program}`, which does not run here"
        );
        drop(reason);
    }
    found
}
