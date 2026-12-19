// =============================================================================
// EH3D-ROUTEPRO - tests/route_job.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
use eh3d_drillpro::job::Geometry;
use eh3d_drillpro::protocol::execute::{run_items, Hooks, Outcome};
use eh3d_drillpro::protocol::job::{Item, JobMachine, Pause};
use eh3d_drillpro::protocol::safety::{Machine, Verified};
use eh3d_drillpro::protocol::{Pacing, Simulator};
use eh3d_routepro::hpgl::Polyline;
use eh3d_routepro::job::{
    check_tools, default_tool, plan_path_levelled, plan_path_with, plan_route_job,
    plan_route_job_marked, tool_for,
};
use eh3d_routepro::tools::Tool;

struct Auto {
    pauses: Vec<Pause>,
}

impl Hooks for Auto {
    fn pause(&mut self, p: Pause) -> bool {
        self.pauses.push(p);
        true
    }
    fn progress(&mut self, _next: usize, _total: usize) {}
    fn cancelled(&mut self) -> bool {
        false
    }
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

fn paths() -> Vec<Polyline> {
    vec![
        Polyline {
            pen: 1,
            points: vec![(0, 0), (400, 0), (400, 400)],
        },
        Polyline {
            pen: 1,
            points: vec![(800, 800), (1200, 800)],
        },
        Polyline {
            pen: 2,
            points: vec![(200, 200), (600, 200)],
        },
    ]
}

#[test]
fn the_job_has_the_dialogs_of_each_tool_and_ends_with_the_drivers_off() {
    let items = plan_route_job(&paths(), &[tool(1), tool(2)], &machine());
    let pauses: Vec<Pause> = items
        .iter()
        .filter_map(|i| {
            if let Item::Pause(p) = i {
                Some(*p)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        pauses,
        vec![
            Pause::ToolChange { tool: 1 },
            Pause::SpindleStart,
            Pause::ToolChange { tool: 2 }
        ]
    );
    // the last item switches the drivers off (0xC0 latch value)
    let Some(Item::Latch(ops)) = items.last() else {
        panic!("the job must end with a latch write")
    };
    assert!(format!("{ops:?}").contains("192"), "{ops:?}");
}

#[test]
fn the_job_runs_on_the_machine_and_the_head_comes_back_to_the_origin() {
    let items = plan_route_job(&paths(), &[tool(1), tool(2)], &machine());
    let mut m = Machine::new(Simulator::default());
    m.set_pacing(Pacing::Bytes);
    m.connect().unwrap();
    m.arm(Verified::all()).unwrap();
    let mut h = Auto { pauses: vec![] };
    assert_eq!(
        run_items(&mut m, &items, &mut h).unwrap(),
        Outcome::Completed
    );
    assert_eq!(h.pauses.len(), 3);
    assert!(m.transport().elapsed_us > 1_000_000);
}

#[test]
fn an_empty_plot_still_homes_and_finishes_without_touching_the_spindle() {
    let items = plan_route_job(&[], &[], &machine());
    assert!(!items.iter().any(|i| matches!(i, Item::Pause(_))));
    assert!(items.len() > 5);
}

#[test]
fn every_path_has_a_mark_on_the_item_that_cuts_it() {
    let (items, marks) = plan_route_job_marked(&paths(), &[tool(1), tool(2)], &machine(), None);
    assert_eq!(marks.len(), 3, "one mark for each path");
    assert!(
        marks.windows(2).all(|w| w[0] < w[1]),
        "in the order of the plan"
    );
    for &m in &marks {
        assert!(matches!(&items[m], Item::Steps(s) if s.len() > 100), "{m}");
    }
    // the plan is the same with or without the marks
    assert_eq!(
        items,
        plan_route_job(&paths(), &[tool(1), tool(2)], &machine())
    );
}

#[test]
fn a_path_with_no_points_is_done_at_once() {
    let mut p = paths();
    p.insert(
        1,
        Polyline {
            pen: 1,
            points: Vec::new(),
        },
    );
    let (_, marks) = plan_route_job_marked(&p, &[tool(1), tool(2)], &machine(), None);
    assert_eq!(marks.len(), 4, "the count of marks is the count of paths");
    assert!(marks.windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn the_pen_the_table_does_not_give_is_cut_with_the_one_cautious_tool() {
    assert_eq!(tool_for(&[tool(1)], 7), default_tool(7));
    assert_eq!(tool_for(&[tool(1)], 1), tool(1));
    let d = default_tool(3);
    assert_eq!(d.number, 3);
    assert_eq!((d.iterations, d.depth_mm), (1, 0.1));
}

#[test]
fn a_flat_table_cuts_the_same_with_the_levelled_and_the_plain_planner() {
    let path = &paths()[0];
    let g = machine().geometry;
    let plain = plan_path_with(path, &tool(1), (0, 0), &g, 1.0);
    let levelled = plan_path_levelled(path, &tool(1), (0, 0), &g, 1.0, &|_, _| 0.0);
    assert_eq!(plain, levelled);
}

fn rack(places: usize) -> eh3d_drillpro::protocol::job::Rack {
    eh3d_drillpro::protocol::job::Rack::new(
        (0..places)
            .map(|i| (540.0, 20.0 + 20.0 * i as f64, 30.0))
            .collect(),
    )
}

#[test]
fn on_a_machine_with_the_changer_the_operator_is_never_asked_for_a_tool() {
    use eh3d_routepro::job::plan_route_job_atc_marked;
    let (items, marks) = plan_route_job_atc_marked(
        &paths(),
        &[tool(1), tool(2)],
        &machine(),
        None,
        Some(&rack(4)),
    );
    let pauses: Vec<Pause> = items
        .iter()
        .filter_map(|i| match i {
            Item::Pause(p) => Some(*p),
            _ => None,
        })
        .collect();
    // only the start of the spindle is the operator's (once); the tools are taken from the rack
    assert_eq!(pauses, vec![Pause::SpindleStart]);
    assert_eq!(marks.len(), 3, "a mark for each path");
    // the exchanges (the auxiliary output opens and closes the chuck) make the plan longer than the same job changed by hand
    let (by_hand, _) = plan_route_job_marked(&paths(), &[tool(1), tool(2)], &machine(), None);
    assert!(items.len() > by_hand.len() + 8);
    // the head goes to the bar: it travels as far as place 2 (the last tool used) along X more than the paths need
    let far = items
        .iter()
        .filter(|i| matches!(i, Item::Steps(s) if s.len() > 4000))
        .count();
    assert!(far >= 4, "{far}");
}

#[test]
fn the_job_with_the_changer_runs_to_the_end_and_comes_back_to_the_origin() {
    use eh3d_routepro::job::plan_route_job_atc_marked;
    let (items, _) = plan_route_job_atc_marked(
        &paths(),
        &[tool(1), tool(2)],
        &machine(),
        None,
        Some(&rack(4)),
    );
    let mut m = Machine::new(Simulator::default());
    m.set_pacing(Pacing::Bytes);
    m.connect().unwrap();
    m.arm(Verified::all()).unwrap();
    let mut h = Auto { pauses: vec![] };
    assert_eq!(
        run_items(&mut m, &items, &mut h).unwrap(),
        Outcome::Completed
    );
    assert_eq!(h.pauses, vec![Pause::SpindleStart]);
}

#[test]
fn without_a_rack_the_plan_is_the_one_of_before() {
    use eh3d_routepro::job::plan_route_job_atc_marked;
    let a = plan_route_job_marked(&paths(), &[tool(1), tool(2)], &machine(), None);
    let b = plan_route_job_atc_marked(&paths(), &[tool(1), tool(2)], &machine(), None, None);
    assert_eq!(a, b);
}

#[test]
fn by_hand_the_router_stops_the_spindle_before_asking_for_the_next_cutter_and_starts_it_after() {
    for node in [false, true] {
        let mut m = machine();
        m.geometry.tuning.spindle_node = node;
        let mut two = paths();
        two.push(Polyline {
            pen: 2,
            points: vec![(0, 0), (300, 300)],
        });
        let items = plan_route_job(&two, &[tool(1), tool(2)], &m);
        let at: Vec<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, i)| matches!(i, Item::Pause(Pause::ToolChange { .. })))
            .map(|(k, _)| k)
            .collect();
        assert_eq!(at.len(), 2, "node: {node}");
        let stops = |s: &[Item]| {
            if node {
                s.iter().any(|i| matches!(i, Item::Spindle { rpm: 0, .. }))
            } else {
                eh3d_drillpro::protocol::job::flatten_bytes(s).contains(&0xD2)
            }
        };
        let starts = |s: &[Item]| {
            if node {
                s.iter()
                    .any(|i| matches!(i, Item::Spindle { rpm, .. } if *rpm > 0))
            } else {
                eh3d_drillpro::protocol::job::flatten_bytes(s).contains(&0x90)
            }
        };
        assert!(stops(&items[at[0]..at[1]]), "node: {node}");
        assert!(starts(&items[at[1]..]), "node: {node}");
    }
}

#[test]
fn a_tool_with_settings_the_planner_cannot_use_refuses_the_job_naming_its_pen() {
    let paths = vec![
        Polyline {
            pen: 1,
            points: vec![(0, 0), (400, 0)],
        },
        Polyline {
            pen: 2,
            points: vec![(0, 0), (0, 400)],
        },
    ];
    let good = tool(1);
    let mut bad = tool(2);
    assert_eq!(
        check_tools(&paths, &[good.clone(), bad.clone()], &machine()),
        Ok(())
    );
    bad.iterations = 0;
    assert_eq!(
        check_tools(&paths, &[good.clone(), bad.clone()], &machine()),
        Err(2)
    );
    bad.iterations = 1;
    bad.depth_mm = f64::NAN;
    assert_eq!(
        check_tools(&paths, &[good.clone(), bad.clone()], &machine()),
        Err(2)
    );
    bad.depth_mm = 99.0; // deeper than the machine goes
    assert_eq!(
        check_tools(&paths, &[good.clone(), bad.clone()], &machine()),
        Err(2)
    );
    bad.depth_mm = 0.1;
    bad.feed_xy_mm_min = 0;
    assert_eq!(check_tools(&paths, &[good, bad], &machine()), Err(2));
    // a pen that the table does not give uses the cautious tool, which is valid
    assert_eq!(check_tools(&paths, &[], &machine()), Ok(()));
}

#[test]
fn a_height_map_that_asks_for_more_than_the_limit_refuses_the_job_naming_the_point() {
    use eh3d_levelling::{Grid, HeightMap};
    use eh3d_routepro::job::check_levelling;
    let unit = eh3d_routepro::hpgl::UNIT_MM;
    let at = |mm: f64| (mm / unit).round() as i32;
    let paths = vec![Polyline {
        pen: 1,
        points: vec![(at(10.0), at(10.0)), (at(90.0), at(90.0))],
    }];
    let mut m = machine();
    m.offset_mm = (0.0, 0.0);
    let grid = Grid::new((0.0, 0.0, 100.0, 100.0), 2, 2);
    let flat = HeightMap::flat(grid, 0.0);
    assert_eq!(check_levelling(&paths, &m, Some(&flat), 2.0), Ok(()));
    assert_eq!(check_levelling(&paths, &m, None, 2.0), Ok(()));
    // the far corner is 5 mm higher or lower: the correction grows along the path past 2 mm
    for corner in [5.0, -5.0] {
        let mut tilted = HeightMap::flat(grid, 0.0);
        tilted.set(3, corner).unwrap();
        let found = check_levelling(&paths, &m, Some(&tilted), 2.0).unwrap_err();
        assert!(
            found.lift_mm.abs() > 2.0 && found.lift_mm.signum() == corner.signum(),
            "{found:?}"
        );
        assert!(found.x_mm > 10.0 && found.y_mm > 10.0, "{found:?}");
        // the same map is fine when the file allows more, and a limit that is not a number refuses everything
        assert_eq!(check_levelling(&paths, &m, Some(&tilted), 10.0), Ok(()));
        assert!(check_levelling(&paths, &m, Some(&tilted), f64::NAN).is_err());
        // no paths, nothing to refuse
        assert_eq!(check_levelling(&[], &m, Some(&tilted), 0.1), Ok(()));
    }
}

#[test]
fn the_cut_is_offset_by_the_radius_of_the_cutter() {
    use eh3d_routepro::hpgl::{Polyline, UNIT_MM};
    // a square of 10 mm and a cutter of 2 mm: the centre of the cutter goes 1 mm outside it
    let side = (10.0 / UNIT_MM) as i32;
    let square = Polyline {
        pen: 1,
        points: vec![(0, 0), (side, 0), (side, side), (0, side), (0, 0)],
    };
    let moved =
        eh3d_routepro::offset::offset_paths(std::slice::from_ref(&square), |_| 2.0).unwrap();
    let out = (1.0 / UNIT_MM).round() as i32;
    assert_eq!(moved[0].points.iter().map(|p| p.0).min(), Some(-out));
    assert_eq!(moved[0].points.iter().map(|p| p.1).max(), Some(side + out));
}

#[test]
fn a_plot_that_closes_a_path_twice_is_offset_like_one_that_closes_it_once() {
    use eh3d_routepro::offset::offset_paths;
    // a square of 40 mm drawn from (10, 10), one corner and the closing point written twice
    let plot = eh3d_routepro::hpgl::parse(
        "IN;SP1;PU400,400;PD2000,400,2000,400,2000,2000,400,2000,400,400,400,400;PU;",
    );
    let moved = offset_paths(&plot.paths, |_| 2.0).unwrap();
    // the centre of the cutter goes 1 mm (40 units) outside it, and nowhere near the zero
    let xs = moved[0].points.iter().map(|p| p.0);
    let ys = moved[0].points.iter().map(|p| p.1);
    assert_eq!((xs.clone().min(), xs.max()), (Some(360), Some(2040)));
    assert_eq!((ys.clone().min(), ys.max()), (Some(360), Some(2040)));
}

#[test]
fn a_height_map_with_no_height_under_the_work_refuses_the_job() {
    use eh3d_levelling::{Grid, HeightMap};
    use eh3d_routepro::job::check_levelling;
    let unit = eh3d_routepro::hpgl::UNIT_MM;
    let at = |mm: f64| (mm / unit).round() as i32;
    let paths = vec![Polyline {
        pen: 1,
        points: vec![(at(10.0), at(10.0)), (at(90.0), at(90.0))],
    }];
    let mut m = machine();
    m.offset_mm = (0.0, 0.0);
    // nothing measured, not even where the work starts
    let empty = HeightMap::new(Grid::new((0.0, 0.0, 100.0, 100.0), 2, 2));
    let found = check_levelling(&paths, &m, Some(&empty), 2.0).unwrap_err();
    assert_eq!((found.x_mm, found.y_mm), (0.0, 0.0));
    assert!(found.lift_mm.is_nan());
    // measured where the work starts, not further on
    let mut part = HeightMap::new(Grid::new((0.0, 0.0, 100.0, 100.0), 3, 3));
    for i in [0, 1, 3, 4] {
        part.set(i, 0.0).unwrap();
    }
    let found = check_levelling(&paths, &m, Some(&part), 2.0).unwrap_err();
    assert!(found.x_mm >= 50.0 && found.lift_mm.is_nan(), "{found:?}");
    assert_eq!(check_levelling(&[], &m, Some(&empty), 2.0), Ok(()));
}

#[test]
fn the_height_of_a_path_without_a_map_is_the_depth_of_the_tool_at_its_own_points() {
    use eh3d_routepro::job::path_profile;
    let points = [(0.0, 0.0), (100.0, 0.0), (100.0, 30.0)];
    let profile = path_profile(&points, 0.4, None);
    assert_eq!(profile.len(), points.len());
    for (p, &(x, y)) in profile.iter().zip(&points) {
        assert_eq!((p.x_mm, p.y_mm, p.z_mm, p.vertex), (x, y, Some(-0.4), true));
    }
    assert!(path_profile(&[], 0.4, None).is_empty());
    assert_eq!(path_profile(&points, f64::NAN, None)[0].z_mm, None);
}

#[test]
fn the_height_of_a_path_follows_the_table_between_its_points_and_says_where_it_is_not_known() {
    use eh3d_routepro::job::path_profile;
    // a table that rises 1 mm in 100 mm along X and is not measured past 80 mm
    let lift = |x: f64, _y: f64| (x <= 80.0).then_some(x / 100.0);
    let profile = path_profile(&[(0.0, 0.0), (100.0, 0.0)], 0.5, Some(&lift));
    assert_eq!(profile.len(), 11);
    assert_eq!(profile.iter().filter(|p| p.vertex).count(), 2);
    for p in &profile {
        match p.z_mm {
            Some(z) => assert!((z - (p.x_mm / 100.0 - 0.5)).abs() < 1e-9, "{p:?}"),
            None => assert!(p.x_mm > 80.0, "{p:?}"),
        }
    }
    assert_eq!(profile.iter().filter(|p| p.z_mm.is_none()).count(), 2);
}
