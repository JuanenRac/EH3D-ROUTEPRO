// =============================================================================
// EH3D-ROUTEPRO - tests/exit_codes.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The exit codes of `routepro-plan` follow the convention of the suite: 0 when the run went well, 1 when a check was not passed or the work could not be done, 2 when the command line
//! was used wrongly. Which check failed is said in the message and never in the code.

use std::path::{Path, PathBuf};
use std::process::Command;

fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata")
}

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_routepro-plan"))
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn a_plan_that_goes_well_ends_with_0() {
    // the help of a command is asked for with --help or -h after it, and that is not a wrong use
    for flag in ["--help", "-h"] {
        let help = std::process::Command::new(env!("CARGO_BIN_EXE_routepro-plan"))
            .args(["project", flag])
            .output()
            .expect("the program runs");
        assert_eq!(help.status.code(), Some(0), "project {flag}");
        assert!(!help.stdout.is_empty(), "project {flag}");
    }
    let data = testdata();
    let file = data.join("FRAME.PLT");
    let (code, _, err) = run(&[file.to_str().unwrap(), "--data", data.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{err}");
}

#[test]
fn a_file_that_is_not_there_is_a_failure_of_the_work_not_a_wrong_use() {
    let data = testdata();
    let missing = data.join("NO-SUCH-FILE-FOR-THE-EXIT-CODES.PLT");
    let (code, _, err) = run(&[missing.to_str().unwrap(), "--data", data.to_str().unwrap()]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.starts_with("error:"), "{err}");
}

#[test]
fn a_wrong_use_ends_with_2_and_the_message_says_what_is_wrong() {
    let data = testdata();
    let file = data.join("FRAME.PLT");
    let file = file.to_str().unwrap();
    for (args, word) in [
        (vec![file, "--nothing-like-this"], "unknown option"),
        (vec![file, "--lang", "xx"], "--lang"),
        (vec![file, "--lang"], "needs a value"),
        (vec![file, "--data"], "needs a value"),
        (vec![], "usage:"),
        (vec![file, "--layer", "a.gko"], "usage:"),
        (vec!["project", "frobnicate", "x.eh3d"], "usage:"),
        (vec!["project", "info"], "usage:"),
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(err.contains(word), "{args:?}: {err}");
    }
}

#[test]
fn a_project_that_cannot_be_read_is_a_failure_of_the_work() {
    let (code, _, err) = run(&["project", "info", "no_such_project_for_the_exit_codes.eh3d"]);
    assert_eq!(code, Some(1), "{err}");
}

#[cfg(feature = "console")]
#[test]
fn the_console_program_answers_help_with_0_and_a_wrong_use_with_2() {
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_routepro-console"))
            .args(args)
            .output()
            .expect("the program runs");
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    for flag in ["--help", "-h"] {
        let (code, out, err) = run(&[flag]);
        assert_eq!(code, Some(0), "{flag}: {err}");
        assert!(out.starts_with("usage: routepro-console "), "{out}");
    }
    for (args, word) in [
        (vec!["--nothing-like-this"], "unknown option"),
        (vec!["-x"], "unknown option"),
        (vec!["--data"], "needs a value"),
        (vec!["--lang", "xx"], "--lang"),
        (vec!["A.PLT", "B.PLT"], "only one file"),
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(
            err.contains(word) && err.contains("usage:"),
            "{args:?}: {err}"
        );
    }
}

#[cfg(feature = "gui")]
#[test]
fn the_gui_program_answers_help_with_0_and_a_wrong_use_with_2() {
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_routepro"))
            .args(args)
            .output()
            .expect("the program runs");
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    for flag in ["--help", "-h"] {
        let (code, out, err) = run(&[flag]);
        assert_eq!(code, Some(0), "{flag}: {err}");
        assert!(out.starts_with("usage: routepro "), "{out}");
    }
    for (args, word) in [
        (vec!["--nothing-like-this"], "unknown option"),
        (vec!["-x"], "unknown option"),
        (vec!["--data"], "needs a value"),
        (vec!["--lang", "xx"], "--lang"),
        (vec!["A.PLT", "B.PLT"], "only one file"),
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, Some(2), "{args:?}: {err}");
        assert!(
            err.contains(word) && err.contains("usage:"),
            "{args:?}: {err}"
        );
    }
}
