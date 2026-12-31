// =============================================================================
// EH3D-ROUTEPRO - tests/routing_rules.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The sizes, the panel, the order of the cuts and what a person is told or refused. No machine: a port that is not there at most.

use std::path::{Path, PathBuf};
use std::process::Command;

use eh3d_drillpro::app::Input;
use eh3d_drillpro::classic::engine::ClassicEngine;
use eh3d_drillpro::classic::ClassicApp;
use eh3d_drillpro::i18n::Lang;
use eh3d_drillpro::job::{JobOptions, Panel, TabPlacement, Tabs};
use eh3d_drillpro::protocol::connection::{ConnectionConfig, Kind};
use eh3d_drillpro::screen::Screen;
use eh3d_drillpro::textapp::TextApp;
use eh3d_routepro::app::App;

/// A closed square of 40 mm that starts 10 mm from the origin.
const SQUARE: &str = "IN;SP1;PU400,400;PD2000,400,2000,2000,400,2000,400,400;\n";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn testdata(name: &str) -> String {
    let bytes = std::fs::read(root().join("testdata").join(name)).unwrap();
    bytes.iter().map(|&b| b as char).collect()
}

/// A folder with the machine file and the tool table of the test data (the machine file with one value changed) and the square.
fn folder(tag: &str, change: Option<(&str, &str)>) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3d-route-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut rcf = testdata("ROUTEPRO.RCF");
    if let Some((from, to)) = change {
        assert!(rcf.contains(from), "{from}");
        rcf = rcf.replacen(from, to, 1);
    }
    std::fs::write(dir.join("ROUTEPRO.RCF"), rcf).unwrap();
    std::fs::write(dir.join("ROUTEPRO.RTD"), testdata("ROUTEPRO.RTD")).unwrap();
    std::fs::write(dir.join("SQUARE.PLT"), SQUARE).unwrap();
    dir
}

fn square(tag: &str, change: Option<(&str, &str)>) -> App {
    let dir = folder(tag, change);
    let mut app = App::new(Lang::En, &dir);
    app.load_file(&dir.join("SQUARE.PLT"));
    app
}

fn unreachable_machine() -> ConnectionConfig {
    ConnectionConfig {
        kind: Kind::Rs232,
        rs232_port: "COM199".into(),
        ..Default::default()
    }
}

fn width(app: &App) -> f64 {
    let b = ClassicEngine::bounds(app).unwrap();
    b.2 - b.0
}

#[test]
fn the_scale_and_the_unit_of_the_machine_file_size_the_cut() {
    assert!((width(&square("plain", None)) - 40.0).abs() < 0.1);
    let twice = square(
        "scale",
        Some(("1.0000        * Scale X", "2.0000        * Scale X")),
    );
    assert!((width(&twice) - 80.0).abs() < 0.1, "{}", width(&twice));
    let hundredth = square(
        "unit",
        Some(("2             * 0: 1/10", "3             * 0: 1/10")),
    );
    assert!(
        (width(&hundredth) - 16.0).abs() < 0.1,
        "{}",
        width(&hundredth)
    );
    // the job itself, not only the figures: the first point of the doubled square is twice as far from the origin
    let mut app = twice;
    ClassicEngine::start(&mut app);
    let view = ClassicEngine::job_view(&app).expect("a job");
    assert!((view.x_mm - 22.5).abs() < 0.1, "{}", view.x_mm);
    let none = square(
        "zero",
        Some(("1.0000        * Scale X", "0.0000        * Scale X")),
    );
    assert!(none.plan_report().is_err());
}

#[test]
fn copies_closer_than_the_cutter_are_refused() {
    for (pitch, refused) in [(41.0, true), (43.0, false)] {
        let mut app = square("panel", None);
        let mut connection = ConnectionConfig::default();
        connection.tuning.cutter_mm[0] = Some(2.0);
        app.set_connection(connection);
        let options = JobOptions {
            panel: Some(Panel {
                columns: 2,
                rows: 1,
                pitch_mm: (pitch, 0.0),
                tabs: None,
            }),
            ..JobOptions::default()
        };
        ClassicEngine::set_job_options(&mut app, options);
        assert_eq!(app.plan_report().is_err(), refused, "pitch {pitch}");
    }
}

#[test]
fn the_bridge_left_by_a_tab_is_as_wide_as_asked() {
    let square = eh3d_routepro::hpgl::parse(SQUARE).paths;
    let options = JobOptions {
        panel: Some(Panel {
            columns: 1,
            rows: 1,
            pitch_mm: (0.0, 0.0),
            tabs: Some(Tabs {
                per_side: 1,
                width_mm: 3.0,
                placement: TabPlacement::Even,
            }),
        }),
        ..JobOptions::default()
    };
    let (paths, _) = eh3d_routepro::job::select_paths_with(&square, &options, (0.0, 0.0), |_| 2.0);
    let cut: f64 = paths
        .iter()
        .flat_map(|p| p.points.windows(2))
        .map(|w| f64::from(w[1].0 - w[0].0).hypot(f64::from(w[1].1 - w[0].1)) * 0.025)
        .sum();
    // four gaps of the bridge and the cutter
    assert!((160.0 - cut - 4.0 * 5.0).abs() < 0.2, "{cut}");
    assert!(!eh3d_routepro::job::loose_outlines(
        &square,
        &options,
        |_| 2.0
    ));
}

#[test]
fn the_outline_of_the_example_board_is_cut_last() {
    let example = std::fs::read_to_string(root().join("examples/05_board_outline.plt")).unwrap();
    let paths = eh3d_routepro::hpgl::parse(&example).paths;
    let (out, _) = eh3d_routepro::job::select_paths(&paths, &JobOptions::default(), (0.0, 0.0));
    assert_eq!(out.len(), paths.len());
    assert_eq!(out.last().unwrap().pen, 1, "the outline is cut with pen 1");
    assert_eq!(out.first().unwrap().pen, 2);
}

#[test]
fn a_pen_the_table_does_not_give_shows_what_it_is_cut_with_and_is_said_without_a_table() {
    let dir = folder("tools", None);
    std::fs::remove_file(dir.join("ROUTEPRO.RTD")).unwrap();
    let mut app = App::new(Lang::En, &dir);
    app.load_file(&dir.join("SQUARE.PLT"));
    let row = &ClassicEngine::tool_rows(&app)[0];
    assert_eq!(row.cells, ["00.10", "01", "1000", "0500", "60000"]);
    let plan = app.plan_report().unwrap().join("\n");
    assert!(plan.contains("Not in the tool table"), "{plan}");
}

#[test]
fn a_real_machine_is_not_driven_with_the_built_in_configuration() {
    let dir = folder("builtin", None);
    std::fs::remove_file(dir.join("ROUTEPRO.RCF")).unwrap();
    let mut app = App::new(Lang::En, &dir);
    app.load_file(&dir.join("SQUARE.PLT"));
    app.set_connection(unreachable_machine());
    ClassicEngine::start(&mut app);
    assert!(ClassicEngine::pending_summary(&app).is_none());
    assert!(ClassicEngine::job_view(&app).is_none());
    let refusal = eh3d_routepro::texts::tr(Lang::En, eh3d_routepro::texts::Text::NoConfigFile);
    assert_eq!(ClassicEngine::error(&app), Some(refusal));
}

#[test]
fn a_start_after_a_file_that_could_not_be_read_only_says_which_is_loaded() {
    let mut app = square("stale", None);
    app.load_file(Path::new("no-such-plot.plt"));
    ClassicEngine::start(&mut app);
    assert!(ClassicEngine::job_view(&app).is_none());
    let said = ClassicEngine::error(&app).unwrap_or_default();
    assert!(said.contains("SQUARE.PLT"), "{said}");
    ClassicEngine::start(&mut app);
    assert!(ClassicEngine::job_view(&app).is_some());
}

#[test]
fn a_configuration_that_is_loaded_brings_its_board_thickness() {
    let mut app = square("board", None);
    let other = folder(
        "board-other",
        Some(("1.00          * Board", "2.40          * Board")),
    );
    ClassicEngine::load_config_from(&mut app, &other.join("ROUTEPRO.RCF")).unwrap();
    app.set_connection(unreachable_machine());
    ClassicEngine::start(&mut app);
    let summary = ClassicEngine::pending_summary(&app)
        .unwrap_or_else(|| panic!("{:?}", ClassicEngine::error(&app)))
        .join("\n");
    assert!(summary.contains("2.40 mm"), "{summary}");
}

#[test]
fn the_screen_says_that_a_job_on_a_machine_failed() {
    let dir = folder("failed", None);
    let mut app = App::new(Lang::En, &dir);
    let mut connection = unreachable_machine();
    connection.tuning.confirm_start = false;
    app.set_connection(connection);
    let mut a = ClassicApp::with_engine(app);
    a.load_file(&dir.join("SQUARE.PLT"));
    a.handle(Input::Char('s'));
    for _ in 0..4000 {
        if !a.tick() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let mut screen = Screen::default();
    a.render(&mut screen);
    let t = screen.to_text();
    assert!(t.contains("Job failed") && t.contains("Done: 0 / 1"), "{t}");
}

#[test]
fn a_plan_with_a_path_left_out_ends_with_1() {
    let dir = folder("exit", None);
    // 600 mm away: outside any table of the machine
    std::fs::write(dir.join("FAR.PLT"), "IN;SP1;PU24000,400;PD24400,400;\n").unwrap();
    let run = |file: &str| {
        Command::new(env!("CARGO_BIN_EXE_routepro-plan"))
            .arg(dir.join(file))
            .arg("--data")
            .arg(&dir)
            .output()
            .unwrap()
            .status
            .code()
    };
    assert_eq!(run("SQUARE.PLT"), Some(0));
    assert_eq!(run("FAR.PLT"), Some(1));
}

#[test]
fn the_launchers_do_not_start_with_the_files_of_the_tests() {
    for launcher in ["run.bat", "run.sh"] {
        let s = std::fs::read_to_string(root().join(launcher)).unwrap();
        assert!(!s.contains("testdata"), "{launcher}");
    }
}
