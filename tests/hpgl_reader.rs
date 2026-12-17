// =============================================================================
// EH3D-ROUTEPRO - tests/hpgl_reader.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The reader of the plot files (`eh3d-parser-hpgl`, the one shared by the suite) against the reader the program used before (the formats of the
//! Bungard machines): the same paths, pens and job on every plot the older one could read, and a plot with a number that is not finite refused.

use eh3d_bungard_formats::hpgl as older;
use eh3d_drillpro::job::Geometry;
use eh3d_drillpro::protocol::job::JobMachine;
use eh3d_routepro::hpgl::{self, Polyline};
use eh3d_routepro::job::plan_route_job;
use eh3d_routepro::tools::Tool;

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

fn machine() -> JobMachine {
    JobMachine {
        geometry: Geometry::with_correction(0.9992, 0.9998, 0.8988),
        offset_mm: (2.5, 2.5),
        max_depth_mm: 37.3,
        base_mm: 12.0,
        board_mm: 1.6,
        distance_tool_board_mm: 16.0,
        xy_search_steps: 26_613,
    }
}

fn tool(number: u8) -> Tool {
    Tool {
        number,
        depth_mm: 0.4,
        iterations: 2,
        feed_xy_mm_min: 1000,
        feed_z_mm_min: 500,
        spindle_rpm: 60_000,
    }
}

/// The plots of the release (the examples), the ones of the test data and some written here that use every command the reader follows.
fn plots() -> Vec<(String, String)> {
    let mut all = Vec::new();
    for folder in ["examples", "testdata"] {
        for entry in std::fs::read_dir(root(folder)).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
            if ext == "plt" {
                all.push((name, latin1(&path.to_string_lossy())));
            }
        }
    }
    for (k, text) in [
        "IN;SP1;PU0,0;PD400,0,400,800;SP2;PU40,40;PD80,80;PU;SP0;",
        "IN;PU100,100;PR;PD50,0,0,50;PA;PD0,0;",
        "IN;SP1;PU100,100;CI50;PU200,200;PD300,300;",
        "PU100,0;PD;AA0,0,90;PU0,0;AR10,10,-720,3;",
        "IP0,0,400,400;SC0,10,0,10;PU0,0;PD10,10;AA5,5,360;CI2;",
        "IN;LT2;PU0,0;PD1,1;VS5;FS3;",
        "",
    ]
    .into_iter()
    .enumerate()
    {
        all.push((format!("written {k}"), text.to_string()));
    }
    assert!(all.len() >= 12, "the plots were not found");
    all
}

#[test]
fn both_readers_give_the_same_paths_pens_and_commands_left_out() {
    for (name, text) in plots() {
        for segments in [72, 36, 12] {
            let now = hpgl::parse_with(&text, segments);
            let before = older::parse_with(&text, segments);
            assert_eq!(now.ignored, before.ignored, "{name} ({segments})");
            let paths: Vec<(u8, &Vec<(i32, i32)>)> =
                now.paths.iter().map(|p| (p.pen, &p.points)).collect();
            let was: Vec<(u8, &Vec<(i32, i32)>)> =
                before.paths.iter().map(|p| (p.pen, &p.points)).collect();
            assert_eq!(paths, was, "{name} ({segments})");
        }
    }
}

#[test]
fn the_job_planned_from_either_reader_is_the_same_byte_for_byte() {
    for (name, text) in plots() {
        let now = hpgl::parse(&text);
        let before: Vec<Polyline> = older::parse(&text)
            .paths
            .into_iter()
            .map(|p| Polyline {
                pen: p.pen,
                points: p.points,
            })
            .collect();
        let tools = [tool(1), tool(2)];
        let a = plan_route_job(&now.paths, &tools, &machine());
        let b = plan_route_job(&before, &tools, &machine());
        assert_eq!(a, b, "{name}");
    }
}

#[test]
fn the_checks_of_a_file_tell_what_they_told_before_on_every_plot_that_was_read_clean() {
    for (name, text) in plots() {
        let before: Vec<String> = older::diagnose(&text)
            .iter()
            .map(ToString::to_string)
            .collect();
        let now: Vec<String> = hpgl::diagnose(&text)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(now, before, "{name}");
    }
}

#[test]
fn a_number_that_is_not_finite_is_refused_where_the_older_reader_took_the_largest_whole_number() {
    for field in ["inf", "-inf", "nan", "1e999", "-1e999"] {
        let text = format!("IN;SP1;PU0,0;PD400,{field},800,800;PU;");
        // what the older one did: the field became a coordinate at the end of the table, and no check told it
        assert!(older::diagnose(&text).is_empty(), "{field}");
        let moved = older::parse(&text);
        if field != "nan" {
            assert!(
                moved
                    .paths
                    .iter()
                    .flat_map(|p| p.points.iter())
                    .any(|q| q.1 == i32::MAX || q.1 == i32::MIN),
                "{field}"
            );
        }
        // what happens now: the plot is refused by the check the program makes before it takes a plot
        let told = hpgl::diagnose(&text);
        assert_eq!(told.len(), 1, "{field}: {told:?}");
        assert_eq!(
            told[0].code,
            eh3d_bungard_formats::error::Code::HpglBadNumber,
            "{field}"
        );
        assert_eq!(told[0].line, Some(1), "{field}");
        // and the reading itself never puts the field in as a coordinate
        let now = hpgl::parse(&text);
        assert!(
            now.paths
                .iter()
                .flat_map(|p| p.points.iter())
                .all(|q| q.0.abs() < 100_000 && q.1.abs() < 100_000),
            "{field}"
        );
    }
}

#[test]
fn a_number_that_cannot_be_read_is_told_once() {
    let told = hpgl::diagnose("PU0,0;PD10,x,20,30;PD5,inf;");
    // `x` was told by the older checks and `inf` by the reader of the suite: one word for each
    assert_eq!(told.len(), 2, "{told:?}");
    assert_eq!(told[0].line, Some(1));
    assert_eq!(told[1].line, Some(1));
}

#[test]
fn a_plain_plot_is_read_inside_the_limits_of_the_file() {
    use eh3d_bungard_formats::limits::{LimitVerdict, ReaderLimits};
    let limits = ReaderLimits::default();
    let (plot, verdict) = hpgl::parse_limited("PU0,0;PD5,5;", 72, &limits).unwrap();
    assert_eq!(plot.paths.len(), 1);
    assert!(matches!(verdict, LimitVerdict::Ok));
}
