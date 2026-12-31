// =============================================================================
// EH3D-ROUTEPRO - tests/stop_latency.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! How soon a stop is obeyed while the router cuts on a serial port, where every byte is sent on its own: on a simulator that keeps its
//! own clock. On a USB adapter or a node a cut goes out as one stream and this does not apply. Not tried on a machine.

use std::cell::Cell;
use std::io;
use std::rc::Rc;

use eh3d_drillpro::protocol::connection::{ConnectionConfig, Kind};
use eh3d_drillpro::protocol::execute::{run_items, Hooks, Outcome};
use eh3d_drillpro::protocol::job::{Item, Pause};
use eh3d_drillpro::protocol::motion::Geometry;
use eh3d_drillpro::protocol::safety::{Machine, Verified};
use eh3d_drillpro::protocol::{ModemStatus, Simulator, Transport};
use eh3d_routepro_protocol::route::{plan_polyline, RouteParams};

/// The most that may pass between the stop being asked and the job giving up, in microseconds.
const LIMIT_US: u64 = 200_000;

/// The simulator with a clock the operator can look at.
struct Timed {
    sim: Simulator,
    clock: Rc<Cell<u64>>,
}

impl Transport for Timed {
    fn set_dtr(&mut self, on: bool) -> io::Result<()> {
        self.sim.set_dtr(on)
    }
    fn write_byte(&mut self, byte: u8) -> io::Result<()> {
        self.sim.write_byte(byte)
    }
    fn status(&mut self) -> io::Result<ModemStatus> {
        self.sim.status()
    }
    fn sleep_us(&mut self, us: u64) {
        self.clock.set(self.clock.get() + us);
        self.sim.sleep_us(us)
    }
}

/// Presses the stop once the clock of the machine reaches `at`.
struct StopAt {
    clock: Rc<Cell<u64>>,
    at: u64,
}

impl Hooks for StopAt {
    fn pause(&mut self, _: Pause) -> bool {
        true
    }
    fn progress(&mut self, _: usize, _: usize) {}
    fn cancelled(&mut self) -> bool {
        self.clock.get() >= self.at
    }
}

#[test]
fn a_stop_while_the_router_goes_down_or_cuts_on_a_serial_port_is_obeyed_at_once() {
    let tool = RouteParams {
        depth_mm: 1.6,
        passes: 1,
        feed_xy_mm_min: 500.0,
        feed_z_mm_min: 300.0,
        approach_mm: 5.0,
    };
    let plan = plan_polyline(
        (0.0, 0.0),
        &[(0.0, 0.0), (100.0, 0.0)],
        &tool,
        &Geometry::default(),
    );
    let whole_us: f64 = plan.steps.iter().map(|s| s.delay_us).sum();
    let serial = ConnectionConfig {
        kind: Kind::Rs232,
        ..ConnectionConfig::default()
    };
    // half a second is the plunge; half of the whole plan is well inside the cut
    for stop_after_us in [500_000, whole_us as u64 / 2] {
        let clock = Rc::new(Cell::new(0));
        let mut machine = Machine::new(Timed {
            sim: Simulator::default(),
            clock: clock.clone(),
        });
        machine.set_pacing(serial.pacing());
        machine.connect().unwrap();
        machine.arm(Verified::all()).unwrap();
        let start = clock.get();
        let mut operator = StopAt {
            clock: clock.clone(),
            at: start + stop_after_us,
        };
        let items = [Item::Steps(plan.steps.clone())];
        let outcome = run_items(&mut machine, &items, &mut operator).unwrap();
        assert_eq!(outcome, Outcome::Cancelled);
        let took = clock.get() - start;
        assert!(
            took <= stop_after_us + LIMIT_US,
            "asked at {stop_after_us} us, obeyed at {took} us"
        );
    }
}
