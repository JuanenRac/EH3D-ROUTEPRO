// =============================================================================
// EH3D-ROUTEPRO - tests/routepro.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
use eh3d_drillpro::app::Input;
use eh3d_drillpro::i18n::{cell_width, Lang};
use eh3d_drillpro::job::Geometry;
use eh3d_drillpro::protocol::{run_steps, Simulator};
use eh3d_drillpro::screen::Screen;
use eh3d_routepro::app::App;
use eh3d_routepro::hpgl::{self, UNIT_MM};
use eh3d_routepro::job::plan_path;
use eh3d_routepro::texts::{tr, Text, ALL_TEXTS};
use eh3d_routepro::tools;
use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata")
}

fn read(name: &str) -> String {
    std::fs::read(data().join(name))
        .unwrap()
        .iter()
        .map(|&c| c as char)
        .collect()
}

fn render(app: &App) -> String {
    let mut s = Screen::default();
    app.render(&mut s);
    s.to_text()
}

#[test]
fn measure_plot_is_a_300_by_200_mm_rectangle() {
    let p = hpgl::parse(&read("MEASURE.PLT"));
    let b = p.bounds_mm().unwrap();
    assert!((b.2 - b.0 - 300.0).abs() < 1.0, "{b:?}");
    assert!((b.3 - b.1 - 200.0).abs() < 1.0, "{b:?}");
}

#[test]
fn pen_up_moves_split_polylines() {
    let p = hpgl::parse("IN;SP1;PU0,0;PD10,0,10,10;PU50,50;PD60,50;");
    assert_eq!(p.paths.len(), 2);
    assert_eq!(p.paths[0].points, vec![(0, 0), (10, 0), (10, 10)]);
    assert_eq!(p.paths[1].points, vec![(50, 50), (60, 50)]);
}

#[test]
fn absolute_and_relative_moves() {
    let p = hpgl::parse("PU0,0;PD;PA10,10;PR5,5;");
    assert_eq!(p.paths[0].points, vec![(0, 0), (10, 10), (15, 15)]);
}

#[test]
fn pens_select_the_tool() {
    let p = hpgl::parse("SP1;PU0,0;PD10,10;SP2;PU0,0;PD5,5;");
    assert_eq!(p.pens(), vec![1, 2]);
    assert_eq!(p.paths[1].pen, 2);
}

#[test]
fn unknown_commands_are_counted_not_fatal() {
    let p = hpgl::parse("IN;LT2;PU0,0;PD1,1;");
    assert_eq!(p.ignored, 1);
    assert_eq!(p.paths.len(), 1);
}

#[test]
fn every_real_plt_file_parses() {
    // `EH3D_LOCAL_DATA` may name a folder with more plot files; the sample files are always checked.
    let mut dirs = vec![data()];
    dirs.extend(std::env::var_os("EH3D_LOCAL_DATA").map(PathBuf::from));
    let mut files = vec![];
    for dir in dirs {
        if let Ok(rd) = std::fs::read_dir(dir) {
            files.extend(
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("plt"))),
            );
        }
    }
    assert!(!files.is_empty());
    for f in files {
        let text: String = std::fs::read(&f)
            .unwrap()
            .iter()
            .map(|&c| c as char)
            .collect();
        let p = hpgl::parse(&text);
        assert!(
            p.paths.iter().all(|x| x.points.len() >= 2),
            "{}",
            f.display()
        );
    }
}

/// Every plot file (`.plt`, `.hpgl`, `.hpg`) of the private collection of samples named by `EH3D_CORPUS`. Without the variable the
/// test says `SKIPPED`; with `EH3D_CORPUS_REQUIRED=1` a missing variable, a collection without plot files or a file that cannot be read
/// fails. A failure names the sample by its number only, so the content of a private file is never quoted.
#[test]
fn every_plot_file_of_the_private_samples_parses() {
    let required = std::env::var_os("EH3D_CORPUS_REQUIRED").is_some_and(|v| v == "1");
    let Some(root) = std::env::var_os("EH3D_CORPUS").map(PathBuf::from) else {
        assert!(
            !required,
            "EH3D_CORPUS_REQUIRED is set but EH3D_CORPUS is not"
        );
        println!("SKIPPED: every_plot_file_of_the_private_samples_parses needs EH3D_CORPUS");
        return;
    };
    let mut files = vec![];
    let mut stack = vec![root];
    let mut unreadable = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            unreadable += 1;
            continue;
        };
        for p in rd.flatten().map(|e| e.path()) {
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| {
                ["plt", "hpgl", "hpg"]
                    .iter()
                    .any(|w| x.eq_ignore_ascii_case(w))
            }) {
                files.push(p);
            }
        }
    }
    files.sort();
    let mut bad = vec![];
    let mut read = 0usize;
    for (n, f) in files.iter().enumerate() {
        let Ok(bytes) = std::fs::read(f) else {
            unreadable += 1;
            continue;
        };
        read += 1;
        let text: String = bytes.iter().map(|&c| c as char).collect();
        if !hpgl::parse(&text).paths.iter().all(|x| x.points.len() >= 2) {
            bad.push(format!("sample {n}: a path with fewer than two points"));
        }
    }
    println!("CORPUS-COUNT every_plot_file_of_the_private_samples_parses read={read} unreadable={unreadable}");
    assert_eq!(
        unreadable, 0,
        "{unreadable} samples or folders could not be read"
    );
    assert!(read > 0, "the collection has no plot file");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn tool_table_parses_fifteen_tools() {
    let t = tools::parse(&read("ROUTEPRO.RTD"));
    assert_eq!(t.len(), 15);
    assert_eq!((t[3].number, t[3].feed_xy_mm_min), (4, 500));
}

#[test]
fn planned_path_returns_to_the_surface() {
    let p = hpgl::parse("SP1;PU100,100;PD400,100,400,300;");
    let tool = tools::Tool {
        number: 1,
        depth_mm: 0.5,
        iterations: 2,
        feed_xy_mm_min: 1000,
        feed_z_mm_min: 500,
        spindle_rpm: 60000,
    };
    let (steps, end) = plan_path(&p.paths[0], &tool, (0, 0), &Geometry::default());
    let mut sim = Simulator::default();
    run_steps(&mut sim, &steps).unwrap();
    assert_eq!(sim.z_steps, 0, "Z must end where it started");
    assert!(steps.len() > 100);
    assert_eq!(
        end,
        (400, 300),
        "after the last pass the tool is at the last point of the path"
    );
    let _ = UNIT_MM;
}

#[test]
fn texts_exist_in_all_languages_and_cjk_is_wide() {
    for &k in ALL_TEXTS {
        let en = tr(Lang::En, k).contains('~');
        for l in Lang::ALL {
            let t = tr(l, k);
            assert!(!t.trim().is_empty());
            assert_eq!(t.contains('~'), en, "{k:?} {l:?}");
        }
        for l in [Lang::Zh, Lang::Ja] {
            assert!(tr(l, k).chars().any(|c| cell_width(c) == 2), "{k:?} {l:?}");
        }
    }
}

#[test]
fn menu_hotkeys_unique_per_language() {
    use Text::*;
    for l in Lang::ALL {
        let mut seen: Vec<String> = Vec::new();
        for k in [
            MenuLoad,
            MenuPaths,
            MenuTools,
            MenuConfig,
            MenuStart,
            MenuLanguage,
            MenuQuit,
        ] {
            let hot = tr(l, k).split('~').nth(1).unwrap().to_ascii_lowercase();
            assert!(!seen.contains(&hot), "{l:?}: {hot}");
            seen.push(hot);
        }
    }
}

#[test]
fn app_loads_a_plot_shows_paths_and_runs_to_the_end() {
    let mut app = App::new(Lang::En, &data());
    assert!(render(&app).contains("No file loaded"));
    app.load_file(&data().join("MEASURE.PLT"));
    app.handle(Input::Alt('p'));
    let t = render(&app);
    assert!(t.contains("Paths") && t.contains("Cut length"), "{t}");
    app.handle(Input::Esc);
    app.handle(Input::Alt('s'));
    let mut guard = 0;
    while app.tick_n(5) {
        guard += 1;
        assert!(guard < 100);
    }
    assert!(render(&app).contains("Done"));
}

#[test]
fn every_language_renders_every_screen() {
    for lang in Lang::ALL {
        let mut app = App::new(lang, &data());
        app.load_file(&data().join("FDEMO1.PLT"));
        for hot in ['l', 'p', 't', 'c', 's', 'g', 'q'] {
            app.handle(Input::Alt(hot));
            assert_eq!(render(&app).lines().count(), 25);
            app.handle(Input::Esc);
        }
    }
}

#[test]
fn language_menu_switches_to_japanese() {
    let mut app = App::new(Lang::En, &data());
    app.handle(Input::Alt('g'));
    for _ in 0..7 {
        app.handle(Input::Down);
    }
    app.handle(Input::Enter);
    assert_eq!(app.lang, Lang::Ja);
    assert!(render(&app).lines().next().unwrap().contains("読込"));
}

#[test]
fn a_dxf_drawing_and_a_gerber_outline_load_as_routing_paths() {
    let dir = std::env::temp_dir().join(format!("routepro-drawings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dxf = "0
SECTION
2
ENTITIES
0
LINE
10
0
20
0
11
40
21
0
0
LINE
10
40
20
0
11
40
21
20
0
ENDSEC
0
EOF
";
    std::fs::write(dir.join("board.dxf"), dxf).unwrap();
    let gerber = "%FSLAX33Y33*%
%MOMM*%
X0Y0D02*
X40000Y0D01*
X40000Y20000D01*
M02*";
    std::fs::write(dir.join("board.gko"), gerber).unwrap();
    std::fs::write(dir.join("copper.gbr"), gerber).unwrap();
    let mut app = App::new(Lang::En, &data());
    app.load_file(&dir.join("board.dxf"));
    assert_eq!(app.paths_loaded(), 1);
    app.load_file(&dir.join("board.gko"));
    assert_eq!(app.paths_loaded(), 1);
    // a Gerber file that does not say it is the outline is not cut
    app.load_file(&dir.join("copper.gbr"));
    assert_eq!(app.paths_loaded(), 1, "the board that was loaded is kept");
    assert!(
        render(&app).contains("copper.gbr"),
        "the operator is told which file was refused"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_project_has_eight_languages_and_reads_the_codes_of_earlier_settings() {
    use eh3d_drillpro::cli::parse_prefs;
    let codes: Vec<&str> = Lang::ALL.iter().map(|l| l.code()).collect();
    assert_eq!(codes, ["en", "es", "it", "de", "fr", "pt", "zh", "ja"]);
    assert_eq!(parse_prefs("pt-br").lang, Some(Lang::Pt));
    assert_eq!(parse_prefs("fr-ca").lang, Some(Lang::Fr));
    // a language the program has no more: the default is used
    assert_eq!(parse_prefs("ru").lang, None);
}

#[test]
fn a_plot_with_a_number_that_cannot_be_read_is_not_taken() {
    let dir = std::env::temp_dir().join(format!("eh3d_routepro_unread_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // dropping the bad number would pair the coordinates after it the other way round
    for (name, text) in [
        ("letter.plt", "PU0,0;PD100,2O0,300,300;PU;\n"),
        ("odd.plt", "PU0,0;PD100,200,300;PU;\n"),
        // a number only to a computer: the older reader made it the end of the table, this one leaves it out; either way the plot is refused
        ("infinite.plt", "PU0,0;PD100,inf,300,300;PU;\n"),
        ("huge.plt", "PU0,0;PD100,200,1e999,300;PU;\n"),
    ] {
        let file = dir.join(name);
        std::fs::write(&file, text).unwrap();
        let mut app = App::new(Lang::En, &data());
        app.load_file(&file);
        let why = app.plan_report().expect_err("the plot was taken");
        assert!(why.contains("EH3D-FORMATS-00"), "{name}: {why}");
    }
    let file = dir.join("clean.plt");
    std::fs::write(&file, "PU0,0;PD100,200,300,300;PU;\n").unwrap();
    let mut app = App::new(Lang::En, &data());
    app.load_file(&file);
    let report = app.plan_report();
    assert!(report.is_ok(), "{report:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
