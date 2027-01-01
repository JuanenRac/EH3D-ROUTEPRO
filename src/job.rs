// =============================================================================
// EH3D-ROUTEPRO - src/job.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Routing job: converts HP-GL polylines into the byte stream sent to the machine.
//! The planning itself lives in `eh3d-routepro-protocol`; this module adapts HP-GL data to it.

use eh3d_drillpro::job::Geometry;
use eh3d_drillpro::protocol::job::{Item, JobBuilder, JobMachine, Pause, Rack};
use eh3d_drillpro::protocol::Step;
use eh3d_routepro_protocol::route::{
    plan_polyline, plan_polyline_levelled, RouteParams, MAX_PIECES_PER_SEGMENT,
};

use crate::hpgl::{Polyline, UNIT_MM};
use crate::tools::Tool;

/// The parameters of the planner for a tool: the one place where the tool table becomes `RouteParams`.
fn route_params(tool: &Tool, approach_mm: f64) -> RouteParams {
    RouteParams {
        depth_mm: tool.depth_mm,
        passes: tool.iterations,
        feed_xy_mm_min: tool.feed_xy_mm_min as f64,
        feed_z_mm_min: tool.feed_z_mm_min as f64,
        approach_mm,
    }
}

/// The first pen of the paths whose tool has settings the planner cannot use (no passes or too many, a depth that is not a number or is deeper than the machine goes, a feed that is
/// not above zero): such a job is refused before it is planned.
pub fn check_tools(paths: &[Polyline], tools: &[Tool], m: &JobMachine) -> Result<(), u8> {
    for path in paths.iter().filter(|p| !p.points.is_empty()) {
        let tool = tool_for(tools, path.pen);
        if route_params(&tool, m.distance_tool_board_mm)
            .validate(m.max_depth_mm)
            .is_err()
        {
            return Err(path.pen);
        }
    }
    Ok(())
}

/// The length of the pieces a cut is divided into on a table that is not flat: Z is moved at the end of each piece.
const LEVEL_PIECE_MM: f64 = 10.0;

/// A point of the paths where the height map asks for more correction than the machine file allows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiftTooBig {
    /// The point, in mm of the machine (the offset included).
    pub x_mm: f64,
    /// The point, in mm of the machine (the offset included).
    pub y_mm: f64,
    /// The correction the map asks there, in mm: positive where the table is higher than where the work starts. Not a number where the map has no height.
    pub lift_mm: f64,
}

/// Refuses a height map that would lift or lower Z by more than `max_lift_mm` (`level_max_lift_mm` of the machine file) anywhere along the paths, and gives the first
/// such point. It looks at the very points where the levelled plan moves Z: the start of each path and the end of each piece of it. A correction or a limit that is
/// not a number is refused too, and so is a map with no height where the work starts or at one of those points (the job would be cut flat there without a word).
/// With no map nothing is corrected and nothing is refused.
pub fn check_levelling(
    paths: &[Polyline],
    m: &JobMachine,
    table: Option<&eh3d_levelling::HeightMap>,
    max_lift_mm: f64,
) -> Result<(), LiftTooBig> {
    walk_lifts(paths, m, table, |lift| {
        max_lift_mm.is_finite() && lift.abs() <= max_lift_mm
    })
}

/// Refuses a height map that raises the board under the paths as much as the tool is lifted to travel between them (the travel height does not follow the map, so the
/// tool would drag over that point), and gives the first such point.
pub fn check_travel_clearance(
    paths: &[Polyline],
    m: &JobMachine,
    table: Option<&eh3d_levelling::HeightMap>,
) -> Result<(), LiftTooBig> {
    let travel = travel_mm(m);
    walk_lifts(paths, m, table, |lift| lift <= 0.0 || lift < travel)
}

/// The free stroke above the surface of the board at which the head moves between paths, in mm.
pub fn travel_mm(m: &JobMachine) -> f64 {
    (m.max_depth_mm + 0.5 - m.base_mm - m.board_mm - m.distance_tool_board_mm).max(0.0)
}

/// Gives the first point of the paths whose correction is not a number or is refused by `fits`.
fn walk_lifts(
    paths: &[Polyline],
    m: &JobMachine,
    table: Option<&eh3d_levelling::HeightMap>,
    fits: impl Fn(f64) -> bool,
) -> Result<(), LiftTooBig> {
    let Some(table) = table else {
        return Ok(());
    };
    if paths.iter().all(|p| p.points.is_empty()) {
        return Ok(());
    }
    let Some(reference) = table.height_at(m.offset_mm.0, m.offset_mm.1) else {
        return Err(LiftTooBig {
            x_mm: m.offset_mm.0,
            y_mm: m.offset_mm.1,
            lift_mm: f64::NAN,
        });
    };
    let shift = (
        (m.offset_mm.0 / UNIT_MM).round() as i32,
        (m.offset_mm.1 / UNIT_MM).round() as i32,
    );
    let mm = |p: (i32, i32)| {
        (
            p.0.saturating_add(shift.0) as f64 * UNIT_MM,
            p.1.saturating_add(shift.1) as f64 * UNIT_MM,
        )
    };
    let at = |(x, y): (f64, f64)| {
        let lift = table.height_at(x, y).map_or(f64::NAN, |h| h - reference);
        if lift.is_finite() && fits(lift) {
            Ok(())
        } else {
            Err(LiftTooBig {
                x_mm: x,
                y_mm: y,
                lift_mm: lift,
            })
        }
    };
    for path in paths.iter().filter(|p| !p.points.is_empty()) {
        let mut cur = mm(path.points[0]);
        at(cur)?;
        for &point in &path.points[1..] {
            let to = mm(point);
            let length = (to.0 - cur.0).hypot(to.1 - cur.1);
            let pieces =
                ((length / LEVEL_PIECE_MM).ceil().max(1.0) as u32).min(MAX_PIECES_PER_SEGMENT);
            for k in 1..=pieces {
                let t = k as f64 / pieces as f64;
                at((cur.0 + (to.0 - cur.0) * t, cur.1 + (to.1 - cur.1) * t))?;
            }
            cur = to;
        }
    }
    Ok(())
}

/// One point of the height profile of a path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfilePoint {
    /// Where the point is, in mm of the machine.
    pub x_mm: f64,
    /// Where the point is, in mm of the machine.
    pub y_mm: f64,
    /// The height of the tip of the tool there, in mm from the top of the board where the work starts (negative is into the board). `None` where it cannot be said:
    /// the height map has no height there, or the depth is not a number.
    pub z_mm: Option<f64>,
    /// True at a point of the path itself, false at a point between two of them (where Z moves on a table that is not flat).
    pub vertex: bool,
}

/// The height of a path, point by point, for a picture or a report: the plot holds no height, so it is worked out from the depth of the tool and, when there is one,
/// from the table. `lift` says how much higher the table is at a place than where the work starts (`None`: not known there). Without it the table is flat and the
/// points are those of the path. With it each segment is divided into the pieces of 10 mm (`LEVEL_PIECE_MM`) at whose ends the levelled plan moves Z.
pub fn path_profile(
    points_mm: &[(f64, f64)],
    depth_mm: f64,
    lift: Option<&dyn Fn(f64, f64) -> Option<f64>>,
) -> Vec<ProfilePoint> {
    let at = |(x_mm, y_mm): (f64, f64), vertex: bool| {
        let rise = lift.map_or(Some(0.0), |f| f(x_mm, y_mm));
        ProfilePoint {
            x_mm,
            y_mm,
            z_mm: rise.map(|r| r - depth_mm).filter(|z| z.is_finite()),
            vertex,
        }
    };
    let Some(&first) = points_mm.first() else {
        return Vec::new();
    };
    let mut out = vec![at(first, true)];
    for pair in points_mm.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        if lift.is_some() {
            let length = (to.0 - from.0).hypot(to.1 - from.1);
            let pieces =
                ((length / LEVEL_PIECE_MM).ceil().max(1.0) as u32).min(MAX_PIECES_PER_SEGMENT);
            for k in 1..pieces {
                let t = k as f64 / pieces as f64;
                out.push(at(
                    (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t),
                    false,
                ));
            }
        }
        out.push(at(to, true));
    }
    out
}

/// Plans one polyline. `from` is the current XY position in plotter units;
/// returns the steps and the final position, also in plotter units.
pub fn plan_path(
    path: &Polyline,
    tool: &Tool,
    from: (i32, i32),
    g: &Geometry,
) -> (Vec<Step>, (i32, i32)) {
    plan_path_with(path, tool, from, g, 0.0)
}

/// Like [`plan_path`], with the distance from the travel height (where the head moves between paths) down to the surface of the
/// board: the plunge goes through it first, then the tool's depth into the board.
pub fn plan_path_with(
    path: &Polyline,
    tool: &Tool,
    from: (i32, i32),
    g: &Geometry,
    approach_mm: f64,
) -> (Vec<Step>, (i32, i32)) {
    let mm = |p: (i32, i32)| (p.0 as f64 * UNIT_MM, p.1 as f64 * UNIT_MM);
    let points: Vec<(f64, f64)> = path.points.iter().map(|&p| mm(p)).collect();
    let params = route_params(tool, approach_mm);
    let plan = plan_polyline(mm(from), &points, &params, g);
    let end = (
        (plan.end_mm.0 / UNIT_MM).round() as i32,
        (plan.end_mm.1 / UNIT_MM).round() as i32,
    );
    (plan.steps, end)
}

/// Like [`plan_path_with`] on a table that is not flat (see `plan_polyline_levelled`); the cut is divided into pieces of 10 mm (`LEVEL_PIECE_MM`).
pub fn plan_path_levelled(
    path: &Polyline,
    tool: &Tool,
    from: (i32, i32),
    g: &Geometry,
    approach_mm: f64,
    lift: &dyn Fn(f64, f64) -> f64,
) -> (Vec<Step>, (i32, i32)) {
    let mm = |p: (i32, i32)| (p.0 as f64 * UNIT_MM, p.1 as f64 * UNIT_MM);
    let points: Vec<(f64, f64)> = path.points.iter().map(|&p| mm(p)).collect();
    let params = route_params(tool, approach_mm);
    let plan = plan_polyline_levelled(mm(from), &points, &params, g, lift, LEVEL_PIECE_MM);
    let end = (
        (plan.end_mm.0 / UNIT_MM).round() as i32,
        (plan.end_mm.1 / UNIT_MM).round() as i32,
    );
    (plan.steps, end)
}

/// The cautious tool that cuts a pen the table does not give: shallow, slow, one pass. The only place the defaults are written.
pub fn default_tool(pen: u8) -> Tool {
    Tool {
        number: pen,
        depth_mm: 0.1,
        iterations: 1,
        feed_xy_mm_min: 1000,
        feed_z_mm_min: 500,
        spindle_rpm: 60000,
    }
}

/// The tool to use for a pen number: the one in the table, or the cautious default.
pub fn tool_for(tools: &[Tool], pen: u8) -> Tool {
    tools
        .iter()
        .find(|t| t.number == pen)
        .cloned()
        .unwrap_or_else(|| default_tool(pen))
}

/// Plans a whole routing job for a real machine: the reference runs, then for each tool in the order the paths use it the
/// operator's dialog, the spindle, the paths (rapid at the travel height, plunge through the free stroke and into the board,
/// cut, lift) and the spindle off, then back to the origin. The coordinates of the plot are shifted by the configuration's offset.
pub fn plan_route_job(paths: &[Polyline], tools: &[Tool], m: &JobMachine) -> Vec<Item> {
    plan_route_job_levelled(paths, tools, m, None)
}

/// The same job on a table that was measured: the cut follows the height of the table, so the tool keeps the same depth into the board from one end of the
/// table to the other. The reference is the height of the table where the work starts (the offset of the machine).
pub fn plan_route_job_levelled(
    paths: &[Polyline],
    tools: &[Tool],
    m: &JobMachine,
    table: Option<&eh3d_levelling::HeightMap>,
) -> Vec<Item> {
    plan_route_job_marked(paths, tools, m, table).0
}

/// The same job with the item that ends each path (in the order of `paths`, one for each, a path with no points is done at once): a run tells how many
/// paths are done from the item it has reached, and the simulation and the machine follow the same items.
pub fn plan_route_job_marked(
    paths: &[Polyline],
    tools: &[Tool],
    m: &JobMachine,
    table: Option<&eh3d_levelling::HeightMap>,
) -> (Vec<Item>, Vec<usize>) {
    plan_route_job_atc_marked(paths, tools, m, table, None)
}

/// The same job on a machine with the automatic tool changer (`rack`): the tools wait in the places of the rack in the order the paths use them (place 1 for the
/// first pen used, 2 for the second, ...; place 0 is the test pin where the cycle starts and ends), and the head changes them itself, so the operator is never asked
/// for a tool. Without a rack it is the job of [`plan_route_job_marked`].
pub fn plan_route_job_atc_marked(
    paths: &[Polyline],
    tools: &[Tool],
    m: &JobMachine,
    table: Option<&eh3d_levelling::HeightMap>,
    rack: Option<&Rack>,
) -> (Vec<Item>, Vec<usize>) {
    let g = m.geometry;
    let mut b = JobBuilder::new(m);
    if let Some(rack) = rack {
        b = b.with_rack(rack.clone());
    }
    let mut used = 0usize;
    // Z of the plan is the travel height: the free stroke above the surface of the board.
    let travel_steps = g.z_steps(travel_mm(m));
    let shift = (
        (m.offset_mm.0 / UNIT_MM).round() as i32,
        (m.offset_mm.1 / UNIT_MM).round() as i32,
    );
    let mut at = (0i32, 0i32);
    let mut current: Option<u8> = None;
    let mut first_tool = true;
    for path in paths {
        if path.points.is_empty() {
            b.mark_done();
            continue;
        }
        let tool = tool_for(tools, path.pen);
        // after the exchange the head is at the bar and not where the last path ended: the next path is gone to from there
        let mut at_bar = false;
        if current != Some(path.pen) {
            if current.is_some() {
                b.z_to(0);
                b.spindle_off();
            }
            if let Some((from, to)) = b.exchange_of(used, path.pen, current) {
                // the tool in the chuck goes back to its own place and the next one is taken from its place (after the drills of the same load, when
                // there are some, or where the person put them, and from the place of the last drill when the drilling job left it in the chuck)
                b.chuck_swap(from, to);
                used += 1;
                at_bar = true;
            } else {
                b.pause(Pause::ToolChange { tool: path.pen });
            }
            // a job that goes on from the drilling in the same load does not ask for the spindle again
            if first_tool && !b.carries().0 {
                b.pause(Pause::SpindleStart);
            }
            first_tool = false;
            b.spindle_on(tool.spindle_rpm);
            // from the bar the head crosses to the work first, with the tool still up
            if !at_bar {
                b.z_to(travel_steps);
            }
            current = Some(path.pen);
        }
        let moved = Polyline {
            pen: path.pen,
            points: path
                .points
                .iter()
                .map(|&(x, y)| (x.saturating_add(shift.0), y.saturating_add(shift.1)))
                .collect(),
        };
        if at_bar {
            // the plan of a path starts from where the last one ended; the head came back from the bar, so it goes from there to the start of this one first
            let start = moved.points[0];
            b.goto_xy((
                g.x_steps(start.0 as f64 * UNIT_MM),
                g.y_steps(start.1 as f64 * UNIT_MM),
            ));
            b.z_to(travel_steps);
            at = start;
        }
        let (steps, end) =
            match table.and_then(|t| Some((t, t.height_at(m.offset_mm.0, m.offset_mm.1)?))) {
                Some((t, reference)) => {
                    plan_path_levelled(&moved, &tool, at, &g, m.distance_tool_board_mm, &|x, y| {
                        t.height_at(x, y).map_or(0.0, |h| h - reference)
                    })
                }
                None => plan_path_with(&moved, &tool, at, &g, m.distance_tool_board_mm),
            };
        at = end;
        let end_steps = (
            g.x_steps(end.0 as f64 * UNIT_MM),
            g.y_steps(end.1 as f64 * UNIT_MM),
        );
        b.steps(steps, end_steps);
        b.mark_done();
    }
    if current.is_some() {
        b.z_to(0);
        b.spindle_off();
        // the last tool goes back to its place and the chuck is left closed on the test pin's place
        if b.has_rack() && !b.carries().1 {
            b.chuck_swap(b.return_place(used, current), 0);
        }
    }
    b.finish_marked()
}

/// The paths of a job: the vectors the form asks for, copied over the panel and clipped to the working area. Pens are done one
/// after the other (a tool change is the operator's), every copy of the paths of a pen in turn. Returns the paths and how many
/// were left out because they end outside the working area.
pub fn select_paths(
    paths: &[Polyline],
    opts: &eh3d_drillpro::job::JobOptions,
    offset_mm: (f64, f64),
) -> (Vec<Polyline>, usize) {
    select_paths_with(paths, opts, offset_mm, |_| 0.0)
}

/// Whether an outside that should be held by tabs gets none, so the board comes loose when it is cut.
pub fn loose_outlines(
    paths: &[Polyline],
    opts: &eh3d_drillpro::job::JobOptions,
    cutter_of: impl Fn(u8) -> f64,
) -> bool {
    let Some(tabs) = opts.panel.and_then(|p| p.tabs) else {
        return false;
    };
    let outer = outer_of(&paths.iter().collect::<Vec<_>>());
    paths
        .iter()
        .zip(outer)
        .any(|(p, outer)| outer && with_tabs(p.clone(), &tabs, cutter_of(p.pen)) == [p.clone()])
}

/// Which paths are not inside another one.
fn outer_of(paths: &[&Polyline]) -> Vec<bool> {
    let mm: Vec<Vec<(f64, f64)>> = paths
        .iter()
        .map(|p| {
            p.points
                .iter()
                .map(|&(x, y)| (f64::from(x) * UNIT_MM, f64::from(y) * UNIT_MM))
                .collect()
        })
        .collect();
    let refs: Vec<&[(f64, f64)]> = mm.iter().map(|v| v.as_slice()).collect();
    eh3d_drillpro::job::outer_paths(&refs)
}

/// For each path, the size of the box it has when it is closed and another path lies inside that box (`None` for the rest): those are cut
/// after what they hold, or the piece that holds it comes loose first.
fn enclosing(paths: &[&Polyline]) -> Vec<Option<i64>> {
    let boxes: Vec<(i32, i32, i32, i32)> = paths
        .iter()
        .map(|p| {
            p.points
                .iter()
                .fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |b, &(x, y)| {
                    (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y))
                })
        })
        .collect();
    paths
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let b = boxes[i];
            let closed = p.points.len() >= 4 && p.points.first() == p.points.last();
            let holds = closed
                && boxes.iter().enumerate().any(|(j, o)| {
                    j != i && *o != b && o.0 >= b.0 && o.1 >= b.1 && o.2 <= b.2 && o.3 <= b.3
                });
            holds.then(|| i64::from(b.2 - b.0) * i64::from(b.3 - b.1))
        })
        .collect()
}

/// [`select_paths`] on a machine whose cutter diameter is known: each tab is made that much wider, so the bridge that is left is as wide as
/// asked.
pub fn select_paths_with(
    paths: &[Polyline],
    opts: &eh3d_drillpro::job::JobOptions,
    offset_mm: (f64, f64),
    cutter_of: impl Fn(u8) -> f64,
) -> (Vec<Polyline>, usize) {
    let (first, last) = eh3d_drillpro::job::vector_range(opts);
    let kept: Vec<&Polyline> = paths
        .iter()
        .enumerate()
        .filter(|(i, _)| (first..=last).contains(&(i + 1)))
        .filter(|(_, p)| !opts.skip_tools.contains(&p.pen))
        .map(|(_, p)| p)
        .collect();
    let holds = enclosing(&kept);
    let mut pens: Vec<u8> = Vec::new();
    for p in &kept {
        if !pens.contains(&p.pen) {
            pens.push(p.pen);
        }
    }
    // a pen that cuts round what others cut goes after them
    pens.sort_by_key(|&pen| {
        kept.iter()
            .zip(&holds)
            .any(|(p, h)| p.pen == pen && h.is_some())
    });
    let copies = eh3d_drillpro::job::panel_offsets(opts);
    // the tabs go on the outside of a board only, not on the pockets and slots inside it
    let outer = outer_of(&kept);
    let mut out = Vec::new();
    let mut skipped = 0;
    for pen in pens {
        // with each pen, first what holds nothing, over every copy, and then what holds it, the smallest first
        let mine: Vec<usize> = (0..kept.len()).filter(|&i| kept[i].pen == pen).collect();
        let (mut around, inside_first): (Vec<usize>, Vec<usize>) =
            mine.into_iter().partition(|&i| holds[i].is_some());
        around.sort_by_key(|&i| holds[i]);
        for (&(dx, dy), group) in copies
            .iter()
            .map(|c| (c, &inside_first))
            .chain(copies.iter().map(|c| (c, &around)))
        {
            let (ux, uy) = ((dx / UNIT_MM).round() as i32, (dy / UNIT_MM).round() as i32);
            for &index in group {
                let p = kept[index];
                let moved = Polyline {
                    pen: p.pen,
                    points: p
                        .points
                        .iter()
                        .map(|&(x, y)| (x.saturating_add(ux), y.saturating_add(uy)))
                        .collect(),
                };
                let inside = eh3d_drillpro::job::inside_work_area(
                    opts.clip_mm,
                    offset_mm,
                    moved
                        .points
                        .iter()
                        .map(|&(x, y)| (f64::from(x) * UNIT_MM, f64::from(y) * UNIT_MM)),
                );
                if inside {
                    match opts.panel.and_then(|p| p.tabs) {
                        Some(tabs) if outer[index] => {
                            let cutter = cutter_of(moved.pen);
                            out.extend(with_tabs(moved, &tabs, cutter));
                        }
                        _ => out.push(moved),
                    }
                } else {
                    skipped += 1;
                }
            }
        }
    }
    out.drain(..opts.skip.min(out.len()));
    (out, skipped)
}

/// A path with the tabs of the panel cut into it: a closed path (the outside of a board) becomes the pieces between the tabs, so the router lifts at each tab
/// and the board stays joined to the panel there; any other path is left whole.
fn with_tabs(path: Polyline, tabs: &eh3d_drillpro::job::Tabs, cutter_mm: f64) -> Vec<Polyline> {
    // the cutter eats its radius at each end of the gap
    let tabs = eh3d_drillpro::job::Tabs {
        width_mm: tabs.width_mm + cutter_mm.max(0.0),
        ..*tabs
    };
    let mm: Vec<(f64, f64)> = path
        .points
        .iter()
        .map(|&(x, y)| (f64::from(x) * UNIT_MM, f64::from(y) * UNIT_MM))
        .collect();
    let pieces = eh3d_drillpro::job::cut_tabs(&mm, &tabs);
    if pieces.len() < 2 && pieces.first().is_none_or(|p| *p == mm) {
        return vec![path];
    }
    pieces
        .into_iter()
        .map(|piece| Polyline {
            pen: path.pen,
            points: piece
                .into_iter()
                .map(|(x, y)| ((x / UNIT_MM).round() as i32, (y / UNIT_MM).round() as i32))
                .collect(),
        })
        .collect()
}
