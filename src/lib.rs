// =============================================================================
// EH3D-ROUTEPRO - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! ROUTEPRO: HP-GL routing front end for the Bungard CCD machine.
//! The serial protocol, text-mode screen and language support are shared with `eh3d-drillpro`.

pub mod app;
pub mod eh3dfile;
pub use eh3d_bungard_formats::{dxf, gerber};
pub mod hpgl;
pub mod job;
pub mod offset;
pub mod texts;
pub use eh3d_bungard_formats::route_tools as tools;
