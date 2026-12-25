// =============================================================================
// EH3D-ROUTEPRO - src/bin/routepro_console.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! ROUTEPRO front end (console): the same screens in a terminal, with the keyboard and the mouse; no window system needed.
//!
//! Usage: `routepro-console [FILE.PLT] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--connection FILE] [--modern] [--dump]`
//!
//! The terminal must be at least 80 columns by 25 rows. `Ctrl+C` leaves at once.

use eh3d_drillpro::cli;
use eh3d_drillpro::console;
use eh3d_routepro::app::App;

const SETTINGS: &str = "eh3d-routepro.lang";
const USAGE: &str = "\
usage: routepro-console [FILE.PLT] [options]
\x20 --lang CODE          en, es, it, de, fr, pt, zh or ja
\x20 --data DIR           the folder of the configuration and the tool table
\x20 --connection FILE    another machine file
\x20 --modern, --classic  the menu-driven interface, or the classic screens (the default)
\x20 --dump               print the screen as text and leave
\x20 --machine ID         the machine of the server the jobs are for
\x20 --machines           list the machines and the stations of the server and leave
\x20 --server-status      ask the server how it is and leave
\x20 -h, --help           this help";

fn main() -> std::io::Result<()> {
    eh3d_drillpro::crash::install("routepro-console", env!("CARGO_PKG_VERSION"));
    cli::guard(USAGE);
    let o = cli::parse(SETTINGS, "ROUTEPRO.RCF");
    if o.machines {
        std::process::exit(cli::print_fleet(&o));
    }
    if o.server_status {
        std::process::exit(cli::print_server_status(&o));
    }
    if o.modern {
        let mut app = App::new(o.lang, &o.data);
        match eh3d_drillpro::protocol::connection::load(o.connection.as_deref()) {
            Ok(mut c) => {
                if let Some(m) = &o.machine {
                    c.server_machine = m.clone();
                }
                app.set_connection(c)
            }
            Err(e) => app.set_error(e),
        }
        if let Some(f) = &o.file {
            app.load_file(f);
        }
        if o.dump {
            let mut s = eh3d_drillpro::screen::Screen::default();
            app.render(&mut s);
            print!("{}", s.to_text());
            return Ok(());
        }
        return console::run(app, SETTINGS);
    }
    let app = cli::start_classic(App::new(o.lang, &o.data), &o);
    if o.dump {
        print!("{}", cli::dump_text(&app));
        return Ok(());
    }
    console::run(app, SETTINGS)
}
