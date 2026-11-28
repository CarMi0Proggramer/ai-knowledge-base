use assert_cmd::Command;
use predicates::prelude::*;

fn kb_command() -> Command {
    Command::cargo_bin("kb").expect("el binario kb debe compilar")
}

#[test]
fn help_lists_three_commands() {
    kb_command()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("install"))
        .stdout(predicate::str::contains("uninstall"))
        .stdout(predicate::str::contains("doctor"));
}

#[test]
fn unknown_option_fails() {
    kb_command()
        .args(["install", "--no-existe"])
        .assert()
        .failure();
}

#[test]
fn invalid_scope_fails() {
    kb_command()
        .args(["install", "--scope", "otro"])
        .assert()
        .failure();
}

#[test]
fn invalid_agent_fails() {
    kb_command()
        .args(["install", "--agent", "otro"])
        .assert()
        .failure();
}

#[test]
fn install_dry_run_succeeds() {
    kb_command()
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("no implementado"));
}

#[test]
fn doctor_rejects_dry_run() {
    kb_command()
        .args(["doctor", "--dry-run"])
        .assert()
        .failure();
}
