# Changelog

All notable changes to this project are documented here.

## [Unreleased]

### Changed

- **The documents now say that a whole routing job has been run on a Bungard CCD machine.** The spindle, the vacuum, the tool change, the steps per millimetre and anything else are not declared as tested.

## [0.3.5] - Step of panelization and jobs that say what they cannot do (not tried on a machine)

**Work:** panelization asks for the step from one copy to the next; DXF drawings and outlines are listed in the file browser.

**Refused or told:** a bad tool row, a height map as high as the travel height, open paths with a cutter set and a signed copy that was not agreed to.

This version was not tried on a machine.

### Changed

- **In the Panelization dialog the figure written is the Step, the distance from one copy to the next.** It replaces Spacing, which was taken away from the board size. Anyone who used to write 1 for Spacing must now write the board plus the gap; the dialog proposes the board plus 1 mm, and warns when a step is shorter than the board. The dialog comes from EH3D-DRILLPRO.

### Fixed

- **DXF drawings and board outlines are listed** in the file browser, with the plots and projects.
- **A tool row that is not numbers is said:** the tool keeps the values it had and the screen names it. The text is in the eight languages (not reviewed by a native speaker).
- **A copy of a signed project that is not agreed to is removed:** answering No to the signature question after "save as" leaves no copy without its plan.
- **A height map that rises as much as the travel height refuses the job:** the tool travels between paths at a fixed height, so it would drag over that place.
- **Open paths are said when a cutter is set:** a path that is not closed is cut with the middle of the tool on the line; the screen gives how many, in the eight languages (not reviewed by a native speaker).

## [0.3.4] - Size the cut as the machine file says

### Before updating

- If the scale in the machine file is not 1 or the unit is not 2, routed sizes change. Copy machine.cfg and your RCF files and cut a test square first. Not tried on a machine.

### Before updating

- **Sizes change if the machine file has a scale other than 1 or a unit other than 2:** both are now applied to the cut.
- The fault line of the control unit is now read during a job (`job_fault_check`, on). Not tried on a machine: if a job that used to finish stops with a fault, set `job_fault_check = off` in the machine file and report it.
- **A job sent to a server:** the server reads `ROUTEPRO.RCF` with the layout of the drilling file and leaves it aside when its HP-GL chord angle (the line that is the sorting there) is not 0 to 3, so such a job is now refused instead of being cut with another offset. Give the machine of the server a `DRILLPRO.DCF` with the same offset, base and board.
- `routepro-plan` now ends with 1 when the plan leaves the course of the machine or paths are left out.
- `run.bat` and `run.sh` keep their machine files in `run-data/` (copied from `config/` the first time) instead of using the files of the tests.

### Added

- Tests of a stop during a cut on a serial port and of leaving a job that is running on a machine.

### Changed

- **Built against a newer EH3D-DRILLPRO:** the workflows pin the commit of its main branch that obeys a stop during a plunge and a spindle start.

### Fixed

- **The X and Y scale and the HP-GL unit of the machine file are applied to the paths,** before the cutter is compensated, and the size shown is the size cut. A scale that is not above zero is refused.
- **Panels:** copies closer than the cutter is wide are refused; each tab is made wider by the diameter of the cutter, so the bridge is as wide as asked, and an outline that gets no tab is said.
- **What holds other paths is cut after them,** so a board does not come loose before its holes and pockets are cut.
- **A job sent to a server is refused when the offset, the base or the board thickness there are not the ones set here;** a refusal that is not about an unknown field is not sent again.
- **The classic screens say how a job ended,** a fault of the control unit stops it, and a held Enter or space answers once.
- A file that cannot be read is said so while the one before stays loaded, and the first Start after it asks to look again.
- A pen missing in the tool table shows the values it will be cut with, and the warning is given also without a table and in the plan.
- A real machine is not driven with the built-in machine configuration. Loading a configuration takes its board thickness.
- `SECURITY.md` said the program does not drive a real machine; it does.
- **A stop on a serial port is obeyed in the middle of a cut:** the cancel was only looked at between pieces of 1500 steps, several seconds of routing. On a serial port every move and the waits of the spindle now look at it every tenth of a second or less. On a USB adapter or a node the piece of a move already handed over still runs, which can be several seconds of cut; the documents now say so. Checked on the simulator, not on a machine.
- **With the menu screens (`--modern`) a job on a machine could be left without a stop in sight:** `Alt` and the menu bar changed screen while the machine routed, and Start could open a second job. While a job on a machine has not ended the menu is not available, `Esc` stops it from its screen, and no other job is started.

## [0.3.3] - RoutePro: new shared base and fixes

### Changed

- **The shared libraries are pinned again:** the workflows build against EH3D-COMMON v0.5.6 and EH3D-CORE-LIBS v0.2.4, and the check of the third-party notices uses the tool of EH3D-COMMON v0.5.6.

### Added

- **`--server-status` in `routepro` and `routepro-console`:** asks the server how it is and leaves; `routepro-console` also takes `--machines` and `--machine ID`, as the window does. Before, these options were accepted and ignored there.
- **Tests of a job followed on the server:** sent, started, followed, answered and stopped against a stand-in server, including a busy or refusing server, a stop pressed while the job is made and a server that does not take the chaining. The connection to the server stays off unless the machine file asks for it. Not tried against a running server or a machine.

### Fixed

- The number of tests in the eight READMEs was behind the code; a test now counts them and fails when a document is left behind.
- **The paths counted as done in a job on the server are those the server has cut (fix):** the count was a share of the items of the plan, which could differ from the paths really done.

## [0.3.2] - Security fix in the reading of .eh3d files

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

### Security

- **The checks and the reading of an `.eh3d` file always apply to the same content:** this version is built against EH3D-COMMON 0.5.3 and EH3D-CORE-LIBS 0.2.3. Open `.eh3d` files with this version or a newer one.

### Changed

- **The shared file readers of EH3D-COMMON 0.5.3 are stricter:** drill files are read where they say (incremental coordinates, moves with the tool down and a diameter with a decimal comma were read wrongly), and what cannot be followed is refused or named. Checked with synthetic files, not on a machine.

## [0.3.1] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS.

### Fixed

- **`routepro` and `routepro-console` answer `--help` and refuse what they do not know (fix).** `--help` and `-h` print the usage and end with 0; an unknown option, a second file, an option without its value or a value that cannot be used ends with 2 before anything is opened. Before, the programs opened their screens and took such an argument as the name of a file or ignored it.
- **`routepro-plan --help` and `-h` print the usage and end with 0 (fix).** They were refused as an unknown option (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Japanese says "スピンドル" for the spindle and "機械" for the machine; Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.
- **The tests also run as the 32-bit Windows release is built** (CI job `release-32bit`): the release profile with the overflow checks on, for `i686-pc-windows-msvc`, so that an integer that overflows or a size that does not fit in 32 bits fails the build.
- **The workflows build against EH3D-DRILLPRO as it is on its main branch:** the pinned commit of the sibling repository is the one that holds the `--help` check after it was merged.

## [0.3.0] - Shallow default routing depths (not tried on a machine)

### Fixed

- **The tool table that comes with the program no longer cuts deep (safety):** every line of `ROUTEPRO.RTD` is now 0.1 mm in one pass. The isolation plots of the suite use pens 1 and 2, whose lines cut 1.8 mm: through the board and into the base sheet. Write the depth of each pen you use (for example 1.8 to cut out a 1.6 mm board). A table you already have is not touched: check its lines.

- **The board thickness that comes with the program is 1.60 mm (safety):** depths are measured from the top of the configured board, so the former 1.00 cut a 1.6 mm board 0.6 mm deeper than asked. A real board thicker than the value still is cut deeper by the difference.

### Added

- **The confirmation of a real machine says the depth of every pen and the board thickness** before anything moves.

## [0.2.9] - Safe hand moves with the DrillPro engine

### Fixed

- **Keeping the old offset no longer adds it twice (safety, seen on the simulator only):** the Offset Teach window takes the head to the old offset it shows before any move is taken (needs the matching EH3D-DRILLPRO change).

- **A head moved by hand can be stopped:** Esc stops the reference run or the move in progress, and keys pressed while the head moves are not queued.

- **A busy server does not end the following of a job, nor its stop:** after 503, 429, 401 or no answer the job stays followed and can be stopped; the screen says so, and leaving after a stop still sends it.

- **The places of the tool changer are checked for every pen, and a machine of this computer is not started without its machine file.**

## [0.2.8] - Checked arithmetic in the release build and tidier CI

### Changed

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

- **A clone of a sibling repository is tried again, three times, when the network fails:** the steps of the workflows that clone or fetch a sibling (or the tool of the third-party notices) wait a few seconds and try again before they fail, so that a runner that is slow to reach GitHub does not turn the run red.

- **The Rust job says when the tests leave folders in the temporary folder:** a last step on Linux counts the folders named `eh3d*` or `p3dp_cli_*` that remain and writes a warning; it never fails the job.

- **A `release-checked` profile:** the release build with the checks of overflow on (`cargo test --profile release-checked`), so that an integer that overflows is a panic and not a wrap; the profile of the shipped release is unchanged.

- **`build-test.sh` and `build-test.bat`:** a build that is checked and not kept (`cargo build --release --locked` and `cargo test --no-run --locked`); they never change the version, the manifest or the CHANGELOG.

- **The shared checkers carry the e-mail of the author in their header** (`tools/status_lights.py` and `tools/universal_readme_check.py`), as the other tools do; the body of both is unchanged.

- The workflows build against the current EH3D-DRILLPRO, which now limits the depth of the hand session.

- **The Offset Teach window keeps the head on the table of the machine file (safety, seen on the simulator only):** the hand session was started with no limit on X and Y and the window alone kept the head on the table; it now starts within the travel of the machine file (`clip`, the largest table when the file says nothing), and the session never goes below the depth of the machine (see EH3D-DRILLPRO). Nothing was tried on a machine.

- The README now starts with the name and e-mail of the author.

- **The height of a path can be asked point by point (`job::path_profile`):** the plot holds no height, so each point gets an optional one worked out from the depth of the tool and, when a height map is given, from the table, with a point every 10 mm where the levelled plan moves Z; where the map cannot say, the point has no height. It changes nothing in what is sent to a machine. 2 new tests.

- **The exit codes of `routepro-plan` follow the one convention of the suite:** 0 means done, 1 means a check was not passed or the work could not be done (a project that is out of date, a file that cannot be read), and 2 means a wrong use (unknown option or value, a missing argument, a project name that does not exist). The former 2 for an out-of-date project is now 1; the reason stays in the message. The machine-file commands take their codes from the drilling program of the same suite. New tests cover each code, and the READMEs in the eight languages tell it.
- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`; the calls of the system that really need unsafe code carry an explicit allowance and the reason for it.
- The workflows build against the current EH3D-COMMON; the older pinned version no longer had every field the tests use.
- The third-party notices list the crates the build now uses.

- The count of tests in the README files (all eight languages) is the one of the code, 214.

- The Repository Structure (text tree and picture) lists the plot reader, the offset path, the library and the third-party notices, and the README files link the third-party notices.

## [0.2.7] - The plot files are read by the reader shared by the suite, and a plot with a number that is not finite is refused

- **The plot files are read by the reader shared by the suite:** `src/hpgl.rs` reads them with the crate `eh3d-parser-hpgl` of EH3D-CORE-LIBS (a sibling folder, `v0.1.9` in the workflows) and keeps the checks of a file and the limits of its size of the formats of the Bungard machines. A test (`tests/hpgl_reader.rs`) reads the examples, the test plots and plots that use every command with both readers and plans the job from each: the paths, the pens, the commands left out and the planned job are the same, byte for byte, and the checks tell the same.
- **A plot with a field that is not a finite number is refused:** `inf`, `-inf`, `nan` or `1e999` was read as the largest whole number and moved the cutter to the end of the table with no check telling it; the check of a file now tells it as a number that cannot be read (`EH3D-FORMATS-006`) and the program does not take the plot. A reading that stops at its limit of points is told as a file too large (`EH3D-FORMATS-011`) instead of cutting less than the plot draws. There is no limit of time, as before.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **The README says plainly when the machine is armed:** the program arms the machine as soon as it is connected; what proves the behaviour is the recorded sessions and the golden tests, and it has not been confirmed on a real machine yet.
- **The plot files of the private collection of samples are tested:** with `EH3D_CORPUS` set, every `.plt`, `.hpgl` and `.hpg` under it is parsed and the test prints how many it read; it fails when none is found or one cannot be read, names a failing sample by its number only, and says `SKIPPED` without the variable. 1 new test.

## [0.2.6] - Unread or doubtful input no longer reaches the machine: layers, outlines, height maps and travel are checked

- **EH3D-DRILLPRO at its current main** is the one the workflows build with, and the test counts of the documents are brought up to date.
- **A height map with no height under the work refuses the job (safety):** a map that did not cover where the work starts was dropped and the job was cut flat, and a path over points that were not measured was cut flat there, both without a word. Both are now refused before the job is planned, with the point, in the eight languages. 1 new test; seen on the simulator only, not on a machine.
- **EH3D-COMMON 0.4.4** is the version the workflows build with.
- **The CI checks the drilling program out at its current main:** the workflows pin the sibling drilling repository to the commit that carries the limit on planned steps and the refusal of points that are not numbers, so the tests here run against the same code as the drilling program.
- **A point at the end of the numbers no longer wraps round to the other side (safety):** a drawing with a point very far from the zero, moved by a copy of a panel or by the offset of the machine file, went past the end of the whole numbers and came back on the other side, where it could fall inside the working area. It now stays at the end and is left out as outside the area. 1 new test; seen on the simulator only, not on a machine.

## [0.2.5] - A repeated point no longer sends the cutter to the origin and impossible paths are refused (not tried on a machine)

- **A path that closes on a point written twice no longer sends the cutter to the zero of the machine (safety):** with `cutter_mm` or `cutter_mm_tN` in the machine file (off by default), such a closed outline, as in 0.2.4, got two corners at X 0 Y 0 in the way of the cutter. A point written twice in a row now counts once, and no corner can come out of a calculation that cannot be made: the job is refused. If you set a cutter diameter with 0.2.4, remove it until you have a build with this correction.
- **More drawings are refused instead of being cut wrong (safety):** a path that crosses itself, a way of the cutter that would enter another closed path that is cut (boards closer than the cutter, an island too close to the side of its window), a diameter that is not a usable number and a way that does not fit in the numbers of the plot. A cut-out that touches the outline is now cut inwards on every side (on two sides it was taken for an outline and cut outwards). The message says that the cutter cannot follow a path as drawn, in the eight languages.
- **The way of the cutter is checked side by side, not at samples,** and may not be farther from the line drawn than the radius. 9 new tests, one of them on 1200 drawings made from a fixed seed. Host-tested only; no part has been cut and measured.

## [0.2.4] - Pause holds the machine, the cutter radius is offset and each run is recorded (not tried on a machine)

- **The cut can be offset by the radius of the cutter:** with `cutter_mm` (or `cutter_mm_tN`) in the machine file, closed outlines are cut outside the line drawn and cut-outs inside it, so the part keeps its size; corners that stick out are rounded, open paths stay as drawn and a cutter that does not fit anywhere refuses the whole job, naming the tool. Off by default. 5 new tests; no part has been cut and measured.
- **A pause for the operator (safety):** a routing job can be asked to hold; it does so at the end of the path it is on, with the tool clear of the board. `P` on the menu screens (again to take it back, `Enter` to go on); on the classic screens `Esc` opens the INTERRUPTED window, where until now a real machine went on routing: it now holds, says so, and `Cont.` goes on. `pause_spindle = stop` (off by default) also stops the spindle and asks again before the head moves. Through a node connection the program keeps the session alive while a dialog waits. The logic comes from EH3D-DRILLPRO; tried on the simulator, not on a machine.
- **A record of the jobs run directly on a machine:** `eh3d-jobs.log` in the data folder gets a line when a routing job starts (connection, file name with its size and a hash, offset, thickness, paths, estimated time) and one when it ends (done, cancelled or failed, the item and the paths reached, the time and the reason). `job_log = off` in the machine file turns it off. The record comes from EH3D-DRILLPRO; not tried on a machine.

## [0.2.3] - A height map that asks for too much correction is refused (not tried on a machine)

- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

- **A height map that asks for more correction than the machine file allows refuses the job (safety):** the router reads `level_max_lift_mm` (2 mm by default, 0.1 to 20) from the machine file, looks at every point where the levelled plan moves Z (the start of each path and every piece of 10 mm) and, when the map would lift or lower Z by more than that, neither starts nor plans the job on paper; the message names the point, the correction asked and the limit, in the eight languages. The example machine file shows the key.
- **2 more tests**, for the above.

## [0.2.2] - Safer saves, the eight languages and unreadable plot coordinates refused (not tried on a machine)

- **A project saved by another program is not written over:** the mark of the project is taken when it is opened, before its layers are read, and after each write; a plan is refused (`EH3D-PKG-025`), also after a question about a signature, when another program saved the file since. The screens say it in the eight languages and offer to read the project again, to keep the plan in a copy under a name that can be typed, never over a file that is there, or to close; `Enter` closes unless another choice was taken. `routepro-plan project plan` is refused in the same way. 3 new tests.
- **Built against the tag v0.3.8 of EH3D-COMMON** (it was v0.3.3): every write of a project is checked once more just before the file is replaced.
- **A plot with a number that cannot be read is not taken (safety):** a coordinate that is not a number, or one without its pair, was dropped without a word, so the coordinates after it were paired the other way round and another path would be cut. The file is refused with the code, the line and the column. Host-tested only.

- **The program speaks the eight languages of the project and no more:** English, Spanish, Italian, German, French, Portuguese of Portugal, Chinese and Japanese. The 29 other languages are removed, with their files in `locales/` and the tool that placed their hot keys. A settings file that names `pt-br` or `fr-ca` is read as Portuguese or French (also by `--lang`); one that names another language that is gone starts in English.
- **The failures the program words itself are said in the language of the screen** (the same sentences as EH3D-DRILLPRO, whose current language code the program takes); the detail given by the system or by the link is shown as it comes, and the command line output is as before.

## [0.2.1] - Safer tool change and the current drilling protocol (not tried on a machine)

- **Built with EH3D-DRILLPRO v0.2.4 (safety):** the spindle and chuck pauses last their whole time on the node, a stop also releases the run bit of the spindle and a job on the server is not started after a stop pressed while it was being made. Seen on the simulator only; not tried on a machine.
- **Tool changer (safety):** after taking a cutter from the bar, the head now crosses to the work before the tool goes down. Checked on the planned steps; not tried on a machine.

## [0.2.0] - Asks before a signature is removed and never replaces one result with another

- **The screens ask before they remove a signature:** `Ctrl+S` on a project that is signed, or whose branch `routepro/` is, shows what would be removed and writes nothing until it is agreed (`Enter` and `Esc` leave the project as it is), in the window and in the terminal, in both looks. The classic screen of the question is the one of EH3D-DRILLPRO, so EH3D-DRILLPRO is taken at the commit that has it.
- 1 new test.
- **The plan of one layer no longer takes the place of another:** two outline layers with the same name but for the extension (`board.gko` and `board.gm1`) were both kept as `route-board.txt`, so the second silently replaced the first. When two layers would share a name, each is now kept with its whole name (`route+board.gko.txt`). A file name that two layers share is no longer chosen by guess with `--layer`: the path says which.
- **The screen says when keeping a plan removed a signature** of the project.
- 3 new tests with invented projects.

## [0.1.9] - Plans routing from the shared project of the suite

- **The project of the suite (`.eh3d`):** `routepro-plan project info FILE.eh3d` shows the layers of the job (the branch `manufacturing/`, a `.eh3dproj` package) and the plans kept in the project (exit 2 when they are out of date), and `routepro-plan project plan FILE.eh3d [--layer NAME]` plans each outline layer of the job and keeps the plans in the branch `routepro/` only, with a copy of each layer and a reference to the content of the job. The screens open a `.eh3d` file with the first outline layer of its job and `Ctrl+S` keeps its plan; the file list offers `*.EH3D`.
- The crate `eh3d-project` of EH3D-COMMON is now used.
- **Behaviour tests at the exact edge:** `tests/behaviour.rs` and `protocol/tests/route_behaviour.rs` add 46 deterministic tests without changing the behaviour: each rule of the settings of a tool tested on both sides of its limit (passes, depth, feeds, approach, which pen is named first), the cautious tool, the order and the number of the dialogs of a job, the marks of the paths, the paths that are chosen, grouped by pen and left out, jobs of seeded paths that run to the end on the simulated machine, the texts of the eight languages (places for numbers, hot keys, no repeats) and, in the protocol crate, the plans of the edge cases (no points, one point, a piece longer than the path, a flat table and a raised one).
- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`RPRO-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.
- **Built against the released shared library:** the workflows take the tag v0.3.3 of EH3D-COMMON instead of its main branch; EH3D-DRILLPRO is taken at the tag v0.2.2.

## [0.1.8] - Bounded pieces of a levelled cut and property tests

- **A job whose tool has settings the planner cannot use is refused before it is planned:** the passes (none or too many), the depth (not a number, negative or deeper than the machine goes) and the feeds (not above zero) of every tool the paths use are checked when the job is built and when it starts, and the message, in the 37 languages of the program, names the pen. A pen that the table does not give still uses the cautious default tool. Tested with each fault and with a valid table.

- **The parameters of a routing tool can be checked, and the planner no longer takes a number of passes that nobody typed:** `RouteParams::validate(max_depth_mm)` (new) says which parameter is wrong (passes outside 1 to 1000, a depth that is not a number, negative or deeper than the limit, a feed that is not above zero, an approach that is negative or not a number), and the two planners keep their signature but plan at most `MAX_PASSES` (1000) passes, so a corrupt tool table with billions of passes can no longer hang the program. Tests cover each wrong parameter and the cap. The desktop program does not call `validate` yet.
- **A plan that follows an uneven table is bounded in its pieces:** the cut of a segment is divided into at most 10000 pieces (`MAX_PIECES_PER_SEGMENT`), so a piece length of a millionth of a millimetre asked for a path of metres no longer asks for billions of pieces and the program comes back; a piece length that is zero, negative or not a number still cuts the segment whole. Tested with a tiny piece length and with the three kinds of unusable length.
- **Property tests of the planner with a fixed seed:** on 300 generated paths and tools the tool never rises above where it began, ends there and reaches exactly the approach plus the depth, and the plan ends at the last point; the same cases are tried every run.
- **Property tests of the levelled plan and of the passes:** on 200 generated paths with pieces of 0 to 1000 mm, the plan on a flat table keeps the depth, the height range and the end of the plan without levelling, and on 150 more a plan with more passes is never shorter than one with a single pass.

## [0.1.7] - Plot-loading tests no longer share a file

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches the READMEs, the CHANGELOG or pictures, so a change of the documentation no longer builds the code on two systems, and they keep a cache of the build. The names of the jobs are the same.
- **The tests that load a plot no longer share a file:** each call of the helper of the input limits writes a file of its own, so two tests that run at the same time cannot delete the file of each other (a test failed now and then with a file that was not there).
- **The CI and the release build take the sibling repositories at their released tags:** `EH3D-COMMON` at `v0.2.1`, and the other siblings at the version they were released in, instead of at `main`; the manifest asks for `min_common` 0.2.1.

## [0.1.6] - Shared path selection, reader limits and warnings of the server

- **A pull request must say what it changes:** the validation runs `tools/changelog_pr_check.py` on a pull request (it fails when the CHANGELOG has no new line under [Unreleased]; the label `no-changelog` skips it), the same check as the other repositories of the suite.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.
- **The CI keeps its actions up to date and does not pile up runs:** a `dependabot.yml` groups the updates of the GitHub Actions in one monthly request, a new push to a branch cancels the run of the older one that is still going, and the Rust jobs have a time limit, so a stuck job cannot hold a runner for hours.
- **Tests of the plots that cannot be loaded:** a plot that is not there is an error on the screen and the plot already loaded stays; plots of nothing (empty, blank, a bare command) are taken empty or turned down, never a panic.
- **The selection of the paths takes the range of vectors, the panel and the working area from the code shared with the drilling:** the first and last vector, the copies on the panel and the test of the working area are the functions of `eh3d_drillpro::job` that the selection of the holes uses, so a change in one is a change in the other; what is selected does not change.
- **A plot, a drawing or an outline past the limits of the readers is refused with its code, and a big one is said:** loading goes through `hpgl::parse_limited` (and the same check for the DXF drawing and the Gerber outline) with the limits of `reader_limits.cfg` of the shared crate, so a file past a hard limit is refused with `EH3D-FORMATS-011` in the language of the screen and a file past a warning limit is read and the line under the file says that it is big, in the 37 languages. A test loads a plot past the warning limit.
- **A closing or a place of the tool changer that cannot be right is turned down before the job is planned:** when a job starts, the checks the server makes of a `rack` (`bad_rack`) are run on the options of the job, and the screen shows the same sentence the server gives; a job with a valid rack starts as it did.
- **The warnings of the server about the request are shown under the job in the language of the program:** the unknown field of the rack, the version of the request read as the newest the server knows, the tool changer left out, the machine that changes its tools by hand and the work that goes past the course of an axis are told in up to four rows of the window of a routing job on the server, in the 37 languages of the shared texts.

## [0.1.5] - Guards for the input files, the contract of the job with the server and the zip library at 9

- **The plots and drawings that are read have limits:** a plot, a drawing or an outline that is bigger than 64 MiB, has a character 0, a drawing with a line of more than 16384 characters or a file with a number of more than 40 digits in a row is turned down when it is loaded, with the stable code (`input_too_large`, `input_binary`, `input_line_too_long`, `input_number_too_long`) and the number of its line, through the limits of EH3D-DRILLPRO; a plot with all its commands on one line is not held to the length of a line, and the examples and sample plots load as before. With tests of the plot and the drawing through the window and of every example.
- **The routing request is held to the contract of the server:** the request is sent with the fields of the second version only when it chains the tool changer, carries only the fields of `rack` that the server knows, passes the checks of the server for the places given to the tools and is read back as the very options of the program. With tests.
- Update the zip library to the version without the known vulnerabilities.
- Screenshots of the application in the README.
- **A routing job on the tool changer cuts where the design is:** after a tool was taken from the bar the plan of the next path went on from where the last path had ended, and not from where the head really was (at the bar), so the cut began shifted by the distance from the design to the bar - past the edge of the table. After every exchange the head now goes from the bar to the start of the path first. With tests that follow the planned steps from the switches and compare the end of every path with the design, with the tools in the places in the order of the job and in other places.
- **The cutters are taken from the places of the rack that the person gave them:** the exchanges of a routing job - taking the cutter, putting the used one back, the one the drilling left in the chuck and the last one at the end - go to the place given to that cutter (`rack_slots` of the job options), and a cutter without a place is taken from the place the order of the job gives it, as before. With tests of the order of the chuck.
- **A routing job sent to the server carries the chaining of the tool changer:** the request has the optional `rack` field (`first`, `carry_in`, `carry_out`, with `request_version` 2) when the job is one of a chain, and is the request of before when it is not. A server that turns the field down (400 or 422) gets the job again without it, and one that does not answer `rack_applied` is noticed too: the run window says in red that the tool changes were not chained. With tests of the request with and without chaining.

## [0.1.4] - Audit fixes, the new reading limits, tests and the application icon

- **A folder with no machine file starts from the one that comes with the program,** as the drilling program does: before, the routing program had no settings there (offset, scale, area) while the drilling program had the offset of 2.5 mm, so a job of drilling and routing from such a folder put the paths 2.5 mm away from the holes.
- **The Windows executable carries the icon of the program:** the file shows it in the explorer and the taskbar, together with the name, the description and the version, embedded by `build.rs`; other systems are not affected.
- **The window carries the icon of the program:** the title bar and the task bar show the icon of ROUTEPRO (the shared window of the classic screens takes the icon as a parameter).
- **The application icon and the logos of the program:** `images/brand/` holds the icon (SVG, PNG sizes, `.ico` and `.icns`), the horizontal and vertical logos in a light and a dark version and the social preview image.
- **Release builds are checked and attested:** `release-binaries.yml` takes the owner's go-ahead only (a manual start from main, the commit must be part of main), builds the same packages as before, writes `SHA256SUMS` and a build manifest, attests their provenance, verifies the artifact as a stranger would, prepares a draft release of unsigned files only after the owner approves it (a dry run is the default) and opens an issue `build-failed` when anything does not finish.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.

- **A plan on paper with no machine (`routepro-plan`):** `routepro-plan FILE.PLT [--data DIR] [--lang CODE]` and `App::plan_report` work out what a job would do with the paths, pens, rack and machine file that a start uses and print the facts (paths, pens, steps, paths left out) and the summary (how far each axis goes, the time, the checks of the work and the verdict against the course), in any of the languages of the program. It needs no connection and sends nothing; an option it does not know, a language it does not have or a file it cannot read is an error with exit code 1.
- **Stored plans of the sample files:** `tests/plan_golden.rs` compares the plans of `FRAME.PLT`, `FDEMO1.PLT` and `MEASURE.PLT` (English) and of `FRAME.PLT` in Spanish with the copies in `tests/golden/`; a change that is meant is stored again with `EH3D_UPDATE_GOLDEN=1`. It also checks that the facts do not depend on the language, that the same files give the same plan twice and the command line.

- **The README says what the ATC models do:** it no longer says that the tool changer is not supported; a routing job takes the tools from the rack of the machine file and has not run on a real machine.
- **A routing job on a machine with the tool changer does not ask for the tools:** `plan_route_job_atc_marked` takes the pens from the places of the rack in the order the paths use them (place 1 for the first, place 0 is the test pin), changes them itself and puts the last one back; the operator is asked for the start of the spindle only. `plan_route_job_marked` is the same job without a rack, as before.
- **The classic engine tells where the head is during a simulated job** (`head_mm`, from the steps of the plan), for the views of the modern interface.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, the checkouts keep no credentials, and the release workflow runs only for the owner on main, with no cache and the values of the matrix passed by environment.
- **More tests of the planning of a routing path:** the approach, the passes, a path of one point, a table that is not flat and the length of a path.

## [0.1.3] - Shared summary, marks and progress by time
- **The summary before a start comes from EH3D-COMMON (`eh3d-summary`):** the refusal of a plan that leaves the course takes the thresholds of the tuning through `eh3d_drillpro::summary::limits`, and the clock of the time left is the shared one.

- **A summary before a job moves a real machine:** the exact plan of the routing job is followed on paper first (the dry run of the shared library) and a window shows what the job does, how long it takes, how far each axis goes and what looks wrong in the file, in the 37 languages. The job starts only when the summary is accepted, in the text screens and in the classic ones; a plan that would take an axis past its course is refused (`dry_run = reject`, the default, or only warned with `warn`). The keys `confirm_start`, `dry_run`, `dry_run_margin_mm`, `sanity_tiny_mm` and `sanity_far_mm` of the machine file set it.
- **The demo follows the same plan as the machine:** the simulation runs the very items that go to a real machine (the reference runs, the spindle, the dialogs of the tool change, the cuts with the depth of the tool table and of a measured table) instead of planning each path on its own; the tests compare the bytes it sends with the plan.
- **The plan says where each path ends:** `plan_route_job_marked` gives the item that ends every path (a path with no points is done at once), and the paths done come from those marks.
- **Progress by time, and the time left:** the window of a run shows the share of the job done by the time the steps take on the machine, the time left, and the paths done out of the paths of the job (before, out of all the paths of the file).
- **One cautious tool and one construction of the parameters of the planner:** `default_tool` is the only place the values for a pen the table does not give are written, and the parameters of the planner are built in one function for the plain and the levelled cut.
- **`test.sh` and `test.bat` run the tests of the whole workspace,** the protocol crate included.

## [0.1.2] - A failure inside the work is told and stops the machine, a record of crashes and a CI that builds the interface

- **A failure inside the work is told, and the machine is stopped:** when the thread that runs a job (or the Offset window) panics, the run no longer stays at "running" for ever with nothing said: the machine is stopped first and the state becomes failed with "internal error" and the words of the panic.
- **A record of crashes:** a panic is also appended to `eh3d-crash.log` in the configuration folder (`%APPDATA%\EH3D`, `~/.config/eh3d`) with the program, its version, the words and the place, because a window program on Windows has no console to show it.
- **The CI builds and tests the graphical interface too** (`--features gui`, with the libraries of the window system on Linux), and checks the pictures of the README; the architecture picture pointed at files that no longer exist and now points at the ones that do.

## [0.1.1] - Cautious values named, acceleration and spindle start counted, cut copy and paste, and full screen

- **The pens that are cut with the cautious values are named:** a pen of the plot that the tool table does not give (or whose line could not be read, which is then shown) is cut with the cautious defaults as before, but the screen says which pens they are; the decimal comma is read in the table.
- **The acceleration and the spindle start time of the machine file count,** as in DRILLPRO (the same code builds the machine of the job; not tried on a real machine).
- **The request to the server cannot be split** and the token's clear transit is documented (see DRILLPRO).
- **The height map and the server:** a job that goes through the server is not started with a height map in use, because the server plans on a flat table.
- **Tests that prove what they say:** the levelling test now needs the tool to go down strictly less, and a new test checks that the cut reaches exactly the depth asked, going down with `Z_POS`, and is back up at the end.
- **Two new texts in the 37 languages;** the notes of the project no longer say the protocol was never tried on a machine and that the program has eight languages.

- **Cut, copy and paste, and full screen:** the window of ROUTEPRO is the one of DRILLPRO, so it has the same clipboard in every field (the keys and the menu of the right button) and the same full-screen setting (Parameter window and F11); see DRILLPRO.

## [0.1.0] - Spindle warnings of the server and the head of the drill on screen

- **What the server tells the run screen:** a job on the server shows the excesses of the spindle that the server cut (`spindle_warnings` of its view, one short text for each: the tool, the value asked for and the limit) under the progress, and, when the machine has the node of a drill head, the turns of the spindle and its temperature, asked of the server every two seconds and let go if the machine has no node or the node does not answer. The line is named in all 37 languages. The reading of the notes is the library of DRILLPRO's, tested there.

## [0.0.9] - No console window on Windows, hot keys in 37 languages and the pens that are off sent to the server

- **No black window on Windows:** the program no longer opens a console; started from a terminal it attaches to it, so the help and the errors are printed there as before.

- **Hot keys in the menu of the 29 languages read from files:** the items of the menu bar have a highlighted letter in each of them (`~X~` in `locales/*.tsv`), written by `tools/make_hotkeys.py` (the same tool as EH3D-DRILLPRO, which also writes the letters of the classic screens); Cyrillic and Greek letters are typed with that alphabet's keyboard or with the Latin key that sits in the same place (Russian, Ukrainian, Greek; Bulgarian and Serbian need their own layout). 2 tests check the menu and the parameter window in all 37 languages.

- **The pens that are off go to the server too:** a job sent to the EH3D server (`connection = server`) carries `skip_tools` along with the paths the program chose, so the server leaves the same pens out and never asks the operator for them (`app::server_route_request`). 1 test.

## [0.0.8] - 37 languages and pens that can be left out of a job

- **Room for 37 languages:** the words of the new languages are read from the files of `locales/` (the same scheme as DRILLPRO), and the list of languages scrolls.

- **Pens switched off:** the pens listed in `JobOptions::skip_tools` are left out of the routing job (`select_paths`). 1 test.

- **Tabs only on the outside, and on a single board:** the tabs of a panel are cut into the outside of each board only (the pockets and slots inside are routed whole), and a panel of one copy with tabs is cut at its tabs too.

## [0.0.7] - A table that is not flat and spoken notices

- **A table that is not flat:** with the height map of the table the cut follows its height in pieces of 10 mm, so the tool keeps the same depth into the board from one end of the table to the other; without a map nothing changes.
## [0.0.6] - Tabs for the outside of a panel, jobs that go on and the connection drop-down

- **A job can go on:** the paths already done are left out when the job is started again from where it was.
- **Outside routed with tabs:** the closed paths of a panel are cut at its tabs, so the router lifts there and the boards stay joined to the panel.
- **The connection chosen in the Config window:** a drop-down with the five ways the job reaches the machine and what each needs, applied with OK and written into the machine file (it comes with the classic screens of EH3D-DRILLPRO).
- **A blinking cursor:** the cursor of a field being edited blinks.
- **Several machines and stations at once:** with `connection = server`, `routepro --machines` lists every machine of the server, grouped by station, with what each one is doing, its job and the jobs ready; `--machine ID` sends the jobs to that machine instead of the one in the machine file.
- **The buttons answer to the pointer:** the button under the pointer lights up, and while it is pressed it sinks (it loses its shadow, goes darker and moves its letters a little); `--point COLUMN,ROW[,down]` puts the pointer there for the pictures.
## [0.0.5] - Plotter arcs and circles, DXF drawings and Gerber outlines, sounds, the machine files from a shared crate and screenshots

- **The main screen says it is ROUTEPRO:** the heading under the logo no longer reads as the name of the drilling program.
- **Screenshots in the README:** two pictures of the classic screens (the main screen and the tool data) in all the eight languages of the README.
- **The drawing of a board and its Gerber outline:** a `.DXF` drawing (lines, polylines with arcs, arcs and circles) or the outline layer of a Gerber board (`.GKO`, `.GM1`, `.GML` or a `.GBR` that calls itself the profile) is loaded as a routing path from the file window, from the command line and from ZIP archives; a Gerber layer of copper is refused with the name of the file, and the window offers the patterns `*.DXF` and `*.GKO` next to `*.PLT`.
- **Arcs, circles and scaling in the plotter files:** the HP-GL commands `AA`, `AR` and `CI` are cut into chords, and `SC` with `IP` lays the units of the file on the plotter, so the files of programs that draw circles with those commands are cut as they are drawn; the chord angle of the routing configuration decides how fine the chords are.
- **The files of the machine come from a shared crate:** the HP-GL file and the tool table are read by `eh3d-bungard-formats` of EH3D-COMMON; nothing changes for the operator.
- **Sounds when the job ends and when the machine asks for a tool:** `sound_finish` and `sound_tool_change` in the machine file are each off (the default), `default` (a tone the program makes, one for each cue) or the path of a WAV file of the operator's. The sound is played by the system (PowerShell, `afplay`, `paplay`/`aplay`/`play`) in a process of its own, so it never stops a job. It is explained in the machine file and in the guide of the configuration in the eight languages.

## [0.0.4] - Jobs in ZIP archives, an Offset window that moves the machine, file patterns and a simulation at the speed of the machine

- **The simulated job follows the clock of the machine** (every path takes the time it would take with the feeds of its tool), as in DRILLPRO.

- **A lighter debug build:** the `dev` profile keeps the file and line of a panic (`debug = "line-tables-only"`) but not the full debug symbols, so the `target` folder of a test run is about a tenth of its size.
- **The Offset window moves the real machine** and **the arrow of the file name opens a list of patterns** (`*.PLT`, `*.ZIP`, `*.*`), as in DRILLPRO.

- **Buttons that did nothing now work:** the Load button of the Tool Data and Parameter windows opens the Select File window for the tool files (`*.RTD`) or the configuration files (`*.RCF`) and loads the one chosen; Start and Panelz. without a file say so in a window.

- **Jobs packed in ZIP archives:** the Select File window goes inside a `.zip` file and shows the routing files in it; `routepro JOB.ZIP` loads the first routing file of the archive. The archive code is the shared `eh3d-archive` crate of EH3D-COMMON.

- **The build, build-test and test scripts show a live panel:** a banner with the name and version, one line per step with its time, the number of tests that passed and a summary at the end, with the whole output kept in a log file. `test.sh` and `test.bat` run only the tests and never change the version; without `tools/pretty_run.py` the scripts behave as they always did.

## [0.0.3] - The Offset teach-in, the interrupted-job question, examples and a 32-bit Windows build
- **A basic configuration and examples in every release, and Windows 32 bits:** the packages now carry the machine and tool files with every line explained in plain words, a guide to them in the eight languages, the example connection file and an `examples` folder of HP-GL files from a square to a hundred thousand points; all of it is generated by scripts in `tools/` and read back by a test. The release builds also include Windows 32 bits (not tried on a 32-bit Windows).
- **The operator's dialogs in the classic screens:** the job asks, as the original does, to confirm that the spindle may start (Attention!) and, for every tool, to put it in (Tool Change: the tool, the length of the run, the spindle, the Z speed and the stroke), with Ok and Abort on the keyboard (`Enter`, `Esc`, the letters) and the mouse. The simulation stops there too, so the whole flow can be seen without a machine. Before, a job on a real machine had no way to answer these dialogs from the classic screens (the menu-driven interface did) and would wait for ever.
- **Steps on a half step:** a position that falls exactly half way between two steps now rounds to the even step, as the original does.
- **Vacuum cleaner on the auxiliary output (optional):** `vacuum = aux` in the machine file switches the auxiliary output (latch A bit 5) on with the spindle, at its speed, and off with it. The default, `vacuum = central`, writes exactly what the original software writes on the manual machine (which never touches that bit: a relay wired to the control unit follows its spindle bits).
- **The Offset button works:** it asks "Delete old offset?" (Yes starts at home, No at the offset in the form) and opens the Offset Teach window as the original has it. The head moves in steps of 1, 10, 100 or 1000 mil (0.001 inch) with `E`/`S`/`D`/`X` (Y+, X-, X+, Y-) or the arrow keys, `R`/`C` or `PageUp`/`PageDown` for Z, `1`-`4` for the step, and the mouse on every button. The position is shown in mm and Z as the depth left. **Ok** writes the position into the Offset fields of the main screen. **Teach** starts the Teach-In mode: positions are relative to the point where it was pressed, `+ Pos` records the head position, `- Pos` takes the last one back, `Mod` puts the last one where the head is, and Ok asks "Write Teach-In file?" and writes `TEACH.NCD` (a drill file this program reads). Screens checked against the original.
- **Esc during the job asks what next:** as the original does, `Esc` while drilling or routing opens INTERRUPTED / What next? with Cont. and Abort (keys `Enter`/`C` and `Esc`/`A`, or the mouse). The job waits, with the machine still, until the operator answers; Abort stops it and brings the form back. Before the first move (homing) `Esc` still stops at once.
- **The mouse wheel** scrolls the file list (window and console).
- **The percentage** of the job window counts the holes done, as the original does.
- **Moving through the folders of the computer:** the Select File dialog lists the files, then the folders, then `..\` last, as the original does; it works from the absolute folder (a folder written as `.` could not go up before), shows the drives as `[-C-]` entries on Windows, hides dotted files, ends a long name with `~`, and tells when a folder cannot be opened. A path written in the name field (`D:\jobs\*.NCD`, `..\other`, `C:\`) goes to its folder and takes the rest as the pattern or the file; the name field takes a path of any length. The mouse wheel scrolls the list.
- **The form drives the job:** the vectors `from` and `to` choose the holes (or paths) that are done, the clip leaves out the ones that end outside the working area (counted), and the Panelization dialog's Ok repeats the job over the copies, a tool at a time so that there is one tool change; the copies are `board - spacing` apart, as the original's count works out.
- **The job window shows the job:** the position, the tool, its stroke, the speeds, the count and the drilled depth follow the planned job (the values are the planned ones, not read from the machine).
- **Enter walks the form:** accepting a field goes on to the next one, as in the original.
## [0.0.2] - The classic screens, the mouse, the real files and a console version

- **Console version:** `routepro-console` draws the same screens in a terminal, with the keyboard and the mouse, and needs no window system: it runs over SSH, on a text console and on an old PC, in the MS-DOS spirit of the original. The terminal must be 80 columns by 25 rows or larger; a larger one shows the screen in the middle.
- **Packages:** the release carries, for Windows, Linux and macOS (Apple silicon and Intel), the program with its window and the console version, each with its SHA-256.
- **One command line:** the window and the console read the same options (`--lang`, `--data`, `--connection`, `--modern`, `--dump`).
- **Classic screens (the default):** the screens of the MS-DOS routing program (main form, Parameter with the chord angle, the routing Tool Data table with depth, iterations and both feeds, Select File, Panelization, Quit and the homing window), shared with DRILLPRO through its `classic` front end, in eight languages. `--modern` starts the menu-driven interface as before.
- **Machine file:** `ROUTEPRO.RCF` is read with its own layout (the chord angle where the drilling program keeps its sorting), so the speeds, ramps and corrections of the file are used.
- **Editing and the mouse:** every field takes typing, `Backspace`, `Delete`, `Home`, `End` and the arrow keys (the first key typed replaces the whole value), `Tab` and `Shift+Tab` move between fields, `Enter` accepts and `Esc` cancels. Every field, button, radio button, list entry and dialog button answers to the mouse; a double click opens a file.
- **A window that scales:** it can be maximized or resized; the screen grows from 640x400 up to any larger size (480p, 720p, 1080p and everything between) keeping its proportions, and clicks follow the scaling.
- **Real files:** the Parameter dialog edits the machine configuration and writes it back to the real file (the old one stays as `.BAK`, every comment and reserved line is kept), reloads it, and holds the language; Tool Data edits the tool table and saves it; Select File filters with patterns (`*.NCD`, `T*.PLT`, ...) and lists a folder of any size in pages; the program starts in the folder the configuration names; leaving offers to save the changed settings. Without `--data` the files are looked for in the current folder, the folder of the program and the user's configuration folder.
- **About:** the program, its version, licence and source, and the Bungard machines it knows: CCD and CCD/2 with manual tool change (MTC) supported, with automatic tool changer (ATC) not yet, tried on a CCD MTC only, and a note that the project is independent of Bungard Elektronik.
- **The layout of the README is checked in the CI:** the validator runs `tools/universal_readme_check.py` and lists, as a warning, what differs from the universal layout of the README.

## [0.0.1] - First version: file readers, job planning, text-mode interface and a simulated machine

- **HP-GL reader:** `.PLT` plot files with `IN`, `SP`, `PU`, `PD`, `PA` and `PR`; any other command is counted and ignored. The tool table (`.RTD`: depth, passes, feeds in XY and Z, spindle speed) and the machine configuration (`.RCF`).
- **Path planner:** every path becomes a rapid move to its start and, for each pass, a plunge, the cut along the path and a lift; the depth is split evenly across the passes and the tool ends at the surface.
- **Interface:** an 80x25 text-mode screen with CGA colours, menus, a file dialog and a path view, in eight languages, shared with EH3D-DRILLPRO.
- **Protocol library (`eh3d-routepro-protocol`):** re-exports the protocol library of EH3D-DRILLPRO and adds the routing plan.
- **Simulator:** the whole job runs to the end without hardware.
- **Real machine:** a machine file (`machine.cfg`, shared by DRILLPRO and ROUTEPRO) chooses the simulator, the computer's serial port, a USB serial adapter or the EH3D-NODE-BUNGARD; every tuning value lives in it. `Esc` stops a routing job and switches the drivers off, and a red banner says the machine is real.
- **Reference run:** Z, X and Y to their limit switches with the control unit's "all home" line read once the last search has gone out (reading it in the middle of the stream made the Y motor lose steps on the CH340), a short unstick move when parked, a Z search that covers the whole travel (`z_search_steps`) and a smooth calibration jump. Tried on a Bungard CCD MTC; the CCD/2 MTC is driven the same way and has not been tried. Spindle and vacuum outputs have not been tried; the two ATC models are not covered.
- **Spindle of the node:** `spindle = node` in the machine file makes the job ask the EH3D-NODE-BUNGARD for the spindle (a variable-frequency drive on the node's own outputs, any speed up to the node's maximum) instead of writing the control unit's spindle bits; the spindle is stopped on any stop. The node link also reads the machine's lamps and can ask the node to drop the rest of a search as soon as an axis is home.
- **Server connection:** `connection = server` sends the routing job to the EH3D-SERVER, which plans it with the constants of the machine, runs it through the machine's node and tells the program how it goes; the program shows the progress, answers the dialogs and can stop the job, and closing it does not stop the job.
- **Steady motion:** moves go out as one continuous stream paced by the adapter's UART, Z moves byte by byte.
- **Documentation:** protocol notes, the connection guide with the CH340 findings, and a machine file example with every value.
- 21 tests, `cargo clippy -D warnings` and `cargo fmt --check` in CI on Linux and Windows, and a repository check of the manifest, the versions, the changelog and the eight README files.
- **Ready-made packages for Windows, Linux and macOS:** the `Release binaries` workflow builds the program with its window for Windows (zip), Linux (tar.gz; X11 and Wayland) and macOS (Apple silicon and Intel, tar.gz), each package with its SHA-256, and the release carries them.
