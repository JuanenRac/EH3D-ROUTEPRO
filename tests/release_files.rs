// =============================================================================
// EH3D-ROUTEPRO - tests/release_files.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The files that travel with every release: the basic configuration and the examples, from a square to a hundred thousand points.

use eh3d_drillpro::config;
use eh3d_routepro::{hpgl, tools};

fn root(rel: &str) -> String {
    format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"))
}

fn latin1(path: &str) -> String {
    std::fs::read(path)
        .unwrap()
        .iter()
        .map(|&c| c as char)
        .collect()
}

/// The examples with the points and pens each one has (the list in `examples/README.txt` is written by the same script).
const EXAMPLES: [(&str, usize, usize); 9] = [
    ("01_square.plt", 5, 1),
    ("02_two_pens.plt", 10, 2),
    ("03_circle.plt", 73, 1),
    ("04_rounded_rectangle.plt", 37, 1),
    ("05_board_outline.plt", 5 + 4 * 17, 2),
    ("06_gear_24_teeth.plt", 97 + 49, 2),
    ("07_spiral_2000_points.plt", 2001, 1),
    ("08_long_path_20000_points.plt", 20_001, 1),
    ("09_huge_100000_points.plt", 120_002, 2),
];

#[test]
fn every_example_is_read_with_its_points_and_pens() {
    for (name, points, pens) in EXAMPLES {
        let plot = hpgl::parse(&latin1(&root(&format!("examples/{name}"))));
        let got: usize = plot.paths.iter().map(|p| p.points.len()).sum();
        assert_eq!(got, points, "{name}");
        assert_eq!(plot.pens().len(), pens, "{name}");
        assert_eq!(plot.ignored, 0, "{name}");
        // everything is inside the table of the basic configuration (495 x 325 mm)
        let (x0, y0, x1, y1) = plot.bounds_mm().unwrap();
        assert!(
            x0 >= 0.0 && y0 >= 0.0 && x1 <= 495.0 && y1 <= 325.0,
            "{name}"
        );
    }
}

#[test]
fn no_example_is_missing_from_the_list() {
    let mut on_disk: Vec<String> = std::fs::read_dir(root("examples"))
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".plt"))
        .collect();
    on_disk.sort();
    let listed: Vec<String> = EXAMPLES.iter().map(|e| e.0.to_string()).collect();
    assert_eq!(on_disk, listed);
}

#[test]
fn the_basic_configuration_is_read_whole() {
    let c = config::parse(&latin1(&root("config/ROUTEPRO.RCF"))).expect("the machine file");
    let s = c.route_settings().expect("typed values");
    assert_eq!(s.clip_mm, (495.0, 325.0));
    assert_eq!(s.unit, config::CoordUnit::PlotterStep);
    assert_eq!(s.chord_angle, 5);
    assert_eq!(s.interface, 4, "no machine: the simulator");
    assert_eq!(c.directory, r".\examples");
    assert_eq!(c.default_extension, "*.PLT");
    let t = tools::parse(&latin1(&root("config/ROUTEPRO.RTD")));
    assert_eq!(t.len(), 15);
    assert!(t.iter().any(|t| t.number == 1));
    // as shipped no line cuts deep: the depth is for the person to write (the isolation plots use pens 1 and 2)
    for tool in &t {
        assert!(
            tool.depth_mm <= 0.1,
            "tool {}: {} mm",
            tool.number,
            tool.depth_mm
        );
        assert_eq!(tool.iterations, 1, "tool {}", tool.number);
    }
    // the depth is measured from the top of the configured board: the usual 1.6 mm, never thinner than it
    assert!(s.board_mm >= 1.6, "board {}", s.board_mm);
}

#[test]
fn the_basic_configuration_is_rewritten_without_losing_its_explanations() {
    let text = latin1(&root("config/ROUTEPRO.RCF"));
    let c = config::parse(&text).unwrap();
    let s = c.route_settings().unwrap();
    let out = config::rewrite(&text, &s, r".\examples", "*.PLT", true);
    assert_eq!(
        out.matches('*').count(),
        text.matches('*').count(),
        "the comments are kept"
    );
    assert_eq!(config::parse(&out).unwrap().route_settings().unwrap(), s);
}

#[test]
fn the_configuration_guide_exists_in_the_eight_languages() {
    for lang in ["eng", "spa", "deu", "fra", "ita", "por", "zho", "jpn"] {
        let p = root(&format!("config/GUIDE_{lang}.txt"));
        let text = std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("{p}"));
        for needle in [
            "ROUTEPRO.RCF",
            "ROUTEPRO.RTD",
            "machine.cfg",
            "01_square.plt",
        ] {
            assert!(text.contains(needle), "{lang}: {needle}");
        }
    }
}

/// The number of tests that the eight READMEs state is the number of tests written in `src/`, `tests/`, `protocol/`. One of the two tests of the programs is compiled in each build, so they count once.
#[test]
fn the_documents_state_the_number_of_tests_that_exist() {
    fn count(dir: &std::path::Path, marker: &str, total: &mut usize) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for path in entries.flatten().map(|e| e.path()) {
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "target") {
                    count(&path, marker, total);
                }
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                let code: Vec<&str> = text.lines().map(str::trim).collect();
                *total += code.iter().filter(|l| **l == marker).count();
                *total -= code
                    .windows(2)
                    .filter(|w| w[0] == "#[cfg(feature = \"console\")]" && w[1] == marker)
                    .count();
            }
        }
    }
    // the marker is built here so that this line is not counted
    let marker = format!("#[{}]", "test");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut total = 0;
    for dir in ["src", "tests", "protocol"] {
        count(&root.join(dir), &marker, &mut total);
    }
    let read = |name: &str| {
        std::fs::read_to_string(root.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    for name in [
        "README.md",
        "README_spa.md",
        "README_deu.md",
        "README_fra.md",
        "README_ita.md",
        "README_jpn.md",
        "README_zho.md",
        "README_por.md",
    ] {
        let text = read(name);
        assert!(
            text.contains(&format!("| {total} |")),
            "{name} does not say {total} tests in At a glance"
        );
        assert!(
            text.matches(&total.to_string()).count() >= 3,
            "{name} does not say {total} tests in each of its places"
        );
    }
}
