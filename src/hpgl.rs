// =============================================================================
// EH3D-ROUTEPRO - src/hpgl.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The plot files the program cuts: they are read by `eh3d-parser-hpgl` (the reader shared by the programs of the suite), and the checks of a file that
//! came with the formats of the Bungard machines (`diagnose`, the limits of the size of a file) stay as they were.
//!
//! The two readers give the same paths, pens and count of commands left out on every plot the older reader could read, and tell the same problems by line
//! and kind; they differ on one thing, a field that is a number only to a computer: `inf`, `-inf`, `nan` or `1e999`. The older reader took such a field as
//! the largest whole number, which moved the cutter to the end of the table; this one tells it is not a number and leaves it out. Here the plot is refused
//! in both cases: [`diagnose`] tells such a field as a number that cannot be read (`EH3D-FORMATS-006`) and the program does not take a plot that
//! [`diagnose`] finds something in. The same goes for a reading that stopped at its limit of points: the rest of the plot was not read, so a job from it
//! would cut less than the plot draws, and [`diagnose`] tells it as a file too large (`EH3D-FORMATS-011`). There is no limit of time here, as there was none before.

use eh3d_bungard_formats::error::{Code, FormatError};
use eh3d_bungard_formats::hpgl as older;
use eh3d_bungard_formats::limits::{LimitVerdict, ReaderLimits};
use eh3d_parser_hpgl::{codes, ParseLimits};

pub use eh3d_bungard_formats::hpgl::segments_for_chord;
/// A run of points the pen draws with one pen (points in plotter units).
pub use eh3d_parser_hpgl::Path as Polyline;
pub use eh3d_parser_hpgl::{Plot, SEGMENTS_PER_CIRCLE, UNIT_MM};

/// Reads a plot file; the arcs and the circles are cut into [`SEGMENTS_PER_CIRCLE`] chords to a whole circle.
pub fn parse(text: &str) -> Plot {
    parse_with(text, SEGMENTS_PER_CIRCLE)
}

/// Like [`parse`], with the number of chords of a whole circle that the configuration of the machine asks for.
pub fn parse_with(text: &str, segments_per_circle: u32) -> Plot {
    eh3d_parser_hpgl::parse_with(text, segments_per_circle, &limits())
}

/// The limits of one reading: the most points and diagnostics the reader of the suite keeps, and no limit of time. The size of a file is limited before it
/// is read (`reader_limits.cfg`); the older reader had no limit of time and a slow computer must not turn down a plot it read, so the clock is off.
fn limits() -> ParseLimits {
    ParseLimits {
        max_ms: u64::MAX,
        ..ParseLimits::default()
    }
}

/// A plot of the formats of the Bungard machines (the outline read from a DXF drawing or a Gerber file is one) as the plot of the reader of the suite.
pub fn from_older(plot: older::Plot) -> Plot {
    Plot {
        paths: plot
            .paths
            .into_iter()
            .map(|p| Polyline {
                pen: p.pen,
                points: p.points,
            })
            .collect(),
        ignored: plot.ignored,
        diagnostics: Vec::new(),
    }
}

/// [`parse_with`] after the check of the size of the file: a file past a hard limit of `limits` is refused with `EH3D-FORMATS-011`, one past a warning
/// limit is read and the verdict says so, so that a program can tell the user.
pub fn parse_limited(
    text: &str,
    segments_per_circle: u32,
    limits: &ReaderLimits,
) -> Result<(Plot, LimitVerdict), FormatError> {
    let verdict = limits.guard(text)?;
    Ok((parse_with(text, segments_per_circle), verdict))
}

/// What the reading of a plot drops or does not follow without a word, by line: what the formats of the Bungard machines tell (a number that cannot be
/// read, a coordinate without its pair, a command that changes what is cut, a scaling that is not applied as written) and, from the reader of the
/// suite, a field that is not a finite number and a reading that stopped at one of its limits. A clean file gives an empty list.
pub fn diagnose(text: &str) -> Vec<FormatError> {
    let mut found = older::diagnose(text);
    for d in parse(text).diagnostics {
        let code = if d.code == codes::HPGL_NUMBER_INVALID {
            // a field the older checks already told is not told twice (the message of the reader names the field first, between quotes)
            if found.iter().any(|f| {
                f.code == Code::HpglBadNumber
                    && f.line == Some(d.line)
                    && d.message.starts_with(&format!("'{}'", f.detail))
            }) {
                continue;
            }
            Code::HpglBadNumber
        } else if d.code == codes::LIMIT_EXCEEDED {
            Code::FileTooLarge
        } else {
            continue;
        };
        found.push(FormatError {
            code,
            line: Some(d.line),
            column: None,
            detail: d.message,
        });
    }
    found
}
