// =============================================================================
// EH3D-ROUTEPRO - protocol/src/route.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Routing path planning in millimetres.

use eh3d_drillpro_protocol::motion::{feed_xy, rapid_xy, z_move, Geometry};
use eh3d_drillpro_protocol::Step;

/// Parameters of one routing tool.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RouteParams {
    /// Total depth in mm.
    pub depth_mm: f64,
    /// Number of passes the depth is divided into (at least one).
    pub passes: u32,
    pub feed_xy_mm_min: f64,
    pub feed_z_mm_min: f64,
    /// Distance from the travel height (Z = 0 of the plan) down to the surface of the board. The plunge goes through it
    /// first, then `depth_mm` into the board. Zero when the plan's Z = 0 is the surface.
    pub approach_mm: f64,
}

/// The most passes a plan is made of. A tool table with a number of passes that is not a number somebody typed (a corrupt file) would otherwise ask the planner for
/// billions of passes; the server accepts at most 100.
pub const MAX_PASSES: u32 = 1000;

/// The most pieces a segment is cut into when the plan follows a table that is not flat. A piece of a millionth of a millimetre asked for a path of metres would otherwise
/// ask for billions of them and the program would not come back.
pub const MAX_PIECES_PER_SEGMENT: u32 = 10_000;

/// What is wrong with the parameters of a tool, in the order it is looked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamsError {
    /// Zero passes, or more than [`MAX_PASSES`].
    Passes,
    /// The depth is not a number, is negative, or is deeper than the limit given.
    Depth,
    /// A feed is not a number or is not above zero.
    Feed,
    /// The approach is not a number or is negative.
    Approach,
}

impl RouteParams {
    /// Checks the parameters before a plan is made from them: `max_depth_mm` is the deepest the machine may go (the server uses 40 mm). The planners themselves keep
    /// their signature and only bound the number of passes.
    pub fn validate(&self, max_depth_mm: f64) -> Result<(), ParamsError> {
        if self.passes == 0 || self.passes > MAX_PASSES {
            return Err(ParamsError::Passes);
        }
        if !self.depth_mm.is_finite() || self.depth_mm < 0.0 || self.depth_mm > max_depth_mm {
            return Err(ParamsError::Depth);
        }
        if !(self.feed_xy_mm_min.is_finite() && self.feed_xy_mm_min > 0.0)
            || !(self.feed_z_mm_min.is_finite() && self.feed_z_mm_min > 0.0)
        {
            return Err(ParamsError::Feed);
        }
        if !self.approach_mm.is_finite() || self.approach_mm < 0.0 {
            return Err(ParamsError::Approach);
        }
        Ok(())
    }

    /// The number of passes a plan is made of: at least one and at most [`MAX_PASSES`].
    fn passes_planned(&self) -> u32 {
        self.passes.clamp(1, MAX_PASSES)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RoutePlan {
    pub steps: Vec<Step>,
    /// XY position after the plan, in mm.
    pub end_mm: (f64, f64),
}

/// Plans one polyline: rapid to its start, then `passes` times plunge, cut, lift.
/// With several passes the tool returns to the start between passes; after the last pass it
/// stays at the last point of the path.
pub fn plan_polyline(
    from_mm: (f64, f64),
    points_mm: &[(f64, f64)],
    p: &RouteParams,
    g: &Geometry,
) -> RoutePlan {
    let Some(&start) = points_mm.first() else {
        return RoutePlan {
            steps: Vec::new(),
            end_mm: from_mm,
        };
    };
    let mut steps = rapid_xy(from_mm, start, g);
    let passes = p.passes_planned();
    let mut z_now_steps = 0u32;
    let mut cur = start;
    for pass in 1..=passes {
        let target = g.z_steps(p.approach_mm + p.depth_mm * pass as f64 / passes as f64);
        let extra_mm = g.z_mm(target.saturating_sub(z_now_steps));
        steps.extend(z_move(extra_mm, true, p.feed_z_mm_min, g));
        z_now_steps = target;
        cur = start;
        for &pt in &points_mm[1..] {
            steps.extend(feed_xy(cur, pt, p.feed_xy_mm_min, g));
            cur = pt;
        }
        let up_feed = g.z_max_feed();
        steps.extend(z_move(g.z_mm(z_now_steps), false, up_feed, g));
        z_now_steps = 0;
        if pass < passes {
            steps.extend(rapid_xy(cur, start, g));
            cur = start;
        }
    }
    RoutePlan { steps, end_mm: cur }
}

/// Like [`plan_polyline`] on a table that is not flat: `lift(x, y)` is how much higher the table is at that place (mm, negative where it is lower) than where the Z
/// was set. The cut is divided into pieces no longer than `piece_mm` and the depth follows the table from one piece to the next, so the tool keeps the same depth into
/// the board all along the path.
pub fn plan_polyline_levelled(
    from_mm: (f64, f64),
    points_mm: &[(f64, f64)],
    p: &RouteParams,
    g: &Geometry,
    lift: &dyn Fn(f64, f64) -> f64,
    piece_mm: f64,
) -> RoutePlan {
    let Some(&start) = points_mm.first() else {
        return RoutePlan {
            steps: Vec::new(),
            end_mm: from_mm,
        };
    };
    let mut steps = rapid_xy(from_mm, start, g);
    let passes = p.passes_planned();
    let mut z_now = 0u32;
    let mut cur = start;
    // the Z that is asked, in steps from the travel height, where the table is `lift` higher
    let want = |pass: u32, at: (f64, f64)| -> u32 {
        let mm = p.approach_mm + p.depth_mm * pass as f64 / passes as f64 - lift(at.0, at.1);
        g.z_steps(mm)
    };
    let go_to = |steps: &mut Vec<Step>, z_now: &mut u32, target: u32, feed: f64| {
        if target > *z_now {
            steps.extend(z_move(g.z_mm(target - *z_now), true, feed, g));
        } else if target < *z_now {
            steps.extend(z_move(g.z_mm(*z_now - target), false, feed, g));
        }
        *z_now = target;
    };
    for pass in 1..=passes {
        go_to(&mut steps, &mut z_now, want(pass, start), p.feed_z_mm_min);
        cur = start;
        for &pt in &points_mm[1..] {
            let len = (pt.0 - cur.0).hypot(pt.1 - cur.1);
            let pieces = if piece_mm > 0.0 {
                ((len / piece_mm).ceil().max(1.0) as u32).min(MAX_PIECES_PER_SEGMENT)
            } else {
                1
            };
            for k in 1..=pieces {
                let t = k as f64 / pieces as f64;
                let next = (cur.0 + (pt.0 - cur.0) * t, cur.1 + (pt.1 - cur.1) * t);
                let before = if k == 1 {
                    cur
                } else {
                    (
                        cur.0 + (pt.0 - cur.0) * (k - 1) as f64 / pieces as f64,
                        cur.1 + (pt.1 - cur.1) * (k - 1) as f64 / pieces as f64,
                    )
                };
                steps.extend(feed_xy(before, next, p.feed_xy_mm_min, g));
                go_to(&mut steps, &mut z_now, want(pass, next), p.feed_z_mm_min);
            }
            cur = pt;
        }
        let up_feed = g.z_max_feed();
        go_to(&mut steps, &mut z_now, 0, up_feed);
        if pass < passes {
            steps.extend(rapid_xy(cur, start, g));
            cur = start;
        }
    }
    RoutePlan { steps, end_mm: cur }
}

/// Length of a polyline in mm.
pub fn length_mm(points_mm: &[(f64, f64)]) -> f64 {
    points_mm
        .windows(2)
        .map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt())
        .sum()
}

#[cfg(test)]
mod levelled_tests {
    use super::*;
    use eh3d_drillpro_protocol::motion::Geometry;

    fn g() -> Geometry {
        Geometry::default()
    }

    #[test]
    fn the_tool_goes_down_to_cut_and_never_above_the_top() {
        use eh3d_drillpro_protocol::bits::{Z_NEG, Z_POS};
        let p = RouteParams {
            depth_mm: 1.0,
            passes: 2,
            feed_xy_mm_min: 1000.0,
            feed_z_mm_min: 300.0,
            approach_mm: 2.0,
        };
        let plan = plan_polyline((0.0, 0.0), &[(0.0, 0.0), (20.0, 0.0)], &p, &g());
        let (mut z, mut deepest) = (0i64, 0i64);
        for s in &plan.steps {
            if s.byte == Z_POS {
                z += 1;
            } else if s.byte == Z_NEG {
                z -= 1;
            }
            assert!(z >= 0, "the plan lifts the tool above where it started");
            deepest = deepest.max(z);
        }
        assert_eq!(z, 0, "the tool ends where it started");
        assert!(
            deepest >= g().z_steps(1.0) as i64,
            "the cut reaches its depth"
        );
    }

    #[test]
    fn the_cut_follows_a_table_that_is_higher_at_one_end() {
        let p = RouteParams {
            depth_mm: 0.2,
            passes: 1,
            feed_xy_mm_min: 1000.0,
            feed_z_mm_min: 300.0,
            approach_mm: 1.0,
        };
        let pts = [(0.0, 0.0), (100.0, 0.0)];
        let flat = plan_polyline_levelled((0.0, 0.0), &pts, &p, &g(), &|_, _| 0.0, 10.0);
        let same = plan_polyline((0.0, 0.0), &pts, &p, &g());
        assert_eq!(flat.steps, same.steps);
        // the table is 0.1 mm higher at the far end: the tool is lifted by that, so it goes down less in all
        let tilted = plan_polyline_levelled((0.0, 0.0), &pts, &p, &g(), &|x, _| x / 1000.0, 10.0);
        // where the tool is (in steps down into the board) at the last move along the path: on a flat table it is at the depth asked, and where the table is 0.1 mm
        // higher the tool is lifted by that
        let z_at_the_end = |steps: &[Step]| {
            use eh3d_drillpro_protocol::bits::{Z_NEG, Z_POS};
            let (mut z, mut at_end) = (0i64, 0i64);
            for s in steps {
                if s.byte == Z_POS {
                    z += 1;
                } else if s.byte == Z_NEG {
                    z -= 1;
                } else {
                    at_end = z;
                }
            }
            at_end
        };
        let (flat_z, tilted_z) = (z_at_the_end(&flat.steps), z_at_the_end(&tilted.steps));
        assert_eq!(
            flat_z,
            g().z_steps(1.0 + 0.2) as i64,
            "a flat table gets the approach and the depth asked"
        );
        let lifted = flat_z - tilted_z;
        let wanted = g().z_steps(0.1) as i64;
        assert!(
            (lifted - wanted).abs() <= 2,
            "the tool is lifted by {lifted} steps, the table rose {wanted}"
        );
        // and it ends at the same place
        assert_eq!(tilted.end_mm, flat.end_mm);
    }
}
