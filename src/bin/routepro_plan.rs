// =============================================================================
// EH3D-ROUTEPRO - src/bin/routepro_plan.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! ROUTEPRO plan: works out, on paper, what a job would do and prints it. No machine, no connection and no window are needed, and nothing is sent anywhere.
//!
//! Usage: `routepro-plan FILE.PLT [--data DIR] [--lang en|es|it|de|fr|pt|zh|ja]`
//!
//! `DIR` is the folder of `ROUTEPRO.RCF` and `ROUTEPRO.RTD` (the folder of the program by default). The lines are the same for the same files: the paths, the pens, the steps of the
//! plan, how far each axis goes, the time, the checks of the work and the verdict of the dry run against the course of the machine file.
//!
//! The `.eh3d` project of the suite: `routepro-plan project info FILE.eh3d` shows the layers of the job and the plans kept in the project (it ends with the code 1 when they are out
//! of date), and `routepro-plan project plan FILE.eh3d [--layer NAME] [--data DIR] [--lang CODE]` plans each outline layer of the job (or the one named) and keeps each plan in the
//! branch `routepro/` only.
//!
//! The exit codes are those of the suite: 0 when the run went well, 1 when a check was not passed (the plans of a project are out of date) or the work could not be done (a file that
//! is not there or cannot be read), 2 when the command line was used wrongly (an option or a command that does not exist, a value that is missing or is not valid). Which check
//! failed is said in the message, not in the code.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use eh3d_drillpro::i18n::Lang;
use eh3d_project::manufacturing as suite;
use eh3d_routepro::app::App;
use eh3d_routepro::eh3dfile;

/// Why a run ended badly: the command line was used wrongly (the program ends with 2) or the work could not be done or a check was not passed (1).
#[derive(Debug)]
enum Fail {
    Usage(String),
    Work(String),
}

impl From<String> for Fail {
    fn from(message: String) -> Self {
        Fail::Work(message)
    }
}

impl Fail {
    /// The code of the exit convention of the suite.
    fn code(&self) -> u8 {
        match self {
            Fail::Usage(_) => 2,
            Fail::Work(_) => 1,
        }
    }

    fn message(&self) -> &str {
        match self {
            Fail::Usage(m) | Fail::Work(m) => m,
        }
    }
}

const USAGE: &str = "usage: routepro-plan FILE.PLT [--data DIR] [--lang CODE]\n       routepro-plan project info FILE.eh3d\n       routepro-plan project plan FILE.eh3d [--layer NAME] [--data DIR] [--lang CODE]";

/// `project info FILE` and `project plan FILE`: the code the program ends with (0 clean, 1 out of date).
fn project(args: &[String], layer: Option<&str>, lang: Lang, data: &Path) -> Result<u8, Fail> {
    let (what, file) = match args {
        [what, file] => (what.as_str(), Path::new(file)),
        _ => return Err(Fail::Usage(USAGE.into())),
    };
    match what {
        "info" if layer.is_none() => {
            let (lines, state) = suite::describe(&eh3dfile::KIT, file)?;
            for line in lines {
                println!("{line}");
            }
            if state.out_of_date {
                eprintln!("{}", suite::out_of_date_message(&eh3dfile::KIT));
                return Ok(1);
            }
            Ok(0)
        }
        "plan" => {
            // the mark is taken before the layers are read: what another program saves after it is not written over
            let seen = eh3d_drillpro::eh3dfile::mark_of(&eh3dfile::KIT, file)?;
            let layers = eh3dfile::outline_layers(file)?;
            let chosen = match layer {
                Some(name) => vec![eh3dfile::choose(&layers, name)?.clone()],
                None => layers.clone(),
            };
            // every plan is made before one is kept, so a refusal leaves the project as it was
            let mut made = Vec::new();
            let mut all_whole = true;
            for layer in chosen {
                let mut app = App::new(lang, data);
                app.load_layer(file, &layer)?;
                let (lines, whole) = app.plan_report_checked()?;
                all_whole &= whole;
                for line in &lines {
                    println!("{line}");
                }
                made.push((layer, lines));
            }
            for (layer, lines) in made {
                for notice in eh3dfile::save_plan_since(file, &seen, &layer, &lines)? {
                    eprintln!("note: {notice}");
                }
                println!(
                    "{} kept in the branch {} of {}",
                    eh3dfile::result_name(&layers, &layer),
                    eh3dfile::KIT.branch,
                    file.display()
                );
            }
            Ok(if all_whole { 0 } else { 1 })
        }
        _ => Err(Fail::Usage(USAGE.into())),
    }
}

fn run(mut args: Vec<String>) -> Result<u8, Fail> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return Ok(0);
    }
    let mut take = |name: &str| -> Result<Option<String>, String> {
        match args.iter().position(|a| a == name) {
            Some(i) => {
                let v = args
                    .get(i + 1)
                    .ok_or_else(|| format!("{name} needs a value"))?
                    .clone();
                args.drain(i..=i + 1);
                Ok(Some(v))
            }
            None => Ok(None),
        }
    };
    let lang = match take("--lang").map_err(Fail::Usage)? {
        Some(c) => Lang::from_code(&c)
            .ok_or_else(|| Fail::Usage(format!("--lang '{c}' is not a language of the program")))?,
        None => Lang::En,
    };
    let data = take("--data")
        .map_err(Fail::Usage)?
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    let layer = take("--layer").map_err(Fail::Usage)?;
    if let Some(o) = args.iter().find(|a| a.starts_with("--")) {
        return Err(Fail::Usage(format!("{o}: unknown option")));
    }
    if args.len() > 1 && args[0] == "project" {
        return project(&args[1..], layer.as_deref(), lang, &data);
    }
    if args.len() != 1 || layer.is_some() {
        return Err(Fail::Usage(USAGE.into()));
    }
    let mut app = App::new(lang, &data);
    app.load_file(Path::new(&args[0]));
    let (lines, whole) = app.plan_report_checked()?;
    for line in lines {
        println!("{line}");
    }
    Ok(if whole { 0 } else { 1 })
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {}", e.message());
            ExitCode::from(e.code())
        }
    }
}
