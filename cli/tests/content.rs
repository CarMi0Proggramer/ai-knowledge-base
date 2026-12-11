mod support;

use predicates::prelude::*;
use support::kb_command_with_home;
use tempfile::TempDir;

#[test]
fn dry_run_lists_embedded_skills() {
    let home = TempDir::new().expect("temporary HOME directory");
    kb_command_with_home(home.path())
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("skill: kb-new-feature (own)"))
        .stdout(predicate::str::contains("skill: ponytail (vendor)"))
        .stdout(predicate::str::contains("skill: security-audit (vendor)"))
        .stdout(predicate::str::is_match(r"knowledge files: [1-9]\d*").expect("valid regex"));
}
