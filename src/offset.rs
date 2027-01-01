// =============================================================================
// EH3D-ROUTEPRO - src/offset.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The path of the centre of the cutter: a closed path moved by the radius of the cutter, so the edge of the tool, and not its middle, follows the line
//! drawn. Off unless the machine file gives the diameter (`cutter_mm`).
//!
//! The outline of a board is moved outwards and a cut-out inside it inwards (a path inside a path inside a path outwards again, and so on). A path that
//! is not closed, or that encloses nothing, has no inside and stays as drawn. A point written twice in a row (the one that closes a path too) counts
//! once. The result is checked against the lines drawn: where the cutter does not fit (a slot narrower than the tool, a notch it cannot enter, two
//! outlines closer than the tool), where a path crosses itself or where the way cannot be worked out, the whole job is refused rather than cut
//! something else.

use crate::hpgl::{Polyline, UNIT_MM};

type Pt = (f64, f64);

/// How far, in mm, a drawn circle may be from the true one and a point may be closer than the radius (the rounding of the plot's units included).
const TOLERANCE_MM: f64 = 0.02;
/// The largest diameter, in mm, that is taken for a cutter (the machine file allows far less).
const MAX_DIAMETER_MM: f64 = 1000.0;
/// A point this close, in mm, to a line is on it.
const ON_LINE_MM: f64 = 1e-6;
/// Below this, in mm², three points are on one line and an area is none.
const FLAT_MM2: f64 = 1e-7;

/// The cutter of a pen cannot follow one of its paths: it does not fit, the path crosses itself, or the diameter is not a usable number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoesNotFit {
    pub pen: u8,
    pub diameter_mm: f64,
}

/// How many of `paths` are to be compensated (their pen has a cutter) but are not closed, so they are cut with the middle of the tool on the line.
pub fn uncompensated(paths: &[Polyline], diameter_of: impl Fn(u8) -> f64) -> usize {
    paths
        .iter()
        .filter(|p| p.points.len() > 1 && diameter_of(p.pen) > 0.0 && ring_of(&p.points).is_none())
        .count()
}

/// `paths` with every closed one moved by half the diameter `diameter_of` gives its pen (0 leaves it as drawn).
pub fn offset_paths(
    paths: &[Polyline],
    diameter_of: impl Fn(u8) -> f64,
) -> Result<Vec<Polyline>, DoesNotFit> {
    let rings: Vec<Option<Vec<Pt>>> = paths.iter().map(|p| ring_of(&p.points)).collect();
    // the new way of every path that is moved (`None`: it stays as drawn)
    let mut ways: Vec<Option<Vec<Pt>>> = Vec::with_capacity(paths.len());
    for (i, path) in paths.iter().enumerate() {
        let diameter = diameter_of(path.pen);
        // a diameter that is not a number is not "no cutter": it is refused below
        let wanted = diameter > 0.0 || diameter.is_nan();
        let Some(ring) = rings[i].as_ref().filter(|_| wanted) else {
            ways.push(None);
            continue;
        };
        let refused = DoesNotFit {
            pen: path.pen,
            diameter_mm: diameter,
        };
        if diameter.is_nan() || diameter > MAX_DIAMETER_MM || crosses_itself(ring) {
            return Err(refused);
        }
        if area(ring).abs() <= FLAT_MM2 {
            // sides that only go there and back enclose nothing; lobes that cancel each other out do, and have no side to cut on
            if encloses(ring) {
                return Err(refused);
            }
            ways.push(None);
            continue;
        }
        // how many of the other closed paths this one lies inside
        let depth = rings
            .iter()
            .enumerate()
            .filter(|(j, other)| {
                *j != i
                    && other
                        .as_ref()
                        .is_some_and(|o| area(o).abs() > area(ring).abs() && holds(o, ring))
            })
            .count();
        let way = offset_ring(ring, diameter / 2.0, depth % 2 == 0).ok_or(refused)?;
        ways.push(Some(way));
    }
    // no way may take its cutter into the line of another path that is cut round: that is another part, or the wall of this one
    for (i, way) in ways.iter().enumerate() {
        let Some(way) = way else {
            continue;
        };
        let diameter = diameter_of(paths[i].pen);
        let reach = diameter / 2.0 - TOLERANCE_MM;
        let invades = ways
            .iter()
            .zip(&rings)
            .enumerate()
            .any(|(j, (other, ring))| {
                j != i
                    && other.is_some()
                    && ring.as_ref().is_some_and(|r| comes_within(way, r, reach))
            });
        if invades {
            return Err(DoesNotFit {
                pen: paths[i].pen,
                diameter_mm: diameter,
            });
        }
    }
    paths
        .iter()
        .zip(&ways)
        .map(|(path, way)| {
            let Some(way) = way else {
                return Ok(path.clone());
            };
            let mut points = way
                .iter()
                .map(|&p| units_of(p))
                .collect::<Option<Vec<_>>>()
                .ok_or(DoesNotFit {
                    pen: path.pen,
                    diameter_mm: diameter_of(path.pen),
                })?;
            points.dedup();
            if let Some(&first) = points.first() {
                if points.last() != Some(&first) {
                    points.push(first);
                }
            }
            Ok(Polyline {
                pen: path.pen,
                points,
            })
        })
        .collect()
}

/// The point in units of the plot, or `None` for one that is not a number or does not fit in them.
fn units_of((x, y): Pt) -> Option<(i32, i32)> {
    let unit = |v: f64| {
        let v = (v / UNIT_MM).round();
        (f64::from(i32::MIN)..=f64::from(i32::MAX))
            .contains(&v)
            .then_some(v as i32)
    };
    Some((unit(x)?, unit(y)?))
}

/// The corners in mm of a closed path, none written twice in a row (the last and the first included), or `None` for a path that is open or has fewer
/// than three of them.
fn ring_of(points: &[(i32, i32)]) -> Option<Vec<Pt>> {
    if points.len() < 4 || points.first() != points.last() {
        return None;
    }
    let mut ring: Vec<(i32, i32)> = points.to_vec();
    ring.dedup();
    while ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    (ring.len() >= 3).then(|| {
        ring.iter()
            .map(|&(x, y)| (f64::from(x) * UNIT_MM, f64::from(y) * UNIT_MM))
            .collect()
    })
}

/// The sides of the ring, the one that closes it included.
fn sides(ring: &[Pt]) -> impl Iterator<Item = (Pt, Pt)> + '_ {
    let n = ring.len();
    (0..n).map(move |i| (ring[i], ring[(i + 1) % n]))
}

/// The signed area of the ring, positive when the corners go counterclockwise.
fn area(ring: &[Pt]) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0
}

fn inside(ring: &[Pt], p: Pt) -> bool {
    let n = ring.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
        }
    }
    inside
}

/// The distance from `p` to the side from `a` to `b` (to the point itself where both are the same).
fn distance_to_side(a: Pt, b: Pt, p: Pt) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx * dx + dy * dy;
    let t = if long > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

fn distance_to_ring(ring: &[Pt], p: Pt) -> f64 {
    sides(ring)
        .map(|(a, b)| distance_to_side(a, b, p))
        .fold(f64::MAX, f64::min)
}

/// Whether the two sides go through each other (touching, or lying along each other, is not crossing).
fn cross(a: Pt, b: Pt, c: Pt, d: Pt) -> bool {
    let side = |a: Pt, b: Pt, p: Pt| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let apart = |s: f64, t: f64| (s > FLAT_MM2 && t < -FLAT_MM2) || (s < -FLAT_MM2 && t > FLAT_MM2);
    apart(side(a, b, c), side(a, b, d)) && apart(side(c, d, a), side(c, d, b))
}

/// Whether the boxes round the two sides are `gap` or more from each other, so the sides are too.
fn far(a: Pt, b: Pt, c: Pt, d: Pt, gap: f64) -> bool {
    a.0.min(b.0) - c.0.max(d.0) > gap
        || c.0.min(d.0) - a.0.max(b.0) > gap
        || a.1.min(b.1) - c.1.max(d.1) > gap
        || c.1.min(d.1) - a.1.max(b.1) > gap
}

/// Whether some part of the closed way `way` is closer than `limit` to the line of `ring`, worked out side by side and not at samples.
fn comes_within(way: &[Pt], ring: &[Pt], limit: f64) -> bool {
    let (low, high) = ring
        .iter()
        .fold(((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)), |(l, h), p| {
            ((l.0.min(p.0), l.1.min(p.1)), (h.0.max(p.0), h.1.max(p.1)))
        });
    sides(way).any(|(a, b)| {
        !far(a, b, low, high, limit)
            && sides(ring).any(|(c, d)| {
                !far(a, b, c, d, limit)
                    && (cross(a, b, c, d)
                        || distance_to_side(c, d, a) < limit
                        || distance_to_side(c, d, b) < limit
                        || distance_to_side(a, b, c) < limit
                        || distance_to_side(a, b, d) < limit)
            })
    })
}

fn crosses_itself(ring: &[Pt]) -> bool {
    sides(ring).enumerate().any(|(i, (a, b))| {
        sides(ring)
            .skip(i + 2)
            .any(|(c, d)| !far(a, b, c, d, 0.0) && cross(a, b, c, d))
    })
}

/// Whether some ground right beside a side is inside the ring.
fn encloses(ring: &[Pt]) -> bool {
    sides(ring).any(|(a, b)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let step = 1e-4 / dx.hypot(dy);
        let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        [step, -step]
            .iter()
            .any(|&s| inside(ring, (middle.0 - dy * s, middle.1 + dx * s)))
    })
}

/// Whether `ring` lies inside `other`; corners and middles of sides that are on its line do not say otherwise (a cut-out may touch the outline).
fn holds(other: &[Pt], ring: &[Pt]) -> bool {
    sides(ring)
        .flat_map(|(a, b)| [a, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)])
        .all(|p| inside(other, p) || distance_to_ring(other, p) < ON_LINE_MM)
}

/// The ring moved by `radius` outwards (`grow`) or inwards, in the direction the original goes, or `None` where the circle of that radius does not fit.
fn offset_ring(ring: &[Pt], radius: f64, grow: bool) -> Option<Vec<Pt>> {
    let clockwise = area(ring) < 0.0;
    let mut r: Vec<Pt> = ring.to_vec();
    if clockwise {
        r[1..].reverse();
    }
    let n = r.len();
    // a side with no length has no direction: nothing can be worked out from it
    if n < 3 || sides(&r).any(|(a, b)| a == b) {
        return None;
    }
    let side = if grow { 1.0 } else { -1.0 };
    let direction = |i: usize| {
        let (a, b) = (r[i], r[(i + 1) % n]);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        ((b.0 - a.0) / len, (b.1 - a.1) / len)
    };
    // the step of the arcs that keeps them within the tolerance of the true circle
    let step = 2.0 * (1.0 - (TOLERANCE_MM / 2.0 / radius).min(1.0)).acos();
    let mut out: Vec<Pt> = Vec::new();
    for (i, &v) in r.iter().enumerate() {
        let (d1, d2) = (direction((i + n - 1) % n), direction(i));
        let (n1, n2) = ((side * d1.1, -side * d1.0), (side * d2.1, -side * d2.0));
        let turn = d1.0 * d2.1 - d1.1 * d2.0;
        if side * turn > 1e-12 {
            // the two moved sides leave a gap at this corner: an arc round it
            let a1 = n1.1.atan2(n1.0);
            let mut sweep = n2.1.atan2(n2.0) - a1;
            while sweep > std::f64::consts::PI {
                sweep -= std::f64::consts::TAU;
            }
            while sweep < -std::f64::consts::PI {
                sweep += std::f64::consts::TAU;
            }
            let pieces = (sweep.abs() / step).ceil().max(1.0) as usize;
            for k in 0..=pieces {
                let a = a1 + sweep * k as f64 / pieces as f64;
                out.push((v.0 + radius * a.cos(), v.1 + radius * a.sin()));
            }
        } else {
            // they cross: the corner is where they meet
            let k = 1.0 + n1.0 * n2.0 + n1.1 * n2.1;
            if k < 1e-6 {
                return None;
            }
            out.push((
                v.0 + radius * (n1.0 + n2.0) / k,
                v.1 + radius * (n1.1 + n2.1) / k,
            ));
        }
    }
    // every point of the way of the centre is a number, on the side asked for, at the radius from the line drawn and not closer anywhere in between
    let wrong = |p: Pt| {
        !(p.0.is_finite() && p.1.is_finite())
            || inside(&r, p) == grow
            || (distance_to_ring(&r, p) - radius).abs() > TOLERANCE_MM
    };
    if sides(&out).any(|(a, b)| wrong(a) || wrong(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)))
        || comes_within(&out, &r, radius - TOLERANCE_MM)
    {
        return None;
    }
    let enclosed = area(&out);
    if !enclosed.is_finite() || enclosed <= 0.0 {
        return None;
    }
    if clockwise {
        out[1..].reverse();
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed path through these corners, in mm.
    fn path(pen: u8, corners: &[(f64, f64)]) -> Polyline {
        let mut points: Vec<(i32, i32)> = corners
            .iter()
            .map(|&(x, y)| ((x / UNIT_MM).round() as i32, (y / UNIT_MM).round() as i32))
            .collect();
        points.push(points[0]);
        Polyline { pen, points }
    }

    fn square(pen: u8, x: f64, y: f64, side: f64) -> Polyline {
        path(
            pen,
            &[(x, y), (x + side, y), (x + side, y + side), (x, y + side)],
        )
    }

    /// The box of a path, in mm.
    fn bounds(p: &Polyline) -> (f64, f64, f64, f64) {
        p.points
            .iter()
            .fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, &(x, y)| {
                let (x, y) = (f64::from(x) * UNIT_MM, f64::from(y) * UNIT_MM);
                (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y))
            })
    }

    fn near(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) {
        for (x, y) in [(a.0, b.0), (a.1, b.1), (a.2, b.2), (a.3, b.3)] {
            assert!((x - y).abs() <= 0.03, "{a:?} is not {b:?}");
        }
    }

    #[test]
    fn the_cut_is_offset_by_the_radius_of_the_cutter() {
        // a board of 40 mm with a window of 10 mm inside it, cut with a 2 mm cutter
        let paths = [square(1, 0.0, 0.0, 40.0), square(1, 10.0, 10.0, 10.0)];
        let moved = offset_paths(&paths, |_| 2.0).unwrap();
        near(bounds(&moved[0]), (-1.0, -1.0, 41.0, 41.0));
        near(bounds(&moved[1]), (11.0, 11.0, 19.0, 19.0));
        // the corners of the outline are rounded, those of the window are sharp
        assert!(moved[0].points.len() > 10);
        assert_eq!(moved[1].points.len(), 5);
        assert_eq!(moved[0].points.first(), moved[0].points.last());
    }

    #[test]
    fn a_square_one_unit_short_of_closed_is_counted_as_not_compensated() {
        let closed = square(1, 0.0, 0.0, 10.0);
        let mut open = closed.clone();
        if let Some(last) = open.points.last_mut() {
            last.0 += 1;
        }
        let paths = [closed, open];
        assert_eq!(uncompensated(&paths, |_| 1.0), 1);
        assert_eq!(uncompensated(&paths, |_| 0.0), 0);
    }

    #[test]
    fn no_cutter_and_open_paths_stay_as_drawn() {
        let open = Polyline {
            pen: 2,
            points: vec![(0, 0), (400, 0), (400, 400)],
        };
        let paths = [square(1, 0.0, 0.0, 40.0), open];
        let same = offset_paths(&paths, |pen| if pen == 2 { 2.0 } else { 0.0 }).unwrap();
        assert_eq!(same, paths);
    }

    #[test]
    fn the_direction_of_the_cut_is_kept() {
        let clockwise = path(1, &[(0.0, 0.0), (0.0, 20.0), (20.0, 20.0), (20.0, 0.0)]);
        let moved = offset_paths(std::slice::from_ref(&clockwise), |_| 3.0).unwrap();
        let ring = ring_of(&moved[0].points).unwrap();
        assert!(area(&ring) < 0.0, "still clockwise");
        near(bounds(&moved[0]), (-1.5, -1.5, 21.5, 21.5));
    }

    /// A closed path through these corners, given in units of the plot.
    fn raw(corners: &[(i32, i32)]) -> Polyline {
        let mut points = corners.to_vec();
        points.push(points[0]);
        Polyline { pen: 1, points }
    }

    fn mm(points: &[(i32, i32)]) -> Vec<Pt> {
        points
            .iter()
            .map(|&(x, y)| (f64::from(x) * UNIT_MM, f64::from(y) * UNIT_MM))
            .collect()
    }

    /// Every point of the way, and points along its sides, keep the radius from the line drawn: not closer, and not farther.
    fn assert_at_the_radius(drawn: &Polyline, way: &Polyline, radius: f64) {
        let ring = mm(&drawn.points[..drawn.points.len() - 1]);
        let way = mm(&way.points);
        for w in way.windows(2) {
            for k in 0..=20 {
                let t = f64::from(k) / 20.0;
                let p = (
                    w[0].0 + (w[1].0 - w[0].0) * t,
                    w[0].1 + (w[1].1 - w[0].1) * t,
                );
                let d = distance_to_ring(&ring, p);
                assert!(
                    (d - radius).abs() <= 0.04,
                    "{p:?} is {d} from {ring:?}, radius {radius}"
                );
            }
        }
    }

    #[test]
    fn a_point_written_twice_changes_nothing_and_no_vertex_goes_to_the_zero() {
        let corners = [(10.0, 10.0), (50.0, 10.0), (50.0, 50.0), (10.0, 50.0)];
        let mut other_way = corners;
        other_way.reverse();
        for corners in [corners, other_way] {
            let clean = path(1, &corners);
            let expected = offset_paths(std::slice::from_ref(&clean), |_| 2.0).unwrap();
            near(bounds(&expected[0]), (9.0, 9.0, 51.0, 51.0));
            for at in 0..clean.points.len() {
                let mut twice = clean.clone();
                twice.points.insert(at, twice.points[at]);
                twice.points.insert(at, twice.points[at]);
                let moved = offset_paths(&[twice], |_| 2.0).unwrap();
                assert!(!moved[0].points.contains(&(0, 0)), "{:?}", moved[0].points);
                near(bounds(&moved[0]), (9.0, 9.0, 51.0, 51.0));
                assert_at_the_radius(&clean, &moved[0], 1.0);
            }
        }
    }

    #[test]
    fn what_encloses_nothing_stays_as_drawn() {
        for corners in [
            &[(400, 400)][..],
            &[(400, 400), (800, 400)],
            &[(400, 400), (400, 400), (400, 400)],
            &[(400, 400), (800, 400), (400, 400), (400, 400)],
            // three points on one line, and a corner drawn there and back
            &[(400, 400), (800, 400), (1200, 400)],
            &[(400, 400), (800, 400), (800, 800), (800, 400)],
        ] {
            let drawn = raw(corners);
            let same = offset_paths(std::slice::from_ref(&drawn), |_| 2.0).unwrap();
            assert_eq!(same[0], drawn);
        }
        // points in the middle of a side change nothing
        let straight = path(
            1,
            &[
                (10.0, 10.0),
                (20.0, 10.0),
                (30.0, 10.0),
                (30.0, 30.0),
                (10.0, 30.0),
            ],
        );
        for diameter in [0.5, 2.0] {
            let moved = offset_paths(std::slice::from_ref(&straight), |_| diameter).unwrap();
            assert_at_the_radius(&straight, &moved[0], diameter / 2.0);
        }
    }

    #[test]
    fn spikes_and_sharp_corners_are_followed_or_refused() {
        // a spike of no width cannot be gone round
        let spike = path(
            1,
            &[
                (10.0, 10.0),
                (30.0, 10.0),
                (30.0, 20.0),
                (40.0, 20.0),
                (30.0, 20.0),
                (30.0, 30.0),
                (10.0, 30.0),
            ],
        );
        assert!(offset_paths(&[spike], |_| 2.0).is_err());
        // a very sharp point, as an outline and as a cut-out
        let needle = path(1, &[(10.0, 10.0), (60.0, 12.0), (10.0, 14.0)]);
        let moved = offset_paths(std::slice::from_ref(&needle), |_| 2.0).unwrap();
        assert_at_the_radius(&needle, &moved[0], 1.0);
        let board = square(1, 0.0, 0.0, 80.0);
        let moved = offset_paths(&[board, needle.clone()], |_| 2.0).unwrap();
        assert_at_the_radius(&needle, &moved[1], 1.0);
        near(bounds(&moved[1]), (11.0, 11.05, 34.975, 12.95));
    }

    #[test]
    fn a_path_that_crosses_itself_is_refused() {
        for corners in [
            // two equal lobes, two unequal ones and two that meet at a corner written twice
            &[(10.0, 10.0), (30.0, 30.0), (30.0, 10.0), (10.0, 30.0)][..],
            &[(10.0, 10.0), (50.0, 50.0), (50.0, 10.0), (10.0, 20.0)],
            &[
                (10.0, 10.0),
                (20.0, 20.0),
                (30.0, 30.0),
                (30.0, 10.0),
                (20.0, 20.0),
                (10.0, 30.0),
            ],
        ] {
            let drawn = path(1, corners);
            assert!(
                offset_paths(std::slice::from_ref(&drawn), |_| 2.0).is_err(),
                "{corners:?}"
            );
            // with no cutter it is cut as drawn, as before
            let same = offset_paths(std::slice::from_ref(&drawn), |_| 0.0).unwrap();
            assert_eq!(same[0], drawn);
        }
    }

    #[test]
    fn a_diameter_that_is_not_usable_is_refused() {
        let board = square(1, 10.0, 10.0, 20.0);
        for diameter in [f64::NAN, f64::INFINITY, 1e12] {
            assert!(
                offset_paths(std::slice::from_ref(&board), |_| diameter).is_err(),
                "{diameter}"
            );
        }
        for diameter in [-1.0, f64::NEG_INFINITY] {
            let same = offset_paths(std::slice::from_ref(&board), |_| diameter).unwrap();
            assert_eq!(same[0], board);
        }
        // a way that would leave the numbers of the plot is refused, not bent back
        let edge = raw(&[
            (i32::MAX - 800, 0),
            (i32::MAX, 0),
            (i32::MAX, 800),
            (i32::MAX - 800, 800),
        ]);
        assert!(offset_paths(&[edge], |_| 2.0).is_err());
    }

    #[test]
    fn a_cut_out_that_touches_the_outline_goes_inwards_on_every_side() {
        let board = square(1, 10.0, 10.0, 40.0);
        for (x, y) in [(10.0, 25.0), (40.0, 25.0), (25.0, 10.0), (25.0, 40.0)] {
            let window = square(1, x, y, 10.0);
            let moved = offset_paths(&[board.clone(), window], |_| 2.0).unwrap();
            near(bounds(&moved[0]), (9.0, 9.0, 51.0, 51.0));
            near(bounds(&moved[1]), (x + 1.0, y + 1.0, x + 9.0, y + 9.0));
        }
    }

    #[test]
    fn a_cutter_is_not_taken_into_another_part() {
        let cut = |paths: &[Polyline]| offset_paths(paths, |_| 2.0);
        let board = square(1, 10.0, 10.0, 20.0);
        // boards that share a side, overlap, or are closer than the cutter
        for x in [30.0, 20.0, 31.0, 31.9] {
            assert!(
                cut(&[board.clone(), square(1, x, 10.0, 20.0)]).is_err(),
                "{x}"
            );
        }
        assert!(cut(&[board.clone(), square(1, 32.0, 10.0, 20.0)]).is_ok());
        // an island closer to the side of its window than the cutter
        let outline = square(1, 0.0, 0.0, 60.0);
        let window = square(1, 10.0, 10.0, 30.0);
        assert!(cut(&[outline.clone(), window.clone(), square(1, 11.0, 15.0, 10.0)]).is_err());
        assert!(cut(&[outline.clone(), window, square(1, 15.0, 15.0, 10.0)]).is_ok());
        // a thin wall between a cut-out and the outline, or between two cut-outs, is not entered
        assert!(cut(&[
            outline.clone(),
            square(1, 0.5, 10.0, 10.0),
            square(1, 11.0, 10.0, 10.0)
        ])
        .is_ok());
        // the same outline drawn twice, also with another cutter
        let twice = [outline.clone(), Polyline { pen: 2, ..outline }];
        assert!(offset_paths(&twice, f64::from).is_ok());
    }

    /// A fixed sequence of numbers, the same on every run.
    struct Seeded(u64);

    impl Seeded {
        fn below(&mut self, n: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % n
        }
    }

    #[test]
    fn whatever_is_not_refused_keeps_the_radius_from_the_line_drawn() {
        let mut next = Seeded(12_345);
        let (mut cut, mut refused) = (0, 0);
        for case in 0..1200 {
            let n = 3 + next.below(8) as usize;
            let corners: Vec<(i32, i32)> = (0..n)
                .map(|i| {
                    if case % 3 == 0 {
                        // any corners at all, on a coarse grid: crossings, spikes and points on one line
                        (
                            4000 + next.below(6) as i32 * 200,
                            4000 + next.below(6) as i32 * 200,
                        )
                    } else {
                        // corners that go once round a centre
                        let angle = std::f64::consts::TAU
                            * (i as f64 + next.below(80) as f64 / 100.0)
                            / n as f64;
                        let reach = 200.0 + next.below(1000) as f64;
                        (
                            (4000.0 + reach * angle.cos()).round() as i32,
                            (4000.0 + reach * angle.sin()).round() as i32,
                        )
                    }
                })
                .collect();
            let mut drawn = raw(&corners);
            if case % 2 == 0 {
                drawn.points.reverse();
            }
            let diameter = 0.2 + next.below(40) as f64 / 10.0;
            let mut twice = drawn.clone();
            let at = next.below(twice.points.len() as u64) as usize;
            twice.points.insert(at, twice.points[at]);
            let result = offset_paths(std::slice::from_ref(&drawn), |_| diameter);
            let again = offset_paths(&[twice], |_| diameter);
            assert_eq!(result.is_ok(), again.is_ok(), "{corners:?} {diameter}");
            let Ok(moved) = result else {
                refused += 1;
                continue;
            };
            if moved[0] != drawn {
                assert_at_the_radius(&drawn, &moved[0], diameter / 2.0);
                cut += 1;
            }
        }
        assert!(cut > 300 && refused > 100, "{cut} cut, {refused} refused");
    }

    #[test]
    fn a_cutter_that_does_not_fit_refuses_the_job() {
        // a window of 2 mm and a cutter of 3 mm
        let paths = [square(1, 0.0, 0.0, 40.0), square(4, 10.0, 10.0, 2.0)];
        assert_eq!(
            offset_paths(&paths, |_| 3.0),
            Err(DoesNotFit {
                pen: 4,
                diameter_mm: 3.0
            })
        );
        // a notch of 1 mm in the outline that a 2 mm cutter cannot enter
        let notched = path(
            1,
            &[
                (0.0, 0.0),
                (20.0, 0.0),
                (20.0, 20.0),
                (11.0, 20.0),
                (11.0, 10.0),
                (10.0, 10.0),
                (10.0, 20.0),
                (0.0, 20.0),
            ],
        );
        assert!(offset_paths(std::slice::from_ref(&notched), |_| 2.0).is_err());
        // and a cutter that does enter it
        assert!(offset_paths(&[notched], |_| 0.8).is_ok());
    }
}
