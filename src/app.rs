// =============================================================================
// EH3D-ROUTEPRO - src/app.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! ROUTEPRO application state and text-mode rendering.

use std::path::{Path, PathBuf};

use eh3d_drillpro::app::Input;
use eh3d_drillpro::config::{self, Config};
use eh3d_drillpro::eh3dfile::{mark_of, Changed, Choice, ProjectJob};
use eh3d_drillpro::hold::{self, Hold};
use eh3d_drillpro::i18n::{str_width, Lang};
use eh3d_drillpro::input_guard::{self, InputKind};
use eh3d_drillpro::job::Geometry;
use eh3d_drillpro::progress::Progress;
use eh3d_drillpro::protocol::connection::ConnectionConfig;
use eh3d_drillpro::protocol::connection::Kind as ConnectionKind;
use eh3d_drillpro::protocol::job::{Item, JobMachine, Pause};
use eh3d_drillpro::protocol::{connect, Simulator};
use eh3d_drillpro::runner::{RealRun, RunState};

use crate::eh3dfile;
use crate::{dxf, gerber};
use eh3d_drillpro::screen::*;
use eh3d_drillpro::textapp::TextApp;

use crate::hpgl::{self, Plot, UNIT_MM};
use crate::job::plan_route_job_atc_marked;
use crate::texts::{tr, Text};
use crate::tools::{self, Tool};
use eh3d_bungard_formats::limits::{LimitVerdict, ReaderLimits};
use eh3d_project::manufacturing::JobFile;
use eh3d_project::suitetext::S;
use eh3d_project::suiteview;

#[derive(Debug, Clone, PartialEq)]
enum Mode {
    Main,
    FileDialog,
    Paths,
    Tools,
    Config,
    Language,
    Running,
    ConfirmQuit,
    /// The summary of the job waits for Enter before a machine that moves is started.
    ConfirmStart,
}

struct Entry {
    name: String,
    dir: bool,
}

struct Run {
    /// Paths whose cut has been completed.
    done: usize,
    sim: Simulator,
    connected: bool,
    /// The job on a real machine (a connection other than `demo`); the simulator above is then unused.
    real: Option<RealRun>,
    /// The plan of the job: the same items go to the machine and to the simulator.
    items: Vec<Item>,
    /// The next item of the plan for the simulated job (a real run reports its own).
    next: usize,
    /// The time each item takes and the item that ends each path: the paths done and the time left come from the item the job has reached.
    progress: Progress,
    /// The paths of the job in the order they are routed (with the copies of a panel).
    plan: Vec<crate::hpgl::Polyline>,
    /// Paths left out because they end outside the working area.
    skipped: usize,
    /// The simulated job waits for the operator at this dialog.
    waiting: Option<Pause>,
    /// Seconds of machine time already spent on the item that is running (the simulated job follows the clock).
    item_clock: f64,
    /// The sound of the tool change has been played for the dialog that is on.
    pause_sounded: bool,
    /// The items after which the tool is clear of the board (the end of each path): where a pause can hold.
    safe: Vec<usize>,
    /// The pause of the simulated job (a real run keeps its own).
    hold: eh3d_drillpro::hold::SimHold,
}

impl Run {
    /// How much of the job is done (0 to 1, by the time the items take on the machine) and the seconds left.
    fn time_progress(&self) -> (f64, f64) {
        let into = if self.real.is_some() {
            0.0
        } else {
            self.item_clock
        };
        (
            self.progress.fraction(self.next, into),
            self.progress.remaining_seconds(self.next, into),
        )
    }
}

pub struct App {
    pub lang: Lang,
    /// The layer of a project that is loaded, when the job came from an `.eh3d` file.
    project: Option<ProjectJob>,
    teach: Option<eh3d_drillpro::runner::TeachSession>,
    /// The link the next hand session uses instead of the one of the connection (a simulator that is watched).
    teach_link: Option<Box<dyn eh3d_drillpro::protocol::Transport + Send>>,
    mode: Mode,
    dir: PathBuf,
    entries: Vec<Entry>,
    sel: usize,
    plot: Option<(PathBuf, Plot)>,
    error: Option<String>,
    warning: Option<String>,
    tools: Vec<Tool>,
    tools_found: bool,
    /// The machine file in use is the one that comes inside the program: the folder has none.
    config_builtin: bool,
    /// The last file asked for could not be read and the one of before is still loaded: the next start only says so.
    stale: bool,
    config: Option<Config>,
    settings: Option<config::MachineSettings>,
    /// The thickness of the board in mm: the one of the machine file at the start, then the one chosen in the window.
    board_mm: f64,
    geometry: Geometry,
    connection: ConnectionConfig,
    run: Option<Run>,
    /// The folder of `ROUTEPRO.RTD` and `ROUTEPRO.RCF`, and the text of both files as they were read (to write them back).
    data_dir: PathBuf,
    config_text: Option<String>,
    tools_text: Option<String>,
    /// What the main form and the Panelization dialog add to the job.
    job_options: eh3d_drillpro::job::JobOptions,
    /// The lines of the summary that wait for the person's answer, and whether it was accepted (the next start goes through).
    summary: Option<Vec<String>>,
    summary_ok: bool,
    pub quit: bool,
    /// What a person is being asked to agree to before the plan is written into the project; `None` while nothing is asked.
    asking: Option<Vec<String>>,
    /// The copy made for "save as" and the project before it, while the question about its signature waits.
    save_as_undo: Option<(PathBuf, ProjectJob)>,
    /// The window of a project that another program saved since it was read; `None` while there is nothing to say.
    changed: Option<Changed>,
}

const MENU_BG: u8 = LIGHT_GRAY;
const WIN_BG: u8 = CYAN;

impl App {
    /// `data_dir` is where `ROUTEPRO.RTD` and `ROUTEPRO.RCF` are looked up.
    pub fn new(lang: Lang, data_dir: &Path) -> Self {
        let read = |name: &str| {
            std::fs::read(data_dir.join(name))
                .ok()
                .map(|b| b.iter().map(|&c| c as char).collect::<String>())
        };
        let tool_text = read("ROUTEPRO.RTD");
        // a folder with no machine file starts from the one that comes with the program (as the drilling program does), so the offset and the other settings are
        // the same in both programs and a job of drilling and routing lands on the same board
        let own_config = read("ROUTEPRO.RCF");
        let config_builtin = own_config.is_none();
        let config_text = own_config.or_else(|| {
            Some(
                include_bytes!("../config/ROUTEPRO.RCF")
                    .iter()
                    .map(|&c| c as char)
                    .collect::<String>(),
            )
        });
        let config = config_text.as_deref().and_then(config::parse);
        let settings = config.as_ref().and_then(|c| c.route_settings());
        let geometry = eh3d_drillpro::job::geometry_from(settings.as_ref());
        let mut app = App {
            lang,
            project: None,
            mode: Mode::Main,
            dir: data_dir.to_path_buf(),
            entries: Vec::new(),
            sel: 0,
            plot: None,
            error: None,
            warning: None,
            tools_found: tool_text.is_some(),
            config_builtin,
            stale: false,
            tools: tool_text.as_deref().map(tools::parse).unwrap_or_default(),
            data_dir: data_dir.to_path_buf(),
            config_text,
            tools_text: tool_text,
            job_options: eh3d_drillpro::job::JobOptions::default(),
            config: config.clone(),
            board_mm: settings.as_ref().map_or(1.6, |m| m.board_mm),
            settings,
            geometry,
            connection: ConnectionConfig::default(),
            run: None,
            teach: None,
            teach_link: None,
            summary: None,
            summary_ok: false,
            quit: false,
            asking: None,
            save_as_undo: None,
            changed: None,
        };
        app.dir = config::work_dir(data_dir, app.config.as_ref());
        app.refresh_entries();
        app
    }

    /// Chooses how the job reaches the machine (see the connection file). `demo` runs on the simulator.
    pub fn set_connection(&mut self, connection: ConnectionConfig) {
        self.connection = connection;
    }

    /// Shows a problem found at start-up (for example a mistake in the connection file) on the main screen.
    pub fn set_error(&mut self, message: String) {
        self.error = Some(message);
    }

    /// Machine data for the job: from the configuration file when it was read, defaults otherwise.
    /// The next hand session of the Offset window runs over this link instead of the one of the connection, also in the demonstration (a simulator that is
    /// watched).
    pub fn set_teach_link(&mut self, link: Box<dyn eh3d_drillpro::protocol::Transport + Send>) {
        self.teach_link = Some(link);
    }

    fn job_machine(&self) -> JobMachine {
        let mut machine = eh3d_drillpro::job::job_machine(
            self.settings.as_ref(),
            self.geometry,
            &self.connection,
            self.board_mm,
        );
        // the thickness chosen in the window wins over the one of the machine file (the window starts with the file's)
        machine.board_mm = self.board_mm;
        machine
    }

    /// Refuses a height map that asks for more than `level_max_lift_mm` of the machine file anywhere along the paths, naming the point and the correction asked there.
    /// The paths of the plot as the centre of the cutter goes: closed ones moved by the radius the machine file gives (`cutter_mm`), the rest as drawn.
    fn cutter_paths(&self, paths: &[hpgl::Polyline]) -> Result<Vec<hpgl::Polyline>, String> {
        crate::offset::offset_paths(paths, |pen| self.connection.tuning.cutter_of(pen)).map_err(
            |e| {
                format!(
                    "{} (T{}, {} mm)",
                    tr(self.lang, Text::ErrCutterFits),
                    e.pen,
                    e.diameter_mm
                )
            },
        )
    }

    fn check_levelling_of(&self, paths: &[hpgl::Polyline]) -> Result<(), String> {
        let max = self.connection.tuning.level_max_lift_mm;
        crate::job::check_levelling(
            paths,
            &self.job_machine(),
            self.job_options.table.as_ref(),
            max,
        )
        .map_err(|p| {
            if p.lift_mm.is_nan() {
                return format!(
                    "{} (X {:.1} Y {:.1} mm)",
                    tr(self.lang, Text::ErrLevelUncovered),
                    p.x_mm,
                    p.y_mm
                );
            }
            format!(
                "{} (X {:.1} Y {:.1} mm: {:.2} / {max:.2} mm)",
                tr(self.lang, Text::ErrLevelLift),
                p.x_mm,
                p.y_mm,
                p.lift_mm
            )
        })?;
        let machine = self.job_machine();
        crate::job::check_travel_clearance(paths, &machine, self.job_options.table.as_ref())
            .map_err(|p| {
                format!(
                    "{} (X {:.1} Y {:.1} mm: {:.2} / {:.2} mm)",
                    tr(self.lang, Text::ErrLevelTravel),
                    p.x_mm,
                    p.y_mm,
                    p.lift_mm,
                    crate::job::travel_mm(&machine)
                )
            })
    }

    /// Loads a plotter file, a drawing or a board outline, or the first outline layer of the job of an `.eh3d` project. What was loaded stays when the new one cannot be read.
    pub fn load_file(&mut self, path: &Path) {
        self.error = None;
        self.load_plain(path);
        self.stale = self.error.is_some() && self.plot.is_some();
    }

    fn load_plain(&mut self, path: &Path) {
        if eh3d_project::manufacturing::is_project(path) {
            self.load_project(path);
            return;
        }
        match std::fs::read(path) {
            Ok(bytes) => {
                // a file of its own takes the place of the layer of a project
                if self.load_bytes(path, &bytes) {
                    self.project = None;
                }
            }
            Err(e) => self.error = Some(format!("{}: {e}", tr(self.lang, Text::ErrRead))),
        }
    }

    fn load_project(&mut self, path: &Path) {
        match ProjectJob::open(&eh3dfile::KIT, path, "outline") {
            Ok(job) => {
                // the plan names the layer, and the dialogs stay in the folder of the project
                let shown = path.with_file_name(job.layer.file_name());
                if self.load_bytes(&shown, &job.layer.bytes) {
                    self.warning = eh3d_drillpro::summary::join_warnings(
                        Some(job.notice(self.lang.code())),
                        self.warning.take(),
                    );
                    self.project = Some(job);
                }
            }
            Err(why) => self.error = Some(why),
        }
    }

    /// Loads one outline layer of the job of a project, for a plan; the reason when it is not taken.
    pub fn load_layer(&mut self, project: &Path, layer: &JobFile) -> Result<(), String> {
        if self.load_bytes(&project.with_file_name(layer.file_name()), &layer.bytes) {
            Ok(())
        } else {
            let why = self.error.clone().unwrap_or_default();
            Err(format!("{}: {why}", layer.rel))
        }
    }

    /// What keeping the plan would take away from the project (a signature), in the language of the screen; empty when there is nothing to ask. A project that cannot be read asks
    /// nothing: the write says why it cannot be done.
    pub fn signature_question(&mut self) -> Vec<String> {
        let Some(job) = &self.project else {
            return Vec::new();
        };
        let path = job.path.clone();
        match eh3dfile::signature_warnings(&path, &job.seen, self.lang.code()) {
            Ok(asked) => asked,
            Err(why) => {
                if suiteview::is_changed_refusal(&why) {
                    self.refused(&path, why);
                }
                Vec::new()
            }
        }
    }

    /// The window of a project that another program saved, while it is open.
    pub fn changed(&self) -> Option<&Changed> {
        self.changed.as_ref()
    }

    /// A write that failed. When the reason is that another program saved the project, it is said in the language of the screen and the screen offers to
    /// read it again, to save a copy under another name or to close.
    fn refused(&mut self, project: &Path, why: String) {
        if suiteview::is_changed_refusal(&why) {
            let changed = Changed::new(project);
            self.asking = None;
            self.warning = None;
            self.error = Some(changed.message(self.lang));
            self.changed = Some(changed);
        } else {
            self.error = Some(why);
        }
    }

    fn choose_changed(&mut self, choice: Choice) {
        let Some(mut changed) = self.changed.take() else {
            return;
        };
        match choice {
            Choice::Close => {}
            Choice::ReadAgain => {
                self.error = None;
                self.load_project(changed.path());
                // a project that cannot be read now is said, and the choice stays
                if let Some(why) = self.error.clone() {
                    changed.say(why);
                    self.changed = Some(changed);
                }
            }
            Choice::SaveAs => self.save_project_as(changed),
        }
    }

    /// Keeps the plan in a copy of the project under the name of the box, with every branch as it is now.
    fn save_project_as(&mut self, mut changed: Changed) {
        let Some(job) = self.project.clone() else {
            return;
        };
        let copy = match changed.copy(self.lang) {
            Ok(copy) => copy,
            Err(why) => {
                changed.say(why);
                self.changed = Some(changed);
                return;
            }
        };
        let mut moved = job.clone();
        moved.path = copy.clone();
        moved.seen = mark_of(&eh3dfile::KIT, &copy).unwrap_or_default();
        self.project = Some(moved);
        self.error = None;
        self.ask_keep_plan();
        if let (None, Some(why)) = (&self.asking, self.error.clone()) {
            // a copy that could not be written to is not left behind
            let _ = std::fs::remove_file(&copy);
            self.project = Some(job);
            changed.say(why);
            self.changed = Some(changed);
        } else if self.asking.is_some() {
            self.save_as_undo = Some((copy, job));
        }
    }

    /// Keeps the plan as [`App::keep_plan`] does, but asks first when writing would remove a signature of the project: nothing is written unless the person agrees.
    pub fn ask_keep_plan(&mut self) {
        let asked = self.signature_question();
        if self.changed.is_some() {
            return;
        }
        if asked.is_empty() {
            self.keep_plan();
        } else {
            self.asking = Some(asked);
        }
    }

    /// The windows about the project alone, for the classic screens: the question of a write and the one of a project saved by another program.
    fn render_prompt(&self, s: &mut Screen) {
        if let Some(lines) = &self.asking {
            self.render_asking(s, lines);
        }
        if let Some(changed) = &self.changed {
            changed.render(s, self.lang);
        }
    }

    /// Whether the screen is asking to agree to a write into the project.
    pub fn is_asking(&self) -> bool {
        self.asking.is_some()
    }

    fn answer_asking(&mut self, write: bool) {
        let undo = self.save_as_undo.take();
        if self.asking.take().is_none() {
            return;
        }
        if write {
            self.keep_plan();
        } else if let Some((copy, job)) = undo {
            // a copy without its plan is not left behind, and the project stays the one that was open
            let _ = std::fs::remove_file(&copy);
            self.project = Some(job);
        }
    }

    /// The question window: where it is, how wide it is and the columns of its two buttons.
    fn asking_layout(&self, lines: &[String]) -> (usize, usize, usize, usize, usize) {
        let yes = format!("[ {} ]", tr(self.lang, Text::BtnYes));
        let no = format!("[ {} ]", tr(self.lang, Text::BtnNo));
        let buttons = str_width(&yes) + 3 + str_width(&no);
        let w = (lines.iter().map(|l| str_width(l)).max().unwrap_or(0) + 4)
            .max(buttons + 4)
            .max(str_width(S::ConfirmTitle.tr(self.lang.code())) + 6)
            .min(COLS - 2);
        let h = lines.len() + 5;
        let x = (COLS - w) / 2;
        let at = x + (w.saturating_sub(buttons)) / 2;
        (x, 8, w, h, at)
    }

    fn render_asking(&self, s: &mut Screen, lines: &[String]) {
        let (x, y, w, h, at) = self.asking_layout(lines);
        s.window(x, y, w, h, S::ConfirmTitle.tr(self.lang.code()), WHITE, RED);
        for (i, line) in lines.iter().enumerate() {
            s.text(x + 2, y + 1 + i, line, WHITE, RED);
        }
        let yes = format!("[ {} ]", tr(self.lang, Text::BtnYes));
        let no = format!("[ {} ]", tr(self.lang, Text::BtnNo));
        s.text(at, y + h - 2, &yes, YELLOW, RED);
        s.text(at + str_width(&yes) + 3, y + h - 2, &no, YELLOW, RED);
    }

    /// A click while the screen asks: one of the two buttons answers, anything else is left alone.
    fn click_asking(&mut self, col: usize, row: usize) {
        let Some(lines) = &self.asking else {
            return;
        };
        let (_, y, _, h, at) = self.asking_layout(lines);
        let yes = str_width(&format!("[ {} ]", tr(self.lang, Text::BtnYes)));
        let no = str_width(&format!("[ {} ]", tr(self.lang, Text::BtnNo)));
        if row != y + h - 2 {
            return;
        }
        if (at..at + yes).contains(&col) {
            self.answer_asking(true);
        } else if (at + yes + 3..at + yes + 3 + no).contains(&col) {
            self.answer_asking(false);
        }
    }

    /// Keeps the plan of the layer of the project that is loaded in the branch `routepro/` of the project, and says on the screen how it went. Nothing happens without a project.
    pub fn keep_plan(&mut self) {
        let Some(job) = self.project.clone() else {
            return;
        };
        let saved = self
            .plan_report()
            .and_then(|lines| eh3dfile::save_plan_since(&job.path, &job.seen, &job.layer, &lines));
        match saved {
            Ok(said) => {
                if let Some(open) = &mut self.project {
                    open.seen = mark_of(&eh3dfile::KIT, &job.path).unwrap_or_default();
                }
                let name = eh3dfile::plan_name(&job.path, &job.layer);
                let code = self.lang.code();
                // a signature that the write removed is told first, in the language of the screen
                let (words, other) = eh3d_project::suiteview::notices(&said);
                let kept = ProjectJob::saved_notice(&name, code);
                let line = words
                    .iter()
                    .map(|w| w.text(code))
                    .chain(other)
                    .chain(std::iter::once(kept))
                    .collect::<Vec<_>>()
                    .join(". ");
                self.error = None;
                self.warning = Some(line);
            }
            Err(why) => self.refused(&job.path, why),
        }
    }

    /// Reads the plot, the drawing or the outline in `bytes`, named by `path`, and says whether it was taken.
    fn load_bytes(&mut self, path: &Path, bytes: &[u8]) -> bool {
        self.asking = None;
        self.save_as_undo = None;
        self.changed = None;
        let text: String = bytes.iter().map(|&c| c as char).collect();
        let segments = self
            .settings
            .as_ref()
            .map_or(hpgl::SEGMENTS_PER_CIRCLE, |s| {
                hpgl::segments_for_chord(s.chord_angle)
            });
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        // a file that is far too big, not text or with absurd numbers is turned down with its code and line before the reader sees it
        let kind = match path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .as_deref()
        {
            Some(dxf::EXTENSION) => InputKind::Dxf,
            Some(e) if gerber::OUTLINE_EXTENSIONS.contains(&e) => InputKind::Gerber,
            _ => InputKind::Hpgl,
        };
        if let Err(problem) = input_guard::check(kind, &text) {
            self.error = Some(format!("{name}: {problem}"));
            return false;
        }
        // the drawing of a board (DXF) and its outline (Gerber) are cut as a plotter file would be; every reader first checks the size of the file against
        // the limits of reader_limits.cfg (a file past a hard limit is refused, one past a warning limit is read and said)
        let limits = ReaderLimits::default();
        let refusal = |e: eh3d_bungard_formats::error::FormatError, lang: Lang| {
            eh3d_drillpro::summary::refusal_message(&e, lang)
        };
        let lang = self.lang;
        let read: Result<(Plot, LimitVerdict), String> = match path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .as_deref()
        {
            Some(dxf::EXTENSION) => limits
                .guard(&text)
                .map_err(|e| refusal(e, lang))
                .and_then(|v| dxf::outline(&text, segments).map(|p| (hpgl::from_older(p), v))),
            Some(e) if gerber::OUTLINE_EXTENSIONS.contains(&e) => limits
                .guard(&text)
                .map_err(|e| refusal(e, lang))
                .and_then(|v| {
                    if gerber::looks_like_outline(&name, &text) {
                        gerber::outline(&text, segments).map(|p| (hpgl::from_older(p), v))
                    } else {
                        Err("not the outline of a board".to_string())
                    }
                }),
            // a number the reader would drop moves every coordinate after it to another place: such a plot is not taken
            _ => hpgl::parse_limited(&text, segments, &limits)
                .and_then(|read| match hpgl::diagnose(&text).into_iter().next() {
                    Some(problem) => Err(problem),
                    None => Ok(read),
                })
                .map_err(|e| refusal(e, lang)),
        };
        match read {
            Ok((p, verdict)) => {
                // what looks wrong in the work is said as soon as it is loaded (a unit that is probably wrong, a work far from the corner)
                let looks_wrong = eh3d_drillpro::summary::load_warning(
                    p.paths.iter().flat_map(|q| {
                        q.points
                            .iter()
                            .map(|pt| (pt.0 as f64 * UNIT_MM, pt.1 as f64 * UNIT_MM))
                    }),
                    p.paths.len(),
                    self.settings.as_ref(),
                    &self.connection.tuning,
                    self.lang,
                );
                self.warning = eh3d_drillpro::summary::join_warnings(
                    eh3d_drillpro::summary::size_warning(verdict, self.lang),
                    looks_wrong,
                );
                self.plot = Some((path.to_path_buf(), p));
                self.error = None;
                return true;
            }
            Err(e) => self.error = Some(format!("{name}: {e}")),
        }
        false
    }

    /// What the unit of the plot and the scale of the machine file make of a unit of the plot, along X and Y. A drawing (DXF) and an outline
    /// (Gerber) say their own unit, so only the scale is theirs.
    fn plot_factor(&self) -> (f64, f64) {
        let Some(m) = self.settings.as_ref() else {
            return (1.0, 1.0);
        };
        let own_unit = self.plot.as_ref().is_some_and(|(path, _)| {
            path.extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .is_some_and(|e| {
                    e == dxf::EXTENSION || gerber::OUTLINE_EXTENSIONS.contains(&e.as_str())
                })
        });
        let unit = if own_unit { 1.0 } else { m.unit.mm() / UNIT_MM };
        (unit * m.scale.0, unit * m.scale.1)
    }

    /// The paths of the plot in their true size (see [`App::plot_factor`]); refused when the scale is not a size.
    fn sized_paths(&self, paths: &[hpgl::Polyline]) -> Result<Vec<hpgl::Polyline>, String> {
        let (kx, ky) = self.plot_factor();
        if !(kx.is_finite() && ky.is_finite() && kx > 0.0 && ky > 0.0) {
            return Err(tr(self.lang, Text::ErrScale).to_string());
        }
        if (kx, ky) == (1.0, 1.0) {
            return Ok(paths.to_vec());
        }
        Ok(paths
            .iter()
            .map(|p| hpgl::Polyline {
                pen: p.pen,
                points: p
                    .points
                    .iter()
                    .map(|&(x, y)| {
                        (
                            (f64::from(x) * kx).round() as i32,
                            (f64::from(y) * ky).round() as i32,
                        )
                    })
                    .collect(),
            })
            .collect())
    }

    /// Refuses a panel whose copies are closer than the cutter is wide: the cut round one board would go into the next one.
    fn check_panel(&self, paths: &[hpgl::Polyline]) -> Result<(), String> {
        let Some(panel) = self.job_options.panel else {
            return Ok(());
        };
        let cutter = paths
            .iter()
            .map(|p| (self.connection.tuning.cutter_of(p.pen), p.pen))
            .fold((0.0_f64, 0_u8), |a, b| if b.0 > a.0 { b } else { a });
        if cutter.0 <= 0.0 {
            return Ok(());
        }
        let size = |pick: fn(&(i32, i32)) -> i32| {
            let all = paths.iter().flat_map(|p| p.points.iter().map(pick));
            let (lo, hi) = all.fold((i32::MAX, i32::MIN), |a, v| (a.0.min(v), a.1.max(v)));
            f64::from(hi.saturating_sub(lo).max(0)) * UNIT_MM
        };
        let fits = |count: u32, pitch: f64, size: f64| {
            count <= 1 || pitch.abs() - size >= cutter.0 - 2.0 * UNIT_MM
        };
        if fits(panel.columns, panel.pitch_mm.0, size(|p| p.0))
            && fits(panel.rows, panel.pitch_mm.1, size(|p| p.1))
        {
            return Ok(());
        }
        Err(format!(
            "{} (T{}, {} mm)",
            tr(self.lang, Text::ErrCutterFits),
            cutter.1,
            cutter.0
        ))
    }

    /// The pens of the paths that the table does not give, which are cut with the cautious values, and the lines of the table that could not
    /// be read.
    fn tool_warnings(&self, paths: &[hpgl::Polyline]) -> Option<String> {
        let mut used: Vec<u8> = paths.iter().map(|p| p.pen).collect();
        used.sort_unstable();
        used.dedup();
        let missing: Vec<u8> = used
            .into_iter()
            .filter(|u| !self.tools.iter().any(|t| t.number == *u))
            .collect();
        if missing.is_empty() {
            return None;
        }
        let bad: Vec<(usize, String)> = self
            .tools_text
            .as_deref()
            .map(|t| tools::parse_report(t).1)
            .unwrap_or_default()
            .iter()
            .map(|b| (b.line, b.text.clone()))
            .collect();
        Some(eh3d_drillpro::job::tool_defaults_message(
            tr(self.lang, Text::ToolDefaults),
            &missing,
            &bad,
        ))
    }

    /// The plan of the loaded plot, made on paper with no machine and no connection: the same paths, tools and rack that a start would plan, the exact steps followed against the
    /// course of the machine file (none when the folder has no machine file) and the sanity checks, said in the language of the screen. The lines are always the same for the same files, so
    /// a program or a test can compare them with a stored copy. An error says why no plan could be made.
    pub fn plan_report(&self) -> Result<Vec<String>, String> {
        self.plan_report_checked().map(|(lines, _)| lines)
    }

    /// [`App::plan_report`], and whether the plan is the whole job: it stays inside the course of the machine and no path was left out.
    pub fn plan_report_checked(&self) -> Result<(Vec<String>, bool), String> {
        let (path, plot) = self.plot.as_ref().ok_or_else(|| {
            self.error
                .clone()
                .unwrap_or_else(|| "no plot is loaded".to_string())
        })?;
        let offset = self.settings.as_ref().map_or((0.0, 0.0), |m| m.offset_mm);
        let mut area_options = self.job_options.clone();
        if area_options.clip_mm.is_none() {
            area_options.clip_mm = self
                .settings
                .as_ref()
                .map(|m| m.clip_mm)
                .filter(|c| c.0 > 0.0 && c.1 > 0.0);
        }
        let sized = self.sized_paths(&plot.paths)?;
        self.check_panel(&sized)?;
        let cut = self.cutter_paths(&sized)?;
        let (paths, skipped) = crate::job::select_paths_with(&cut, &area_options, offset, |pen| {
            self.connection.tuning.cutter_of(pen)
        });
        let mut pens: Vec<u8> = paths.iter().map(|p| p.pen).collect();
        pens.sort_unstable();
        pens.dedup();
        let rack = eh3d_drillpro::job::job_rack_for_tools(
            self.settings.as_ref(),
            &pens,
            &self.job_options,
        )
        .map_err(|why| why.message(self.lang))?;
        crate::job::check_tools(&paths, &self.tools, &self.job_machine())
            .map_err(|pen| format!("{} (T{pen})", tr(self.lang, Text::ErrToolParams)))?;
        self.check_levelling_of(&paths)?;
        let (items, _marks) = plan_route_job_atc_marked(
            &paths,
            &self.tools,
            &self.job_machine(),
            self.job_options.table.as_ref(),
            rack.as_ref(),
        );
        let summary = eh3d_drillpro::summary::build(
            &items,
            &self.job_machine().geometry,
            self.settings.as_ref(),
            &self.connection.tuning,
            paths.iter().flat_map(|p| {
                p.points
                    .iter()
                    .map(|q| (q.0 as f64 * UNIT_MM, q.1 as f64 * UNIT_MM))
            }),
            paths.len(),
            pens.len(),
        );
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut out = vec![
            format!("file: {name}"),
            format!("paths: {}", paths.len()),
            format!("pens: {}", pens.len()),
            format!("steps: {}", items.len()),
            format!("left out: {skipped}"),
        ];
        out.extend(self.tool_warnings(&paths));
        out.extend(summary.lines(self.lang));
        Ok((out, skipped == 0 && summary.within_course()))
    }

    pub fn paths_loaded(&self) -> usize {
        self.plot.as_ref().map_or(0, |(_, p)| p.paths.len())
    }

    fn refresh_entries(&mut self) {
        let mut v = vec![Entry {
            name: "..".into(),
            dir: true,
        }];
        if let Ok(rd) = std::fs::read_dir(&self.dir) {
            let mut items: Vec<Entry> = rd
                .flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    let dir = e.path().is_dir();
                    let lower = name.to_ascii_lowercase();
                    (dir || loadable(&lower)).then_some(Entry { name, dir })
                })
                .collect();
            items.sort_by(|a, b| {
                b.dir
                    .cmp(&a.dir)
                    .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            v.extend(items);
        }
        self.entries = v;
        self.sel = 0;
    }

    fn menu_items(&self) -> [(Text, Mode); 7] {
        [
            (Text::MenuLoad, Mode::FileDialog),
            (Text::MenuPaths, Mode::Paths),
            (Text::MenuTools, Mode::Tools),
            (Text::MenuConfig, Mode::Config),
            (Text::MenuStart, Mode::Running),
            (Text::MenuLanguage, Mode::Language),
            (Text::MenuQuit, Mode::ConfirmQuit),
        ]
    }

    fn hotkey(&self, t: Text) -> char {
        tr(self.lang, t)
            .split('~')
            .nth(1)
            .and_then(|s| s.chars().next())
            .map_or('\0', |c| self.lang.hot_key(c))
    }

    pub fn menu_layout(&self) -> Vec<(usize, usize, Text)> {
        let mut x = 1;
        self.menu_items()
            .iter()
            .map(|(t, _)| {
                let w = str_width(tr(self.lang, *t)) + 2;
                let r = (x, w, *t);
                x += w;
                r
            })
            .collect()
    }

    fn open(&mut self, t: Text) {
        let target = self
            .menu_items()
            .into_iter()
            .find(|(k, _)| *k == t)
            .map(|(_, m)| m);
        match target {
            Some(Mode::FileDialog) => {
                self.refresh_entries();
                self.mode = Mode::FileDialog;
            }
            Some(Mode::Running) => self.start(),
            Some(Mode::Language) => {
                self.sel = self.lang as usize;
                self.mode = Mode::Language;
            }
            Some(m) => self.mode = m,
            None => {}
        }
    }

    /// A job that moves a machine has not ended yet: the screen stays with it, where Esc stops it, and no other job is started.
    fn machine_job_running(&self) -> bool {
        self.run
            .as_ref()
            .and_then(|r| r.real.as_ref())
            .is_some_and(|r| !r.finished())
    }

    fn start(&mut self) {
        if self.machine_job_running() {
            return;
        }
        self.warning = None;
        if self.paths_loaded() > 0 {
            self.error = None; // a refusal of an earlier start is not the answer to this one
        }
        if self.paths_loaded() == 0 {
            self.refresh_entries();
            self.mode = Mode::FileDialog;
            return;
        }
        if std::mem::take(&mut self.stale) {
            let name = self
                .plot
                .as_ref()
                .and_then(|(p, _)| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let still =
                eh3d_drillpro::texts::tr(self.lang, eh3d_drillpro::texts::Text::StillLoaded);
            self.error = Some(still.replace("{}", &name));
            return;
        }
        // without the machine file there is no table to keep the work in: a machine of this computer is not moved. The one inside the program
        // is not the file of this machine
        if (self.settings.is_none() || self.config_builtin)
            && self.connection.is_real()
            && self.connection.kind != eh3d_drillpro::protocol::connection::Kind::Server
        {
            self.error = Some(tr(self.lang, Text::NoConfigFile).to_string());
            return;
        }
        // a closing or a place of the tool changer that cannot be right is turned down here with the sentence the server would give, before anything is planned
        // or sent to the server or to the node
        if let Err(problem) = eh3d_drillpro::work_contract::check_rack_options(
            &self.job_options,
            eh3d_drillpro::work_contract::MAX_RACK_PLACES,
        ) {
            self.error = Some(problem.to_string());
            return;
        }
        // the pens of the plot that the table does not give are cut with the cautious defaults (0.1 mm deep, 1000 mm/min, 60000 rpm); the person is told which, and the
        // line that could not be read, if that is why
        if let Some((_, plot)) = &self.plot {
            self.warning = self.tool_warnings(&plot.paths);
        }
        // the height map is not sent to the server, which plans the job on a flat table: the cut would not be as deep as the screen shows
        if self.connection.kind == ConnectionKind::Server && self.job_options.table.is_some() {
            self.error = Some(tr(self.lang, Text::LevelServer).to_string());
            return;
        }
        let mut sim = Simulator::default();
        let all_paths = self
            .plot
            .as_ref()
            .map(|(_, p)| p.paths.clone())
            .unwrap_or_default();
        let offset = self.settings.as_ref().map_or((0.0, 0.0), |m| m.offset_mm);
        // with no area asked for, the table of the machine is the limit: nothing is sent outside it
        let mut area_options = self.job_options.clone();
        if area_options.clip_mm.is_none() {
            area_options.clip_mm = self
                .settings
                .as_ref()
                .map(|m| m.clip_mm)
                .filter(|c| c.0 > 0.0 && c.1 > 0.0);
        }
        let all_paths = match self.sized_paths(&all_paths).and_then(|sized| {
            self.check_panel(&sized)?;
            self.cutter_paths(&sized)
        }) {
            Ok(cut) => cut,
            Err(why) => {
                self.error = Some(why);
                return;
            }
        };
        let (plan, skipped) =
            crate::job::select_paths_with(&all_paths, &area_options, offset, |pen| {
                self.connection.tuning.cutter_of(pen)
            });
        // a board whose outside got no tab is loose once it is cut: it is said before the job starts
        if crate::job::loose_outlines(&all_paths, &area_options, |pen| {
            self.connection.tuning.cutter_of(pen)
        }) {
            self.warning = eh3d_drillpro::summary::join_warnings(
                self.warning.take(),
                Some(tr(self.lang, Text::NoTabs).to_string()),
            );
        }
        // a path that is not closed (a gap of one unit is enough) has no side: the cutter runs on the line and takes half its width from the part
        let open =
            crate::offset::uncompensated(&all_paths, |pen| self.connection.tuning.cutter_of(pen));
        if open > 0 {
            self.warning = eh3d_drillpro::summary::join_warnings(
                self.warning.take(),
                Some(format!("{}: {open}", tr(self.lang, Text::OpenNotOffset))),
            );
        }
        // the same plan goes to the machine and to the simulation: the demo shows what the machine would do
        let paths = plan.clone();
        // a machine with the tool changer: the pens wait in the rack and the head changes them itself
        let pens = {
            let mut p: Vec<u8> = paths.iter().map(|p| p.pen).collect();
            p.sort_unstable();
            p.dedup();
            p
        };
        let rack = match eh3d_drillpro::job::job_rack_for_tools(
            self.settings.as_ref(),
            &pens,
            &self.job_options,
        ) {
            Ok(rack) => rack,
            Err(why) => {
                self.error = Some(why.message(self.lang));
                return;
            }
        };
        if let Err(pen) = crate::job::check_tools(&paths, &self.tools, &self.job_machine()) {
            self.error = Some(format!("{} (T{pen})", tr(self.lang, Text::ErrToolParams)));
            return;
        }
        if let Err(why) = self.check_levelling_of(&paths) {
            self.error = Some(why);
            return;
        }
        let (items, marks) = plan_route_job_atc_marked(
            &paths,
            &self.tools,
            &self.job_machine(),
            self.job_options.table.as_ref(),
            rack.as_ref(),
        );
        let progress =
            Progress::new(&items, &marks).with_track(&items, &self.job_machine().geometry);
        let real = if self.connection.is_real() {
            let n = items.len();
            // the exact plan is followed on paper first: a plan that leaves the course is refused (when the tuning says so) and the person sees the
            // summary and accepts it before anything starts
            self.summary = None;
            let tuning = self.connection.tuning;
            let mut pens: Vec<u8> = paths.iter().map(|p| p.pen).collect();
            pens.sort_unstable();
            pens.dedup();
            let summary = eh3d_drillpro::summary::build(
                &items,
                &self.job_machine().geometry,
                self.settings.as_ref(),
                &tuning,
                paths.iter().flat_map(|p| {
                    p.points
                        .iter()
                        .map(|q| (q.0 as f64 * UNIT_MM, q.1 as f64 * UNIT_MM))
                }),
                paths.len(),
                pens.len(),
            );
            if let Some(why) = summary.refusal(&eh3d_drillpro::summary::limits(&tuning), self.lang)
            {
                self.summary_ok = false;
                self.error = Some(why);
                return;
            }
            if tuning.confirm_start && !self.summary_ok {
                let mut lines = summary.lines(self.lang);
                lines.extend(self.warning.clone());
                lines.extend(depth_lines(self.lang, &self.tools, &pens, self.board_mm));
                self.summary = Some(lines);
                self.mode = Mode::ConfirmStart;
                return;
            }
            self.summary_ok = false;
            Some(if self.connection.kind == ConnectionKind::Server {
                // the job goes to the EH3D server, which plans it again with the machine's constants and runs it on the machine's node
                let name = self
                    .plot
                    .as_ref()
                    .and_then(|(p, _)| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let request = server_route_request(&name, &self.tools, &paths, &self.job_options);
                // the server tells how many paths are done (`holes_done`, the word it uses for every job): the end of each path places the job here, so
                // that the paths counted as done are those the server cut, not a share of its items
                RealRun::start_on_server_checked(
                    self.connection.clone(),
                    request,
                    marks.clone(),
                    n,
                    eh3d_drillpro::server_link::Setup {
                        offset_mm: offset,
                        base_mm: self.job_machine().base_mm,
                        board_mm: Some(self.board_mm),
                        routing: true,
                    },
                )
            } else {
                let record = self.plot.as_ref().and_then(|(file, _)| {
                    eh3d_drillpro::runlog::Record::new(
                        &self.data_dir,
                        &self.connection.tuning,
                        eh3d_drillpro::runlog::Facts {
                            file,
                            offset_mm: offset,
                            board_mm: self.board_mm,
                            unit: "paths",
                            marks: &marks,
                            left_out: skipped,
                            items: items.len(),
                            estimate_s: progress.total_seconds(),
                        },
                    )
                });
                RealRun::start_job(
                    self.connection.clone(),
                    items.clone(),
                    marks.clone(),
                    record,
                )
            })
        } else {
            None
        };
        let connected = real.is_some() || connect(&mut sim).is_ok();
        self.run = Some(Run {
            done: 0,
            sim,
            connected,
            real,
            items,
            next: 0,
            progress,
            plan,
            skipped,
            waiting: None,
            item_clock: 0.0,
            pause_sounded: false,
            safe: marks,
            hold: Default::default(),
        });
        self.mode = Mode::Running;
    }

    /// The sound of the end of the job, when it ended by itself (not stopped, not failed) and the machine file asks for one.
    fn play_finish_sound(&self) {
        let Some(run) = &self.run else {
            return;
        };
        let done = match &run.real {
            Some(real) => matches!(real.state(), RunState::Done),
            None => run.next >= run.items.len(),
        };
        if done {
            eh3d_drillpro::protocol::sound::play(
                &self.connection.sound_finish,
                eh3d_drillpro::protocol::sound::Cue::Finished,
            );
        }
    }

    /// The simulated job goes on by `dt` seconds of machine time: an item of the plan is done when the time it takes on the machine has passed.
    pub fn tick_seconds(&mut self, mut dt: f64) -> bool {
        for _ in 0..20_000 {
            if self.mode != Mode::Running {
                return false;
            }
            let Some(run) = self.run.as_mut() else {
                return false;
            };
            if run.waiting.is_some() || run.hold.resting() || run.real.is_some() {
                return self.tick_n(1);
            }
            let Some(item) = run.items.get(run.next) else {
                return false;
            };
            let dur = eh3d_drillpro::progress::item_seconds(item);
            if run.item_clock + dt < dur {
                run.item_clock += dt;
                return true;
            }
            dt -= dur - run.item_clock;
            run.item_clock = 0.0;
            let more = self.tick_n(1);
            if !more || dt <= 0.0 {
                return more;
            }
        }
        true
    }

    /// Goes on with up to `n` items of the plan of the simulated job. Returns true while work remains.
    pub fn tick_n(&mut self, n: usize) -> bool {
        if self.mode != Mode::Running {
            return false;
        }
        let ask = self.job_options.ask_operator;
        let tool_sound = self.connection.sound_tool_change.clone();
        let stops_spindle = self.connection.tuning.pause_stops_spindle;
        let Some(run) = self.run.as_mut() else {
            return false;
        };
        if run.waiting.is_some() || (run.real.is_none() && run.hold.resting()) {
            return true;
        }
        if let Some(real) = &run.real {
            // the machine asks for a tool: the sound is played once for each dialog
            let asks = matches!(real.state(), RunState::WaitPause(Pause::ToolChange { .. }));
            if asks && !run.pause_sounded {
                eh3d_drillpro::protocol::sound::play(
                    &tool_sound,
                    eh3d_drillpro::protocol::sound::Cue::ToolChange,
                );
            }
            run.pause_sounded = asks;
            let (next, _) = real.progress();
            run.next = next;
            run.done = run.progress.units_done(next);
            return !real.finished();
        }
        for _ in 0..n {
            let Some(item) = run.items.get(run.next) else {
                return false;
            };
            match item {
                Item::Steps(_) | Item::Search(_) | Item::Seek(_) | Item::Latch(_) => {
                    eh3d_drillpro::progress::play(&mut run.sim, item);
                }
                // The operator's dialogs are asked for when the front end wants them and confirmed at once otherwise; there is
                // nothing to unstick, and the simulator has no spindle.
                Item::Pause(p) if ask => {
                    if matches!(p, Pause::ToolChange { .. }) {
                        eh3d_drillpro::protocol::sound::play(
                            &tool_sound,
                            eh3d_drillpro::protocol::sound::Cue::ToolChange,
                        );
                    }
                    run.waiting = Some(*p);
                    run.next += 1;
                    run.done = run.progress.units_done(run.next);
                    return true;
                }
                Item::Pause(_) | Item::Unstick(_) | Item::Spindle { .. } => {}
            }
            run.next += 1;
            run.done = run.progress.units_done(run.next);
            if run
                .hold
                .item_done(run.next - 1, &run.safe, run.items.len(), stops_spindle)
            {
                return true;
            }
        }
        run.next < run.items.len()
    }

    pub fn click(&mut self, col: usize, row: usize) {
        if let Some(changed) = &self.changed {
            if let Some(choice) = changed.click(col, row, self.lang) {
                self.choose_changed(choice);
            }
            return;
        }
        if self.asking.is_some() {
            return self.click_asking(col, row);
        }
        if row != 0 || self.machine_job_running() {
            return;
        }
        let hit = self
            .menu_layout()
            .into_iter()
            .find(|&(x, w, _)| col >= x && col < x + w)
            .map(|(_, _, t)| t);
        if let Some(t) = hit {
            self.open(t);
        }
    }

    /// Where the running job is with respect to a pause.
    pub fn hold(&self) -> Hold {
        self.run
            .as_ref()
            .map_or(Hold::Off, |r| hold::hold_of(r.real.as_ref(), &r.hold))
    }

    /// Asks the running job to pause at the end of the path it is on.
    pub fn pause_job(&mut self) {
        if let Some(r) = self.run.as_mut() {
            hold::pause(r.real.as_ref(), &mut r.hold);
        }
    }

    /// Takes back a pause that has not happened yet, or goes on from one that has.
    pub fn resume_job(&mut self) {
        if let Some(r) = self.run.as_mut() {
            hold::resume(r.real.as_ref(), &mut r.hold);
        }
    }

    pub fn handle(&mut self, input: Input) {
        if let Some(changed) = &mut self.changed {
            if let Some(choice) = changed.input(input) {
                self.choose_changed(choice);
            }
            return;
        }
        if self.asking.is_some() {
            // a signature is removed only by a clear yes: Enter and Esc leave the project as it is
            match input {
                Input::Char('y' | 'Y' | 's' | 'S' | 'j' | 'J' | 'o' | 'O') => {
                    self.answer_asking(true)
                }
                Input::Enter | Input::Esc | Input::Char(_) => self.answer_asking(false),
                _ => {}
            }
            return;
        }
        if let Input::Alt(c) = input {
            if self.machine_job_running() {
                return;
            }
            let c = self.lang.hot_key(c);
            let hit = self
                .menu_items()
                .into_iter()
                .find(|(t, _)| self.hotkey(*t) == c)
                .map(|(t, _)| t);
            if let Some(t) = hit {
                self.open(t);
            }
            return;
        }
        match self.mode.clone() {
            Mode::Main => {}
            Mode::FileDialog => self.key_file_dialog(input),
            Mode::Language => match input {
                Input::Up => self.sel = self.sel.saturating_sub(1),
                Input::Down => self.sel = (self.sel + 1).min(Lang::ALL.len() - 1),
                Input::Enter => {
                    self.lang = Lang::ALL[self.sel];
                    self.mode = Mode::Main;
                }
                Input::Esc => self.mode = Mode::Main,
                _ => {}
            },
            Mode::ConfirmQuit => match input {
                Input::Enter | Input::Char('y' | 'Y' | 's' | 'S' | 'j' | 'J' | 'o' | 'O') => {
                    self.quit = true
                }
                Input::Esc | Input::Char(_) => self.mode = Mode::Main,
                _ => {}
            },
            Mode::ConfirmStart => match input {
                Input::Enter => self.accept_summary(),
                Input::Esc => self.decline_summary(),
                _ => {}
            },
            Mode::Running => {
                if matches!(input, Input::Char('p' | 'P')) {
                    match self.hold() {
                        Hold::Off => self.pause_job(),
                        Hold::Asked => self.resume_job(),
                        _ => {}
                    }
                    return;
                }
                if let Some(r) = self.run.as_mut() {
                    if input == Input::Enter && r.real.is_none() && r.hold.resting() {
                        r.hold.confirm();
                        return;
                    }
                }
                let live = self.run.as_ref().and_then(|r| r.real.as_ref());
                match (live, input) {
                    // A job on the real machine: Enter answers a dialog, Esc stops it, and once it has ended Esc leaves.
                    (Some(real), Input::Enter) => real.confirm(),
                    (Some(real), Input::Esc) if !real.may_leave() => real.cancel(),
                    (_, Input::Esc) => {
                        self.mode = Mode::Main;
                        self.run = None;
                    }
                    _ => {}
                }
            }
            Mode::Paths | Mode::Tools | Mode::Config => {
                if matches!(input, Input::Esc | Input::Enter) {
                    self.mode = Mode::Main;
                }
            }
        }
    }

    fn key_file_dialog(&mut self, input: Input) {
        match input {
            Input::Up => self.sel = self.sel.saturating_sub(1),
            Input::Down => self.sel = (self.sel + 1).min(self.entries.len().saturating_sub(1)),
            Input::PageUp => self.sel = self.sel.saturating_sub(10),
            Input::PageDown => self.sel = (self.sel + 10).min(self.entries.len().saturating_sub(1)),
            Input::Esc => self.mode = Mode::Main,
            Input::Enter => {
                let Some(e) = self.entries.get(self.sel) else {
                    return;
                };
                if e.dir {
                    if e.name == ".." {
                        if let Some(p) = self.dir.parent() {
                            self.dir = p.to_path_buf();
                        }
                    } else {
                        self.dir = self.dir.join(&e.name);
                    }
                    self.refresh_entries();
                } else {
                    let path = self.dir.join(&e.name);
                    self.load_file(&path);
                    self.mode = if self.error.is_none() {
                        Mode::Paths
                    } else {
                        Mode::Main
                    };
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ rendering

    pub fn render(&self, s: &mut Screen) {
        *s = Screen::default();
        s.fill(0, 0, COLS, ROWS, ' ', BLUE, BLUE);
        s.fill(0, 0, COLS, 1, ' ', BLACK, MENU_BG);
        for (x, _, t) in self.menu_layout() {
            s.hot_text(x + 1, 0, tr(self.lang, t), BLACK, RED, MENU_BG);
        }
        s.text(2, 2, "ROUTEPRO", YELLOW, BLUE);
        s.text(2, 3, "Bungard CCD", LIGHT_CYAN, BLUE);
        let msg = match (&self.error, &self.plot) {
            (Some(e), _) => eh3d_drillpro::texts::failure_text(self.lang, e),
            (None, Some((p, _))) => format!("{}: {}", tr(self.lang, Text::LblFile), p.display()),
            (None, None) => tr(self.lang, Text::NoFile).to_string(),
        };
        s.text(2, 5, &msg, WHITE, BLUE);
        if let (Some(_), Some(said), None) = (&self.project, &self.warning, &self.error) {
            s.text(2, 6, said, YELLOW, BLUE);
        }
        if self.connection.is_real() {
            // A connection other than demo: the job moves the real machine. Say so, in red, with where it goes.
            let line = tr(self.lang, Text::RealMachine).replace("{}", &self.connection.describe());
            s.text(2, 7, &line, WHITE, RED);
            s.text(2, 8, tr(self.lang, Text::RealStop), LIGHT_RED, BLUE);
        } else {
            s.text(2, 7, tr(self.lang, Text::SimOnly), YELLOW, BLUE);
            s.text(2, 8, tr(self.lang, Text::Uncalibrated), LIGHT_RED, BLUE);
        }
        match self.mode {
            Mode::Main => {}
            Mode::FileDialog => self.render_files(s),
            Mode::Paths => self.render_paths(s),
            Mode::Tools => self.render_tools(s),
            Mode::Config => self.render_config(s),
            Mode::Language => self.render_languages(s),
            Mode::Running => self.render_run(s),
            Mode::ConfirmQuit => self.render_quit(s),
            Mode::ConfirmStart => self.render_summary(s),
        }
        self.render_prompt(s);
        s.fill(0, ROWS - 1, COLS, 1, ' ', BLACK, MENU_BG);
        s.text(1, ROWS - 1, tr(self.lang, Text::StatusMain), BLACK, MENU_BG);
    }

    fn render_files(&self, s: &mut Screen) {
        let (x, y, w, h) = (14, 3, 52, 19);
        s.window(
            x,
            y,
            w,
            h,
            tr(self.lang, Text::TitleSelectFile),
            BLACK,
            WIN_BG,
        );
        let dir = self.dir.display().to_string();
        let shown: String = dir
            .chars()
            .rev()
            .take(w - 6)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        s.text(x + 2, y + 1, &shown, BLUE, WIN_BG);
        let rows = h - 4;
        let top = self.sel.saturating_sub(rows - 1);
        for (i, e) in self.entries.iter().enumerate().skip(top).take(rows) {
            let label = if e.dir {
                format!("[{}]", e.name)
            } else {
                e.name.clone()
            };
            let (fg, bg) = if i == self.sel {
                (WHITE, BLACK)
            } else {
                (BLACK, WIN_BG)
            };
            s.fill(x + 2, y + 2 + i - top, w - 4, 1, ' ', fg, bg);
            s.text(x + 2, y + 2 + i - top, &label, fg, bg);
        }
    }

    fn render_paths(&self, s: &mut Screen) {
        let (x, y, w, h) = (4, 2, 72, 22);
        s.window(x, y, w, h, tr(self.lang, Text::TitlePaths), BLACK, WIN_BG);
        let Some((path, plot)) = &self.plot else {
            s.text(x + 2, y + 2, tr(self.lang, Text::NoFile), BLACK, WIN_BG);
            return;
        };
        let b = plot.bounds_mm();
        let (bw, bh) = b.map_or((0.0, 0.0), |b| (b.2 - b.0, b.3 - b.1));
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let info = [
            (Text::LblFile, name),
            (Text::LblPaths, plot.paths.len().to_string()),
            (Text::LblPens, plot.pens().len().to_string()),
            (Text::LblSize, format!("{bw:.1} x {bh:.1}")),
            (Text::LblCut, format!("{:.0}", plot.cut_length_mm())),
            (Text::LblIgnored, plot.ignored.to_string()),
        ];
        for (i, (k, v)) in info.iter().enumerate() {
            s.text(
                x + 2 + (i % 2) * 34,
                y + 1 + i / 2,
                &format!("{}: {v}", tr(self.lang, *k)),
                BLACK,
                WIN_BG,
            );
        }
        let (px, py, pw, ph) = (x + 2, y + 5, w - 4, h - 7);
        s.fill(px, py, pw, ph, ' ', WHITE, BLACK);
        let Some(b) = b else { return };
        let sx = if bw > 0.0 { (pw - 1) as f64 / bw } else { 1.0 };
        let sy = if bh > 0.0 { (ph - 1) as f64 / bh } else { 1.0 };
        let scale = sx.min(sy * 2.0);
        let pens = plot.pens();
        let cell = |p: (i32, i32)| {
            let cx = ((p.0 as f64 * UNIT_MM - b.0) * scale).round();
            let cy = ((p.1 as f64 * UNIT_MM - b.1) * scale / 2.0).round();
            (cx >= 0.0 && cy >= 0.0 && (cx as usize) < pw && (cy as usize) < ph)
                .then_some((cx as usize, cy as usize))
        };
        for poly in &plot.paths {
            let idx = pens.iter().position(|&p| p == poly.pen).unwrap_or(0);
            let col = [LIGHT_GREEN, LIGHT_CYAN, YELLOW, LIGHT_RED, WHITE][idx % 5];
            for w2 in poly.points.windows(2) {
                // Sample the segment so long lines stay connected on the coarse grid.
                let n = (((w2[1].0 - w2[0].0).abs().max((w2[1].1 - w2[0].1).abs()) as f64
                    * UNIT_MM
                    * scale) as usize)
                    .max(1)
                    * 2;
                for i in 0..=n {
                    let t = i as f64 / n as f64;
                    let p = (
                        (w2[0].0 as f64 + (w2[1].0 - w2[0].0) as f64 * t) as i32,
                        (w2[0].1 as f64 + (w2[1].1 - w2[0].1) as f64 * t) as i32,
                    );
                    if let Some((cx, cy)) = cell(p) {
                        s.put(px + cx, py + ph - 1 - cy, '·', col, BLACK);
                    }
                }
            }
        }
    }

    fn render_tools(&self, s: &mut Screen) {
        let (x, y, w, h) = (6, 3, 68, 19);
        s.window(x, y, w, h, tr(self.lang, Text::TitleTools), BLACK, WIN_BG);
        if !self.tools_found {
            s.text(x + 2, y + 2, tr(self.lang, Text::NoToolFile), RED, WIN_BG);
            return;
        }
        let cols = [
            (x + 2, Text::ColTool),
            (x + 10, Text::ColDepth),
            (x + 24, Text::ColPasses),
            (x + 34, Text::ColFeedXY),
            (x + 46, Text::ColFeedZ),
            (x + 58, Text::ColSpindle),
        ];
        for (cx, t) in cols {
            s.text(cx, y + 1, tr(self.lang, t), BLUE, WIN_BG);
        }
        for (i, t) in self.tools.iter().take(h - 4).enumerate() {
            let r = y + 2 + i;
            s.text(x + 2, r, &format!("{:02}", t.number), BLACK, WIN_BG);
            s.text(x + 10, r, &format!("{:.1}", t.depth_mm), BLACK, WIN_BG);
            s.text(x + 24, r, &t.iterations.to_string(), BLACK, WIN_BG);
            s.text(x + 34, r, &t.feed_xy_mm_min.to_string(), BLACK, WIN_BG);
            s.text(x + 46, r, &t.feed_z_mm_min.to_string(), BLACK, WIN_BG);
            s.text(x + 58, r, &t.spindle_rpm.to_string(), BLACK, WIN_BG);
        }
    }

    fn render_config(&self, s: &mut Screen) {
        let (x, y, w, h) = (10, 5, 60, 12);
        s.window(x, y, w, h, tr(self.lang, Text::TitleConfig), BLACK, WIN_BG);
        s.text(
            x + 2,
            y + 9,
            &format!(
                "{}: {}",
                tr(self.lang, Text::LblLink),
                self.connection.describe()
            ),
            BLACK,
            WIN_BG,
        );
        let Some(c) = &self.config else {
            s.text(x + 2, y + 2, tr(self.lang, Text::NoConfigFile), RED, WIN_BG);
            return;
        };
        let rows = [
            ("Serial", c.serial_number.as_str()),
            ("Version", c.version.as_str()),
            (tr(self.lang, Text::Directory), c.directory.as_str()),
            ("Ext.", c.default_extension.as_str()),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            s.text(x + 2, y + 2 + i, &format!("{k}: {v}"), BLACK, WIN_BG);
        }
    }

    fn render_languages(&self, s: &mut Screen) {
        let names: Vec<&str> = Lang::ALL.iter().map(|l| l.native_name()).collect();
        let w = names
            .iter()
            .map(|n| str_width(n))
            .max()
            .unwrap_or(10)
            .max(str_width(tr(self.lang, Text::TitleLanguage)))
            + 6;
        // a long list shows the rows around the selection
        let shown = names.len().min(ROWS - 8);
        let first = self.sel.saturating_sub(shown - 1).min(names.len() - shown);
        let first = if self.sel < first + shown {
            first
        } else {
            self.sel + 1 - shown
        };
        let h = shown + 4;
        let (x, y) = ((COLS - w) / 2, (ROWS - h) / 2);
        s.window(
            x,
            y,
            w,
            h,
            tr(self.lang, Text::TitleLanguage),
            BLACK,
            WIN_BG,
        );
        for (row, (i, n)) in names.iter().enumerate().skip(first).take(shown).enumerate() {
            let (fg, bg) = if i == self.sel {
                (WHITE, BLACK)
            } else {
                (BLACK, WIN_BG)
            };
            s.fill(x + 2, y + 2 + row, w - 4, 1, ' ', fg, bg);
            s.text(x + 3, y + 2 + row, n, fg, bg);
        }
    }

    fn render_run(&self, s: &mut Screen) {
        // a job on the server has more lines: the excesses of the spindle it cut, what the node of the head says, the chaining it did not do and the
        // warnings of the server about the request
        let h = if self.connection.kind == ConnectionKind::Server {
            14 + eh3d_drillpro::work_contract::WARNING_ROWS
        } else {
            11
        };
        let (x, y, w) = (12, 6, 56);
        s.window(x, y, w, h, tr(self.lang, Text::TitleRouting), BLACK, WIN_BG);
        let Some(r) = &self.run else {
            return;
        };
        let total = r.plan.len();
        // the share of the job done and the time left follow the time the items take on the machine, not the count of paths
        let (fraction, left) = r.time_progress();
        let real = r.real.as_ref().map(|x| x.state());
        let status = match &real {
            Some(RunState::Connecting) => tr(self.lang, Text::Connecting).to_string(),
            Some(RunState::Running) => tr(self.lang, Text::Routing).to_string(),
            Some(RunState::WaitPause(Pause::ToolChange { tool })) => {
                tr(self.lang, Text::WaitToolChange).replace("{}", &tool.to_string())
            }
            Some(RunState::WaitPause(Pause::SpindleStart)) => {
                tr(self.lang, Text::WaitSpindle).to_string()
            }
            Some(RunState::Paused { .. } | RunState::SpindleRestarted) => String::new(),
            Some(RunState::Done) => tr(self.lang, Text::Done).to_string(),
            Some(RunState::Cancelled) => tr(self.lang, Text::Stopped).to_string(),
            Some(RunState::Failed(_)) => tr(self.lang, Text::LinkFailed).to_string(),
            None if !r.connected => tr(self.lang, Text::Connecting).to_string(),
            None if r.next < r.items.len() => tr(self.lang, Text::Routing).to_string(),
            None => tr(self.lang, Text::Done).to_string(),
        };
        // a pause says so instead, except on a server job, which cannot be paused and says nothing unless asked
        let hold = self.hold();
        let status = match hold::status_text(self.lang, hold) {
            Some(line) if hold != Hold::Impossible => line.to_string(),
            _ => status,
        };
        let silent = r.real.as_ref().and_then(|x| x.link_line(self.lang));
        let status = silent.map_or(status, str::to_string);
        let attention = matches!(
            real,
            Some(RunState::WaitPause(_)) | Some(RunState::Failed(_))
        ) || matches!(hold, Hold::Paused { .. } | Hold::SpindleRestarted)
            || silent.is_some();
        s.text(
            x + 2,
            y + 2,
            &status,
            if attention { RED } else { BLACK },
            WIN_BG,
        );
        if let Some(RunState::Failed(why)) = &real {
            let shown: String = eh3d_drillpro::texts::failure_text(self.lang, why)
                .chars()
                .take(w - 4)
                .collect();
            s.text(x + 2, y + 3, &shown, RED, WIN_BG);
        }
        s.text(
            x + 2,
            y + 4,
            &format!(
                "{}: {} / {} ({} %)",
                tr(self.lang, Text::LblProgress),
                r.done,
                total,
                (fraction * 100.0).floor() as u32
            ),
            BLACK,
            WIN_BG,
        );
        let bar = w - 6;
        let filled = (bar as f64 * fraction).round() as usize;
        s.fill(x + 3, y + 5, bar, 1, '░', DARK_GRAY, WIN_BG);
        s.fill(x + 3, y + 5, filled.min(bar), 1, '█', BLUE, WIN_BG);
        if left > 0.0 {
            s.text(
                x + 2,
                y + 6,
                &format!(
                    "{}: {}",
                    tr(self.lang, Text::LblLeft),
                    eh3d_summary::summary::clock(left)
                ),
                BLACK,
                WIN_BG,
            );
        }
        if let Some(real) = &r.real {
            let (next, _) = real.progress();
            s.text(
                x + 2,
                y + 7,
                &format!(
                    "{}: {} / {}",
                    tr(self.lang, Text::LblItems),
                    next,
                    r.items.len()
                ),
                BLACK,
                WIN_BG,
            );
            s.text(
                x + 2,
                y + 8,
                &format!(
                    "{}: {}",
                    tr(self.lang, Text::LblLink),
                    self.connection.describe()
                ),
                BLACK,
                WIN_BG,
            );
            if !real.finished() {
                s.text(
                    x + 2,
                    y + 9,
                    tr(self.lang, Text::KeyStop),
                    DARK_GRAY,
                    WIN_BG,
                );
            }
            let notes = real.server_notes();
            if let Some(line) = notes.spindle_line() {
                let text = format!("{} {line}", tr(self.lang, Text::SpindleLimit));
                let shown: String = text.chars().take(w - 4).collect();
                s.text(x + 2, y + 10, &shown, RED, WIN_BG);
            }
            if let Some(line) = notes.head_line() {
                let text = format!("{}: {line}", tr(self.lang, Text::ColSpindle));
                s.text(x + 2, y + 11, &text, BLACK, WIN_BG);
            }
            if notes.chain_dropped {
                let text: String = tr(self.lang, Text::ChainDropped)
                    .chars()
                    .take(w - 4)
                    .collect();
                s.text(x + 2, y + 12, &text, RED, WIN_BG);
            }
            for (row, line) in eh3d_drillpro::work_contract::warning_lines(
                &notes.warnings,
                self.lang,
                w - 4,
                eh3d_drillpro::work_contract::WARNING_ROWS,
            )
            .iter()
            .enumerate()
            {
                s.text(x + 2, y + 13 + row, line, RED, WIN_BG);
            }
        } else {
            s.text(
                x + 2,
                y + 7,
                &format!(
                    "{}: {:.1}",
                    tr(self.lang, Text::LblTime),
                    r.sim.elapsed_us as f64 / 1e6
                ),
                BLACK,
                WIN_BG,
            );
            s.text(
                x + 2,
                y + 8,
                &format!("{} B", r.sim.sent.len()),
                BLACK,
                WIN_BG,
            );
        }
    }

    /// The person accepted the summary: the job starts.
    fn accept_summary(&mut self) {
        self.summary_ok = true;
        self.summary = None;
        self.mode = Mode::Main;
        self.start();
    }

    /// The person did not accept the summary: nothing starts.
    fn decline_summary(&mut self) {
        self.summary_ok = false;
        self.summary = None;
        self.mode = Mode::Main;
    }

    fn render_summary(&self, s: &mut Screen) {
        use eh3d_drillpro::texts::{tr as words, Text as Words};
        let Some(lines) = &self.summary else {
            return;
        };
        let buttons = format!(
            "[ {} ]   [ {} ]",
            words(self.lang, Words::BtnStartJob),
            words(self.lang, Words::BtnCancel)
        );
        let w = (lines.iter().map(|l| str_width(l)).max().unwrap_or(0) + 4)
            .max(str_width(&buttons) + 4)
            .min(COLS - 2);
        let h = lines.len() + 5;
        let (x, y) = ((COLS - w) / 2, 3);
        s.window(x, y, w, h, words(self.lang, Words::SumTitle), WHITE, BLUE);
        for (i, l) in lines.iter().skip(1).enumerate() {
            s.text(x + 2, y + 1 + i, l, WHITE, BLUE);
        }
        s.text_centered(y + h - 2, x, w, &buttons, YELLOW, BLUE);
    }

    fn render_quit(&self, s: &mut Screen) {
        let q = tr(self.lang, Text::QuitAsk);
        let w = str_width(q) + 8;
        let (x, y, h) = ((COLS - w) / 2, 10, 6);
        s.window(x, y, w, h, tr(self.lang, Text::TitleQuit), WHITE, RED);
        s.text_centered(y + 2, x, w, q, WHITE, RED);
        let buttons = format!(
            "[ {} ]   [ {} ]",
            tr(self.lang, Text::BtnYes),
            tr(self.lang, Text::BtnNo)
        );
        s.text_centered(y + 4, x, w, &buttons, YELLOW, RED);
    }
}

impl TextApp for App {
    fn save_project(&mut self) {
        if matches!(self.mode, Mode::Main | Mode::Paths)
            && self.asking.is_none()
            && self.changed.is_none()
        {
            self.ask_keep_plan();
        }
    }
    fn handle(&mut self, input: Input) {
        App::handle(self, input)
    }
    fn click(&mut self, col: usize, row: usize) {
        App::click(self, col, row)
    }
    fn tick(&mut self) -> bool {
        self.tick_n(1)
    }
    fn render(&self, screen: &mut Screen) {
        App::render(self, screen)
    }
    fn lang(&self) -> Lang {
        self.lang
    }
    fn wants_quit(&self) -> bool {
        self.quit
    }
}

/// The classic screens of the original program over this engine.
impl eh3d_drillpro::classic::engine::ClassicEngine for App {
    fn kind(&self) -> eh3d_drillpro::classic::engine::Kind {
        eh3d_drillpro::classic::engine::Kind::Route
    }

    fn head_mm(&self) -> Option<(f64, f64, f64)> {
        let run = self.run.as_ref()?;
        let into = if run.real.is_some() {
            0.0
        } else {
            run.item_clock
        };
        run.progress.head_mm(run.next, into)
    }

    fn depth_below_surface_mm(&self) -> Option<f64> {
        let z = eh3d_drillpro::classic::engine::ClassicEngine::head_mm(self)?.2;
        let m = self.job_machine();
        Some(z - (m.max_depth_mm - m.base_mm - m.board_mm))
    }

    fn jog(&mut self, dx: i32, dy: i32, dz: i32) {
        const MIL_MM: f64 = 0.0254;
        if let Some(t) = &self.teach {
            t.jog(dx as f64 * MIL_MM, dy as f64 * MIL_MM, dz as f64 * MIL_MM);
        }
    }

    fn teach_begin(&mut self) {
        self.teach_begin_at((0.0, 0.0));
    }

    fn jog_now(&mut self, dx: i32, dy: i32, dz: i32) -> bool {
        const MIL_MM: f64 = 0.0254;
        self.teach
            .as_ref()
            .is_none_or(|t| t.try_jog(dx as f64 * MIL_MM, dy as f64 * MIL_MM, dz as f64 * MIL_MM))
    }

    fn teach_stop(&mut self) -> bool {
        self.teach.as_ref().is_some_and(|t| t.stop())
    }

    fn link_line(&self) -> Option<&'static str> {
        let real = self.run.as_ref()?.real.as_ref()?;
        real.link_line(self.lang)
    }

    fn stopping(&self) -> bool {
        self.run
            .as_ref()
            .and_then(|r| r.real.as_ref())
            .is_some_and(|r| r.on_server() && !r.finished())
    }

    fn teach_begin_at(&mut self, at_mm: (f64, f64)) {
        let link = self.teach_link.take();
        self.teach = (self.connection.is_real() || link.is_some()).then(|| {
            // the head of the hand session stays on the table of the machine file (the largest table when there is none)
            let reach = self
                .settings
                .as_ref()
                .map_or(eh3d_drillpro::runner::TEACH_DEFAULT_REACH_MM, |m| m.clip_mm);
            eh3d_drillpro::runner::TeachSession::start_with_link(
                link,
                self.connection.clone(),
                self.job_machine(),
                reach,
                at_mm,
            )
        });
    }

    fn teach_end(&mut self) {
        if let Some(t) = &self.teach {
            t.end();
        }
    }

    fn teach_state(&self) -> Option<eh3d_drillpro::runner::TeachState> {
        self.teach.as_ref().map(|t| t.state())
    }

    fn set_connection(&mut self, connection: ConnectionConfig) {
        App::set_connection(self, connection);
    }

    fn connection(&self) -> ConnectionConfig {
        self.connection.clone()
    }

    fn set_error(&mut self, message: String) {
        App::set_error(self, message);
    }

    fn about(&self) -> eh3d_drillpro::classic::engine::About {
        eh3d_drillpro::classic::engine::About {
            name: "EH3D-ROUTEPRO",
            version: env!("CARGO_PKG_VERSION"),
            repository: env!("CARGO_PKG_REPOSITORY"),
        }
    }

    fn config_mut(&mut self) -> Option<&mut Config> {
        self.config.as_mut()
    }

    fn settings_changed(&mut self) {
        self.geometry = eh3d_drillpro::job::geometry_from(self.settings.as_ref());
    }

    fn data_dir(&self) -> PathBuf {
        self.data_dir.clone()
    }

    fn save_config(&mut self) -> Result<PathBuf, String> {
        let (Some(text), Some(settings), Some(cfg)) = (
            self.config_text.as_deref(),
            self.settings.as_ref(),
            self.config.as_ref(),
        ) else {
            return Err("no configuration file".into());
        };
        let out = config::rewrite(text, settings, &cfg.directory, &cfg.default_extension, true);
        let path = self.data_dir.join("ROUTEPRO.RCF");
        config::write_with_backup(&path, &out)?;
        self.config = config::parse(&out);
        self.config_text = Some(out);
        self.config_builtin = false;
        Ok(path)
    }

    fn reload_config(&mut self) -> Result<(), String> {
        let path = self.data_dir.join("ROUTEPRO.RCF");
        self.load_config_from(&path)
    }

    fn load_config_from(&mut self, path: &std::path::Path) -> Result<(), String> {
        let text = config::bytes_to_text(&std::fs::read(path).map_err(|e| e.to_string())?);
        let cfg =
            config::parse(&text).ok_or("the configuration file is not in the expected layout")?;
        self.settings = cfg.route_settings();
        // the thickness of the file that was loaded is the one the job is cut with, as the screen shows it
        if let Some(m) = &self.settings {
            self.board_mm = m.board_mm;
        }
        self.config = Some(cfg);
        self.config_text = Some(text);
        self.config_builtin = false;
        self.settings_changed();
        Ok(())
    }

    fn apply_tool_rows(&mut self, rows: &[eh3d_drillpro::classic::engine::ToolRow]) {
        for row in rows {
            let (Some(n), [depth, iter, fxy, fz, rpm]) = (row.name, row.cells.as_slice()) else {
                continue;
            };
            let parsed = (
                depth.trim().parse::<f64>(),
                iter.trim().parse::<u32>(),
                fxy.trim().parse::<u32>(),
                fz.trim().parse::<u32>(),
                rpm.trim().parse::<u32>(),
            );
            let (
                Ok(depth_mm),
                Ok(iterations),
                Ok(feed_xy_mm_min),
                Ok(feed_z_mm_min),
                Ok(spindle_rpm),
            ) = parsed
            else {
                // the tool keeps the values it had: the person is told which row was not taken
                self.error = Some(format!("{}: T{n}", tr(self.lang, Text::ErrToolRow)));
                continue;
            };
            let tool = Tool {
                number: n,
                depth_mm,
                iterations,
                feed_xy_mm_min,
                feed_z_mm_min,
                spindle_rpm,
            };
            match self.tools.iter_mut().find(|t| t.number == n) {
                Some(t) => *t = tool,
                None => self.tools.push(tool),
            }
        }
    }

    fn save_tools(&mut self) -> Result<PathBuf, String> {
        let original = self.tools_text.clone().unwrap_or_default();
        let out = tools::rewrite(&original, &self.tools);
        let path = self.data_dir.join("ROUTEPRO.RTD");
        config::write_with_backup(&path, &out)?;
        self.tools_text = Some(out);
        self.tools_found = true;
        Ok(path)
    }

    fn reload_tools(&mut self) -> Result<(), String> {
        let path = self.data_dir.join("ROUTEPRO.RTD");
        self.load_tools_from(&path)
    }

    fn load_tools_from(&mut self, path: &std::path::Path) -> Result<(), String> {
        let text = config::bytes_to_text(&std::fs::read(path).map_err(|e| e.to_string())?);
        self.tools = tools::parse(&text);
        self.tools_text = Some(text);
        self.tools_found = true;
        Ok(())
    }

    fn lang(&self) -> Lang {
        self.lang
    }

    fn set_lang(&mut self, lang: Lang) {
        self.lang = lang;
    }

    fn settings(&self) -> Option<&config::MachineSettings> {
        self.settings.as_ref()
    }

    fn settings_mut(&mut self) -> Option<&mut config::MachineSettings> {
        self.settings.as_mut()
    }

    fn config(&self) -> Option<&Config> {
        self.config.as_ref()
    }

    fn set_board(&mut self, mm: f64) {
        self.board_mm = mm;
    }

    fn load(&mut self, path: &Path) {
        self.load_file(path);
    }

    fn save_to_project(&mut self) {
        self.keep_plan();
    }

    fn project_question(&mut self) -> Vec<String> {
        self.signature_question()
    }

    fn project_prompt_open(&self) -> bool {
        self.is_asking() || self.changed().is_some()
    }

    fn project_prompt_input(&mut self, input: Input) {
        App::handle(self, input);
    }

    fn project_prompt_click(&mut self, col: usize, row: usize) {
        App::click(self, col, row);
    }

    fn render_project_prompt(&self, screen: &mut Screen) {
        self.render_prompt(screen);
    }

    fn file_loaded(&self) -> bool {
        self.plot.is_some()
    }

    fn file_name(&self) -> Option<String> {
        self.plot
            .as_ref()
            .and_then(|(p, _)| p.file_name())
            .map(|n| n.to_string_lossy().to_ascii_uppercase())
    }

    fn vectors(&self) -> usize {
        self.paths_loaded()
    }

    fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let (kx, ky) = self.plot_factor();
        self.plot
            .as_ref()
            .and_then(|(_, p)| p.bounds_mm())
            .map(|b| (b.0 * kx, b.1 * ky, b.2 * kx, b.3 * ky))
    }

    fn planned(&self) -> usize {
        self.run.as_ref().map_or(0, |r| r.plan.len())
    }

    fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }

    fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    fn dir(&self) -> PathBuf {
        self.dir.clone()
    }

    fn set_dir(&mut self, dir: PathBuf) {
        self.dir = dir;
    }

    fn extra_patterns(&self) -> Vec<&'static str> {
        vec!["*.DXF", "*.GKO"]
    }

    fn pattern(&self) -> &'static str {
        "*.PLT"
    }

    fn entries(&mut self) -> Vec<(String, bool)> {
        self.refresh_entries();
        eh3d_drillpro::classic::engine::dos_order(
            self.entries
                .iter()
                .filter(|e| !e.name.starts_with('.') || e.name == "..")
                .map(|e| (e.name.clone(), e.dir))
                .collect(),
        )
    }

    fn tool_rows(&self) -> Vec<eh3d_drillpro::classic::engine::ToolRow> {
        use eh3d_drillpro::classic::engine::ToolRow;
        let pens: Vec<u8> = self
            .plot
            .as_ref()
            .map(|(_, p)| p.pens())
            .unwrap_or_default();
        (0..15)
            .map(|i| {
                let name = pens.get(i).copied();
                let tool = name.and_then(|n| self.tools.iter().find(|t| t.number == n));
                // a pen the table does not give shows the values it will be cut with
                let shown = tool.cloned().or_else(|| name.map(crate::job::default_tool));
                let (depth, iter, fxy, fz, rpm) = shown.map_or((0.0, 1, 50, 50, 30000), |t| {
                    (
                        t.depth_mm,
                        t.iterations,
                        t.feed_xy_mm_min,
                        t.feed_z_mm_min,
                        t.spindle_rpm,
                    )
                });
                ToolRow {
                    name,
                    cells: vec![
                        format!("{depth:05.2}"),
                        format!("{iter:02}"),
                        format!("{fxy:04}"),
                        format!("{fz:04}"),
                        format!("{rpm:05}"),
                    ],
                    first_vector: name
                        .and_then(|n| {
                            self.plot
                                .as_ref()
                                .and_then(|(_, p)| p.paths.iter().position(|q| q.pen == n))
                        })
                        .map_or(0, |p| p + 1),
                    in_table: tool.is_some(),
                }
            })
            .collect()
    }

    fn set_job_options(&mut self, options: eh3d_drillpro::job::JobOptions) {
        self.job_options = options;
    }

    fn job_view(&self) -> Option<eh3d_drillpro::classic::engine::JobView> {
        let run = self.run.as_ref()?;
        let offset = self.settings.as_ref().map_or((0.0, 0.0), |m| m.offset_mm);
        let at = run.done.min(run.plan.len().saturating_sub(1));
        let path = run.plan.get(at)?;
        let tool = self.tools.iter().find(|t| t.number == path.pen);
        let first = path.points.first().copied().unwrap_or((0, 0));
        let used: f64 = run
            .plan
            .iter()
            .take(run.done)
            .map(|p| {
                self.tools
                    .iter()
                    .find(|t| t.number == p.pen)
                    .map_or(0.0, |t| t.depth_mm)
            })
            .sum();
        // the length of the cuts the pen makes from here on
        let mut run_mm = 0.0;
        for p in run.plan[at..].iter().take_while(|p| p.pen == path.pen) {
            for w in p.points.windows(2) {
                let (dx, dy) = (
                    f64::from(w[1].0 - w[0].0) * hpgl::UNIT_MM,
                    f64::from(w[1].1 - w[0].1) * hpgl::UNIT_MM,
                );
                run_mm += (dx * dx + dy * dy).sqrt();
            }
        }
        Some(eh3d_drillpro::classic::engine::JobView {
            percent: (run.done * 100 / run.plan.len().max(1)).min(100) as u8,
            tool: Some(path.pen),
            stroke_mm: tool.map_or(0.0, |t| t.depth_mm),
            x_mm: f64::from(first.0) * hpgl::UNIT_MM + offset.0,
            y_mm: f64::from(first.1) * hpgl::UNIT_MM + offset.1,
            z_feed: tool.map_or(50, |t| t.feed_z_mm_min),
            rpm: tool.map_or(30000, |t| t.spindle_rpm),
            done: run.done,
            used_mm: used,
            skipped: run.skipped,
            run_mm,
        })
    }

    fn outcome(&self) -> eh3d_drillpro::classic::engine::Outcome {
        eh3d_drillpro::classic::engine::outcome_of(self.run.as_ref().and_then(|r| r.real.as_ref()))
    }

    fn question(&self) -> Option<eh3d_drillpro::classic::engine::Question> {
        use eh3d_drillpro::classic::engine::Question;
        use eh3d_drillpro::protocol::job::Pause;
        let run = self.run.as_ref()?;
        if hold::hold_of(run.real.as_ref(), &run.hold) == Hold::SpindleRestarted {
            return Some(Question::SpindleRestarted);
        }
        let pause = match run.real.as_ref().map(|r| r.state()) {
            Some(RunState::WaitPause(p)) => Some(p),
            Some(_) => None,
            None => run.waiting,
        }?;
        Some(match pause {
            Pause::ToolChange { tool } => Question::ToolChange(tool),
            Pause::SpindleStart => Question::SpindleStart,
        })
    }

    fn answer(&mut self, ok: bool) {
        let Some(run) = self.run.as_mut() else {
            return;
        };
        if let Some(real) = &run.real {
            if ok {
                real.confirm();
            } else {
                real.cancel();
            }
            return;
        }
        if ok {
            if run.hold.resting() {
                run.hold.confirm();
            } else {
                run.waiting = None;
            }
        } else {
            self.run = None;
            self.mode = Mode::Main;
        }
    }

    fn start(&mut self) {
        App::start(self);
    }

    fn pending_summary(&self) -> Option<&[String]> {
        self.summary.as_deref()
    }

    fn hold(&self) -> Hold {
        App::hold(self)
    }

    fn pause_job(&mut self) {
        App::pause_job(self);
    }

    fn resume_job(&mut self) {
        App::resume_job(self);
    }

    fn is_real_job(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.real.is_some())
    }

    fn accept_summary(&mut self) {
        App::accept_summary(self);
    }

    fn decline_summary(&mut self) {
        App::decline_summary(self);
    }

    fn started(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.done > 0)
    }

    fn done(&self) -> usize {
        self.run.as_ref().map_or(0, |r| r.done)
    }

    fn tick(&mut self, n: usize) -> bool {
        let was = self.mode == Mode::Running;
        let more = self.tick_n(n);
        if !more {
            if was {
                self.play_finish_sound();
            }
            self.mode = Mode::Main;
        }
        more
    }

    fn tick_for(&mut self, seconds: f64) -> bool {
        let was = self.mode == Mode::Running;
        let more = self.tick_seconds(seconds);
        if !more {
            if was {
                self.play_finish_sound();
            }
            self.mode = Mode::Main;
        }
        more
    }

    fn stop(&mut self) {
        // a job on the server goes on when its screen is left: it is told to stop and followed until it has, or until the server does not answer
        if let Some(real) = self.run.as_ref().and_then(|r| r.real.as_ref()) {
            if real.on_server() && !real.may_leave() {
                real.cancel();
                return;
            }
        }
        self.run = None;
        self.mode = Mode::Main;
    }
}

/// The job as the server's interface takes it. The paths are those the program chose (the pens that are switched off and the paths already done are
/// left out of them); the switched-off pens go along too (`options.skip_tools`), so the server leaves them out by itself and shows them in the view of the job.
/// When the job is one of a chain on the tool changer (`options.rack_*`) the request carries it as a versioned `rack` field; without chaining it is the
/// request of the first version.
pub fn server_route_request(
    name: &str,
    tools: &[Tool],
    paths: &[hpgl::Polyline],
    options: &eh3d_drillpro::job::JobOptions,
) -> serde_json::Value {
    let request = serde_json::json!({
        "kind": "route",
        "name": name,
        "tools": tools.iter().map(|t| serde_json::json!({
            "number": t.number,
            "depth_mm": t.depth_mm,
            "iterations": t.iterations,
            "feed_xy_mm_min": t.feed_xy_mm_min,
            "feed_z_mm_min": t.feed_z_mm_min,
            "spindle_rpm": t.spindle_rpm,
        })).collect::<Vec<_>>(),
        "paths": paths.iter().map(|p| serde_json::json!({
            "pen": p.pen,
            "points_mm": p.points.iter()
                .map(|&(x, y)| [f64::from(x) * crate::hpgl::UNIT_MM, f64::from(y) * crate::hpgl::UNIT_MM])
                .collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "skip_tools": options.skip_tools,
    });
    eh3d_drillpro::server_link::with_chain(request, options)
}

/// What the confirmation of a real machine says about the depth: every pen of the job with the depth it will be cut with, and the board thickness those
/// depths are measured with (a board thicker than that is cut deeper by the difference).
fn depth_lines(lang: Lang, tools: &[Tool], pens: &[u8], board_mm: f64) -> Vec<String> {
    use eh3d_drillpro::classic::texts::{ctr, CText};
    let mut lines: Vec<String> = pens
        .chunks(4)
        .map(|four| {
            let each: Vec<String> = four
                .iter()
                .map(|&pen| format!("T{pen} {:.2}", crate::job::tool_for(tools, pen).depth_mm))
                .collect();
            format!("{}: {}", tr(lang, Text::ColDepth), each.join("  "))
        })
        .collect();
    // the label of the window carries the letter that opens it ("Boar~d~", "... (~D~)"): only the word is said
    let board = ctr(lang, CText::LblBoard).replace('~', "");
    let board = board.split('(').next().unwrap_or_default();
    lines.push(format!("{board}: {board_mm:.2} mm"));
    lines
}

/// Whether the browser lists a file (its name in lower case): a plot, a project, a drawing or a board outline, as [`App::load_file`] takes them.
fn loadable(lower: &str) -> bool {
    lower.rsplit_once('.').is_some_and(|(_, e)| {
        e == "plt" || e == "eh3d" || e == dxf::EXTENSION || gerber::OUTLINE_EXTENSIONS.contains(&e)
    })
}

#[cfg(test)]
mod depth_line_tests {
    use super::*;

    #[test]
    fn the_confirmation_says_the_depth_of_every_pen_and_the_board() {
        let tools = vec![Tool {
            number: 1,
            depth_mm: 1.8,
            iterations: 2,
            feed_xy_mm_min: 800,
            feed_z_mm_min: 300,
            spindle_rpm: 60000,
        }];
        // pen 5 is not in the table: the cautious depth it would be cut with is what is said
        let lines = depth_lines(Lang::En, &tools, &[1, 2, 3, 4, 5], 1.6);
        assert_eq!(
            lines,
            [
                "Depth (mm): T1 1.80  T2 0.10  T3 0.10  T4 0.10",
                "Depth (mm): T5 0.10",
                "Board: 1.60 mm",
            ]
        );
    }
}

#[cfg(test)]
mod server_request_tests {
    use super::*;

    #[test]
    fn the_job_sent_to_the_server_carries_the_pens_that_are_switched_off() {
        let tools = [Tool {
            number: 1,
            depth_mm: 1.7,
            iterations: 2,
            feed_xy_mm_min: 800,
            feed_z_mm_min: 300,
            spindle_rpm: 24000,
        }];
        let paths = [hpgl::Polyline {
            pen: 1,
            points: vec![(0, 0), (400, 0)],
        }];
        let skipping = eh3d_drillpro::job::JobOptions {
            skip_tools: vec![2],
            ..Default::default()
        };
        let r = server_route_request("o.plt", &tools, &paths, &skipping);
        assert_eq!(r["kind"], "route");
        assert!(r.get("rack").is_none() && r.get("request_version").is_none());
        assert_eq!(r["skip_tools"], serde_json::json!([2]));
        assert_eq!(r["paths"].as_array().unwrap().len(), 1);
        assert_eq!(r["tools"][0]["depth_mm"], 1.7);
        // the routing that comes after the drilling takes over the chuck of the last drill and leaves its last pen in it
        let chained = eh3d_drillpro::job::JobOptions {
            rack_first: 4,
            rack_carry_in: true,
            rack_carry_out: false,
            ..Default::default()
        };
        let c = server_route_request("o.plt", &tools, &paths, &chained);
        assert_eq!(c["request_version"], 2);
        assert_eq!(c["rack"]["first"], 4);
        assert_eq!(c["rack"]["carry_in"], true);
        assert_eq!(c["rack"]["carry_out"], false);
        assert_eq!(c["paths"], r["paths"]);
    }
}

#[cfg(test)]
mod input_limit_tests {
    use super::*;

    /// Loads a file with `text` as its content and gives the error the window shows (none when it was taken).
    fn load(extension: &str, text: &str) -> Option<String> {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        // the tests run at the same time: every call has a file of its own, or one would delete the file of another
        static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let file = std::env::temp_dir().join(format!(
            "routepro_limits_{}_{call}.{extension}",
            std::process::id()
        ));
        std::fs::write(&file, text).unwrap();
        let mut app = App::new(Lang::En, &data);
        app.load_file(&file);
        let _ = std::fs::remove_file(&file);
        app.error
    }

    #[test]
    fn a_plot_with_an_absurd_number_is_turned_down_with_its_line() {
        let absurd = "9".repeat(eh3d_drillpro::input_guard::MAX_NUMBER_DIGITS + 1);
        let error = load("plt", &format!("IN;\nSP1;PU0,0;PD{absurd},5;\n")).expect("an error");
        assert!(error.ends_with("input_number_too_long (line 2)"), "{error}");
        assert!(error.contains(".plt"), "{error}");
        // a plot with its commands on one very long line is not held to the limit of the lines
        let long = format!("IN;SP1;{}", "PU0,0;PD100,100;".repeat(2000));
        assert_eq!(load("plt", &long), None);
    }

    #[test]
    fn a_big_plot_is_read_and_the_window_says_it_is_big() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let file = std::env::temp_dir().join(format!("routepro_big_{}.plt", std::process::id()));
        // a little more than the warning limit of the bytes (16 MiB), far under the hard limits
        std::fs::write(
            &file,
            format!("IN;SP1;{}", "PU0,0;PD100,100;".repeat(1_100_000)),
        )
        .unwrap();
        let mut app = App::new(Lang::En, &data);
        app.load_file(&file);
        let _ = std::fs::remove_file(&file);
        assert_eq!(app.error, None);
        assert!(app.plot.is_some());
        let warning = app.warning.as_deref().unwrap_or_default();
        assert!(warning.contains("The file is big"), "{warning}");
    }

    #[test]
    fn a_drawing_with_a_line_that_never_ends_or_not_text_is_turned_down() {
        let long = "X".repeat(eh3d_drillpro::input_guard::MAX_LINE_CHARS + 1);
        let error = load("dxf", &format!("0\nSECTION\n2\n{long}\n")).expect("an error");
        assert!(error.ends_with("input_line_too_long (line 4)"), "{error}");
        let error = load("dxf", "0\nSEC\u{0}TION\n").expect("an error");
        assert!(error.ends_with("input_binary (line 2)"), "{error}");
    }

    #[test]
    fn a_plot_that_is_not_there_is_an_error_and_the_plot_already_loaded_stays() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        let good = std::fs::read_dir(&data)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("plt")))
            .expect("a sample plot");
        app.load_file(&good);
        assert!(app.error.is_none() && app.plot.is_some());
        let before = app.plot.as_ref().map(|(p, _)| p.clone());
        app.load_file(&data.join("there-is-no-such-file.plt"));
        assert!(app.error.is_some(), "an error must be shown");
        assert_eq!(app.plot.as_ref().map(|(p, _)| p.clone()), before);
    }

    #[test]
    fn a_plot_of_nothing_is_taken_empty_or_turned_down_never_a_panic() {
        for text in ["", "\n\n", "IN;", ";;;;", "PU;PD;"] {
            let error = load("plt", text);
            // whatever the answer, the text reaches the window as an answer and not as a crash
            if let Some(why) = error {
                assert!(!why.is_empty());
            }
        }
    }
}

#[cfg(test)]
mod demo_tests {
    use super::*;
    use crate::job::plan_route_job_marked;
    use eh3d_drillpro::protocol::job::flatten_bytes;

    fn started() -> App {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        app.load_file(&data.join("FDEMO1.PLT"));
        app.start();
        app
    }

    #[test]
    fn a_rack_the_server_would_refuse_is_refused_before_the_job_is_planned() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        app.load_file(&data.join("FDEMO1.PLT"));
        // a place for the cutter in the chuck without saying that it comes holding one
        app.job_options.rack_carry_slot = Some(3);
        app.start();
        assert_eq!(
            app.error.as_deref(),
            Some("bad_rack: rack.carry_slot needs rack.carry_in")
        );
        assert!(app.run.is_none());
        // a job with nothing wrong in its rack starts as it always did
        app.job_options = eh3d_drillpro::job::JobOptions::default();
        app.start();
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(app.run.is_some());
    }

    #[test]
    fn a_height_map_past_the_limit_of_the_machine_file_refuses_the_start_and_the_plan() {
        use eh3d_levelling::{Grid, HeightMap};
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        app.load_file(&data.join("FDEMO1.PLT"));
        // the table climbs 0.02 mm for each mm of X, past what the machine file allows by default
        let grid = Grid::new((-500.0, -500.0, 500.0, 500.0), 2, 2);
        let mut map = HeightMap::flat(grid, 0.0);
        map.set(1, 20.0).unwrap();
        map.set(3, 20.0).unwrap();
        app.job_options.table = Some(map);
        app.start();
        let said = app.error.clone().expect("refused");
        assert!(
            said.contains("level_max_lift_mm")
                && said.contains("(X ")
                && said.contains("/ 2.00 mm)"),
            "{said}"
        );
        assert!(app.run.is_none());
        assert_eq!(app.plan_report(), Err(said));
        // the same map is taken when the machine file allows more
        app.connection.tuning.level_max_lift_mm = 1000.0;
        app.error = None;
        app.start();
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(app.run.is_some());
    }

    #[test]
    fn a_table_that_rises_as_much_as_the_travel_height_refuses_the_start() {
        use eh3d_levelling::{Grid, HeightMap};
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        app.load_file(&data.join("FDEMO1.PLT"));
        let grid = Grid::new((-500.0, -500.0, 500.0, 500.0), 2, 2);
        let mut map = HeightMap::flat(grid, 0.0);
        map.set(1, 400.0).unwrap();
        map.set(3, 400.0).unwrap();
        app.job_options.table = Some(map);
        // the machine file allows any correction: what stops the job is the height the tool travels at
        app.connection.tuning.level_max_lift_mm = 1000.0;
        app.start();
        let said = app.error.clone().expect("refused");
        assert!(said.contains(tr(Lang::En, Text::ErrLevelTravel)), "{said}");
        assert!(app.run.is_none());
    }

    #[test]
    fn the_demo_sends_the_very_bytes_of_the_plan_of_the_machine() {
        let mut app = started();
        let mut guard = 0;
        while app.tick_n(50) {
            guard += 1;
            assert!(guard < 100_000, "the demo never ends");
        }
        let run = app.run.as_ref().expect("the run");
        let plan = flatten_bytes(&run.items);
        assert!(
            plan.len() > 1000,
            "the plan has the reference runs and the cuts"
        );
        assert!(
            run.sim.sent.ends_with(&plan),
            "the simulator got something other than the plan"
        );
        assert_eq!(run.done, run.plan.len(), "every path is done");
    }

    #[test]
    fn the_demo_plan_is_the_one_a_real_machine_gets() {
        let app = started();
        let run = app.run.as_ref().expect("the run");
        let (items, marks) = plan_route_job_marked(
            &run.plan,
            &app.tools,
            &app.job_machine(),
            app.job_options.table.as_ref(),
        );
        assert_eq!(items, run.items);
        assert_eq!(run.progress.units_total(), marks.len());
        assert_eq!(marks.len(), run.plan.len());
    }

    #[test]
    fn the_demo_stops_at_the_dialogs_when_the_operator_is_asked() {
        let mut app = started();
        app.job_options.ask_operator = true;
        app.run = None;
        app.start();
        let mut seen = 0;
        for _ in 0..100_000 {
            if !app.tick_n(50) {
                break;
            }
            if app.run.as_ref().is_some_and(|r| r.waiting.is_some()) {
                seen += 1;
                app.run.as_mut().unwrap().waiting = None;
            }
        }
        assert!(seen >= 2, "a tool change and a spindle start, {seen}");
        assert!(app.run.as_ref().unwrap().next >= app.run.as_ref().unwrap().items.len());
    }

    #[test]
    fn the_progress_goes_with_the_time_and_ends_at_the_end() {
        let mut app = started();
        let (f0, left0) = app.run.as_ref().unwrap().time_progress();
        assert_eq!(f0, 0.0);
        assert!(left0 > 1.0, "the job takes time: {left0}");
        let mut last = 0.0;
        let mut guard = 0;
        while app.tick_seconds(1.0) {
            let (f, left) = app.run.as_ref().unwrap().time_progress();
            assert!(f >= last && f <= 1.0, "{last} -> {f}");
            assert!(left >= 0.0 && left <= left0);
            last = f;
            guard += 1;
            assert!(guard < 1_000_000, "the demo never ends");
        }
        let (f, left) = app.run.as_ref().unwrap().time_progress();
        assert_eq!((f, left), (1.0, 0.0));
    }
}

#[cfg(test)]
mod running_job_tests {
    use super::*;

    /// A job for a node that accepts the link and never says a word: it stays unfinished for as long as these keys take.
    #[test]
    fn a_job_on_a_machine_cannot_be_left_or_started_again_and_esc_stops_it() {
        let node = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let mut app = App::new(Lang::En, &data);
        app.load_file(&data.join("FDEMO1.PLT"));
        let mut connection = ConnectionConfig {
            kind: ConnectionKind::Node,
            node_address: node.local_addr().unwrap().to_string(),
            ..ConnectionConfig::default()
        };
        connection.tuning.confirm_start = false;
        connection.tuning.job_log = false;
        app.set_connection(connection);
        app.start();
        assert_eq!(app.mode, Mode::Running, "{:?}", app.error);
        let job = |app: &App| {
            let run = app.run.as_ref().expect("the job is still there");
            run.real
                .as_ref()
                .map(|r| (std::ptr::from_ref(r), r.stop_asked()))
        };
        let (first, _) = job(&app).expect("a job on a machine");

        // the menu, by its letters and by the mouse
        for (entry, _) in app.menu_items() {
            let letter = app.hotkey(entry);
            app.handle(Input::Alt(letter));
            assert_eq!(app.mode, Mode::Running, "Alt+{letter}");
        }
        for (x, _, _) in app.menu_layout() {
            app.click(x, 0);
            assert_eq!(app.mode, Mode::Running, "a click at column {x}");
        }
        app.start();
        assert_eq!(job(&app), Some((first, false)), "no second job");

        app.handle(Input::Esc);
        assert_eq!(job(&app), Some((first, true)), "Esc asks for the stop");
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;
    use eh3d_drillpro::classic::engine::{ClassicEngine, ToolRow};

    #[test]
    fn a_drawing_and_an_outline_are_listed_with_the_plots() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.plt", "b.DXF", "c.gko", "d.txt"] {
            std::fs::write(dir.path().join(name), "x").unwrap();
        }
        let mut app = App::new(Lang::En, dir.path());
        app.dir = dir.path().to_path_buf();
        let names: Vec<String> = ClassicEngine::entries(&mut app)
            .into_iter()
            .map(|e| e.0.to_ascii_lowercase())
            .collect();
        for name in ["a.plt", "b.dxf", "c.gko"] {
            assert!(names.iter().any(|n| n == name), "{name}: {names:?}");
        }
        assert!(!names.iter().any(|n| n == "d.txt"));
    }

    #[test]
    fn a_tool_row_that_is_not_numbers_is_said() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::new(Lang::En, dir.path());
        let cells = ["x", "02", "0800", "0300", "60000"]
            .map(String::from)
            .to_vec();
        ClassicEngine::apply_tool_rows(
            &mut app,
            &[ToolRow {
                name: Some(7),
                cells,
                first_vector: 0,
                in_table: true,
            }],
        );
        let said = app.error.clone().unwrap_or_default();
        assert!(said.contains("T7"), "{said}");
    }
}
