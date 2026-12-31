// =============================================================================
// EH3D-ROUTEPRO - tests/server_job.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A routing job followed on the server, with the client of the suite: it is sent, started, followed, answered and stopped. A stand-in server that answers on
//! the computer; no machine is involved.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eh3d_drillpro::app::Input;
use eh3d_drillpro::classic::engine::{ClassicEngine, Outcome, Question};
use eh3d_drillpro::i18n::Lang;
use eh3d_drillpro::protocol::connection::{ConnectionConfig, Kind};
use eh3d_drillpro::screen::Screen;
use eh3d_routepro::app::App;

const NEW: &str = "POST /api/v1/machines/m/jobs";
const START: &str = "POST /api/v1/jobs/j1/start";
const JOB: &str = "GET /api/v1/jobs/j1";
const CANCEL: &str = "POST /api/v1/jobs/j1/cancel";
const CONFIRM: &str = "POST /api/v1/jobs/j1/confirm";
const MACHINE: &str = "GET /api/v1/machines/m";
const STOP: &str = "POST /api/v1/machines/m/stop";
const RUNNING: &str = r#"{"id":"j1","view":{},"state":"running"}"#;

/// What the stand-in answers and what it has been asked.
struct Server {
    /// The statuses of the new job (taken one by one, the last stays), of the reading of the job, of its cancel and of the stop of the machine.
    new: Mutex<Vec<u16>>,
    job: Mutex<u16>,
    cancel: Mutex<u16>,
    /// The body of an answered job.
    body: Mutex<String>,
    /// While set, the answer to the new job is held back.
    hold_new: AtomicBool,
    /// What a request that is not accepted is answered with.
    refusal: Mutex<String>,
    /// Every request: its method and path, and its body.
    seen: Mutex<Vec<(String, String)>>,
}

impl Server {
    fn saw(&self, line: &str) -> usize {
        let seen = self.seen.lock().unwrap();
        seen.iter().filter(|(l, _)| l == line).count()
    }

    fn sent(&self, line: &str) -> Vec<String> {
        let seen = self.seen.lock().unwrap();
        seen.iter()
            .filter(|(l, _)| l == line)
            .map(|(_, b)| b.clone())
            .collect()
    }

    fn says(&self, body: &str) {
        *self.body.lock().unwrap() = body.to_string();
    }

    fn requests(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}

/// Reads one request whole: its method and path, and its body.
fn read_request(s: &mut std::net::TcpStream) -> (String, String) {
    let mut request = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = s.read(&mut buf).unwrap_or(0);
        request.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&request);
        let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
            let length = head
                .lines()
                .filter_map(|l| l.split_once(':'))
                .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, v)| v.trim().parse::<usize>().ok())
                .unwrap_or(0);
            body.len() >= length
        });
        if n == 0 || whole {
            break;
        }
    }
    let text = String::from_utf8_lossy(&request);
    let line = text.lines().next().unwrap_or("");
    let line = line.rsplit_once(' ').map_or("", |(l, _)| l).to_string();
    let body = text.split_once("\r\n\r\n").map_or("", |(_, b)| b);
    (line, body.to_string())
}

fn stand_in() -> (Arc<Server>, String) {
    let server = Arc::new(Server {
        new: Mutex::new(vec![200]),
        job: Mutex::new(200),
        cancel: Mutex::new(200),
        body: Mutex::new(RUNNING.to_string()),
        hold_new: AtomicBool::new(false),
        refusal: Mutex::new(r#"{"error":"not_now"}"#.to_string()),
        seen: Mutex::new(Vec::new()),
    });
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let inner = server.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { return };
            let (line, sent) = read_request(&mut s);
            let status = match line.as_str() {
                NEW => {
                    let mut new = inner.new.lock().unwrap();
                    if new.len() > 1 {
                        new.remove(0)
                    } else {
                        new[0]
                    }
                }
                JOB => *inner.job.lock().unwrap(),
                CANCEL => *inner.cancel.lock().unwrap(),
                l if l.ends_with("/head/status") => 404,
                _ => 200,
            };
            inner.seen.lock().unwrap().push((line.clone(), sent));
            while line == NEW && inner.hold_new.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            let body = if line == MACHINE {
                // the machine on the server is set as this computer is
                let rcf = std::fs::read(
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/ROUTEPRO.RCF"),
                )
                .unwrap();
                let rcf: String = rcf.iter().map(|&b| b as char).collect();
                // the server reads these files with the layout of the drilling one, whose line with the chord angle is the sorting
                let dcf = rcf.replacen("\n05 ", "\n0  ", 1);
                assert_ne!(dcf, rcf);
                serde_json::json!({ "id": "m", "dcf": dcf, "rcf": rcf }).to_string()
            } else if status == 200 {
                inner.body.lock().unwrap().clone()
            } else {
                inner.refusal.lock().unwrap().clone()
            };
            let _ = write!(
                s,
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (server, address)
}

fn config(address: &str, kind: Kind) -> ConnectionConfig {
    let mut c = ConnectionConfig {
        kind,
        server_address: address.to_string(),
        server_machine: "m".into(),
        server_token: "t".into(),
        server_retries: 0,
        server_timeout_s: 2,
        ..Default::default()
    };
    c.tuning.confirm_start = false;
    c
}

fn loaded() -> App {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
    let mut app = App::new(Lang::En, &data);
    app.load_file(&data.join("FDEMO1.PLT"));
    app
}

/// A job of the sample plot started on the server `address`.
fn started(address: &str) -> App {
    let mut app = loaded();
    app.set_connection(config(address, Kind::Server));
    ClassicEngine::start(&mut app);
    assert!(app.is_real_job(), "{:?}", app.outcome());
    app
}

/// Ticks the program (what a front end does) until `done`.
fn until(what: &str, app: &mut App, mut done: impl FnMut(&mut App) -> bool) {
    let t0 = Instant::now();
    loop {
        ClassicEngine::tick(app, 1);
        if done(app) {
            return;
        }
        assert!(
            t0.elapsed() < Duration::from_secs(30),
            "{what}: {:?}",
            app.outcome()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn text(app: &App) -> String {
    let mut s = Screen::default();
    app.render(&mut s);
    s.to_text()
}

#[test]
fn a_program_that_was_not_set_to_the_server_asks_it_nothing() {
    assert_eq!(ConnectionConfig::default().kind, Kind::Demo);
    let (server, address) = stand_in();
    let mut app = loaded();
    // the address is there, the connection is the one the program comes with
    app.set_connection(config(&address, Kind::Demo));
    ClassicEngine::start(&mut app);
    assert!(!app.is_real_job());
    for _ in 0..50 {
        ClassicEngine::tick(&mut app, 10);
    }
    assert_eq!(server.requests(), 0);
}

#[test]
fn a_job_is_sent_started_followed_and_counted_by_the_paths_the_server_has_done() {
    let (server, address) = stand_in();
    let mut app = started(&address);
    until("running", &mut app, |_| server.saw(JOB) >= 1);
    assert_eq!(server.saw(NEW), 1);
    assert_eq!(server.saw(START), 1);
    let request: serde_json::Value = serde_json::from_str(&server.sent(NEW)[0]).unwrap();
    assert_eq!(request["kind"], "route");
    let paths = request["paths"].as_array().unwrap().len();
    assert!(paths >= 2, "{paths}");
    // a job on the server cannot be held from here: the key of the pause does nothing and the screen says it goes on
    app.handle(Input::Char('p'));
    assert_eq!(app.hold(), eh3d_drillpro::hold::Hold::Impossible);
    // one path done: the share of the items would say something else
    server.says(
        r#"{"id":"j1","view":{},"state":"running","holes_done":1,"items_done":999,"items_total":1000}"#,
    );
    until("one path", &mut app, |a| a.done() == 1);
    assert!(app.started());
    server.says(r#"{"id":"j1","view":{},"state":"done"}"#);
    until("done", &mut app, |a| a.done() == paths);
    assert_eq!(app.outcome(), Outcome::Completed);
}

#[test]
fn a_busy_or_refusing_server_does_not_end_the_following() {
    for status in [503u16, 429, 401, 500] {
        let (server, address) = stand_in();
        *server.job.lock().unwrap() = status;
        let mut app = started(&address);
        until("the job is read again", &mut app, |_| server.saw(JOB) >= 3);
        assert_eq!(app.outcome(), Outcome::Completed, "{status}");
        assert!(app.is_real_job(), "{status}");
        // the server is back: the job is followed to its end
        *server.job.lock().unwrap() = 200;
        server.says(r#"{"id":"j1","view":{},"state":"cancelled"}"#);
        until("the end", &mut app, |a| a.outcome() == Outcome::Cancelled);
    }
}

#[test]
fn a_job_the_server_no_longer_has_fails() {
    let (server, address) = stand_in();
    *server.job.lock().unwrap() = 404;
    let mut app = started(&address);
    until("failed", &mut app, |a| {
        matches!(a.outcome(), Outcome::Failed(_))
    });
}

#[test]
fn a_cancel_that_is_refused_stops_the_machine_and_is_asked_again() {
    for status in [503u16, 429, 401] {
        let (server, address) = stand_in();
        *server.job.lock().unwrap() = status;
        *server.cancel.lock().unwrap() = status;
        let mut app = started(&address);
        until("the job is read", &mut app, |_| server.saw(JOB) >= 1);
        app.handle(Input::Esc);
        until("the machine is told to stop", &mut app, |_| {
            server.saw(STOP) >= 1 && server.saw(CANCEL) >= 2
        });
        assert!(app.is_real_job());
    }
}

#[test]
fn leaving_the_screen_after_a_stop_still_delivers_it() {
    let (server, address) = stand_in();
    let mut app = started(&address);
    until("the job is read", &mut app, |_| server.saw(JOB) >= 1);
    ClassicEngine::stop(&mut app);
    drop(app);
    let t0 = Instant::now();
    while server.saw(CANCEL) == 0 {
        assert!(t0.elapsed() < Duration::from_secs(10), "the stop was lost");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_stop_pressed_while_the_job_is_being_made_never_starts_the_machine() {
    let (server, address) = stand_in();
    server.hold_new.store(true, Ordering::SeqCst);
    let mut app = started(&address);
    until("asked", &mut app, |_| server.saw(NEW) == 1);
    app.handle(Input::Esc);
    server.hold_new.store(false, Ordering::SeqCst);
    until("cancelled", &mut app, |a| a.outcome() == Outcome::Cancelled);
    assert_eq!(server.saw(CANCEL), 1);
    assert_eq!(server.saw(START), 0);
}

#[test]
fn a_confirmation_names_the_question_that_was_on_the_screen() {
    let (server, address) = stand_in();
    server.says(
        r#"{"id":"j1","view":{},"state":"waiting_operator","pause":{"kind":"spindle_start","question":"q0a1b2c3"}}"#,
    );
    let mut app = started(&address);
    until("the question", &mut app, |a| {
        a.question() == Some(Question::SpindleStart)
    });
    assert_eq!(server.saw(CONFIRM), 0, "nothing is answered by itself");
    app.answer(true);
    until("answered", &mut app, |_| server.saw(CONFIRM) >= 1);
    assert_eq!(server.sent(CONFIRM)[0], r#"{"question":"q0a1b2c3"}"#);
}

#[test]
fn a_server_that_does_not_take_the_chaining_gets_the_job_without_it_and_the_screen_says_so() {
    let (server, address) = stand_in();
    *server.new.lock().unwrap() = vec![422, 200];
    *server.refusal.lock().unwrap() =
        r#"{"error":"unknown_field","detail":"unknown field rack"}"#.into();
    let mut app = loaded();
    app.set_connection(config(&address, Kind::Server));
    let options = eh3d_drillpro::job::JobOptions {
        rack_first: 2,
        ..Default::default()
    };
    ClassicEngine::set_job_options(&mut app, options);
    ClassicEngine::start(&mut app);
    until("followed", &mut app, |_| server.saw(JOB) >= 1);
    let sent = server.sent(NEW);
    assert_eq!(sent.len(), 2);
    assert!(sent[0].contains("\"rack\""), "{}", sent[0]);
    assert!(!sent[1].contains("\"rack\""), "{}", sent[1]);
    assert_eq!(server.saw(START), 1);
    let plain = text(&loaded());
    let shown = text(&app);
    assert_ne!(plain, shown);
}

#[test]
fn a_job_is_not_sent_to_a_server_whose_machine_is_set_otherwise() {
    let (server, address) = stand_in();
    let mut app = loaded();
    app.set_connection(config(&address, Kind::Server));
    ClassicEngine::settings_mut(&mut app).unwrap().offset_mm = (7.5, 2.5);
    ClassicEngine::start(&mut app);
    until("refused", &mut app, |a| {
        matches!(a.outcome(), Outcome::Failed(_))
    });
    assert_eq!(server.saw(NEW), 0);
}

#[test]
fn a_refusal_that_is_not_about_an_unknown_field_is_not_sent_again() {
    let (server, address) = stand_in();
    *server.new.lock().unwrap() = vec![422, 200];
    *server.refusal.lock().unwrap() = r#"{"error":"bad_rack"}"#.into();
    let mut app = loaded();
    app.set_connection(config(&address, Kind::Server));
    let options = eh3d_drillpro::job::JobOptions {
        rack_first: 2,
        ..Default::default()
    };
    ClassicEngine::set_job_options(&mut app, options);
    ClassicEngine::start(&mut app);
    until("refused", &mut app, |a| {
        matches!(a.outcome(), Outcome::Failed(_))
    });
    assert_eq!(server.saw(NEW), 1);
}
