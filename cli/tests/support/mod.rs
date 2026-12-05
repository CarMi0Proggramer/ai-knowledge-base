#![allow(dead_code)]
use assert_cmd::Command;
use std::path::Path;

const HOME_VARIABLES: [&str; 2] = ["HOME", "USERPROFILE"];

pub fn kb_command() -> Command {
    Command::cargo_bin("kb").expect("kb binary should compile")
}

pub fn kb_command_with_home(home: &Path) -> Command {
    let mut command = kb_command();
    for variable in HOME_VARIABLES {
        command.env(variable, home);
    }
    command
}

pub fn kb_command_without_home() -> Command {
    let mut command = kb_command();
    for variable in HOME_VARIABLES {
        command.env_remove(variable);
    }
    command
}

pub fn expected_home_variable() -> &'static str {
    if cfg!(windows) { "USERPROFILE" } else { "HOME" }
}
