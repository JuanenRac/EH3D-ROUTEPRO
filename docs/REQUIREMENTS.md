# EH3D-ROUTEPRO: requirements

This register is the single source of the state of each capability: `STATUS.md` and the README files cite it and never state a state that it does not. A state is one of `planned`, `prototype`, `implemented` and `validated`. `validated` means that a person has run the capability on a real machine and the evidence of the manifest says `bench` or `field`; nothing here is validated, because a whole routing job has never run on a machine; only the serial protocol it shares with the drilling program has moved a real Bungard machine, and that evidence belongs to that program.

The register has 53 requirements: 42 implemented, 7 prototype, 4 planned and 0 validated. By progress: 42 done, 7 partial, 0 pending and 4 blocked. High coverage is not proof of correctness, so each row says how it is checked: the test that names it, and what it shows.

## How to read the register

* **ID:** `RPRO-NNN`, never reused and never renumbered; a new capability takes the next number.
* **State:** `implemented` is code that is complete and tested on a computer, `prototype` is part of the capability, `planned` is not written.
* **Progress:** `done`, `partial`, `pending` (can be written without hardware) or `blocked` (waits for hardware or for another program of the suite).
* **Evidence:** `simulator` when the test runs against the simulator of the machine, which receives the same bytes that a real machine would, `host-test` when it checks a calculation, a reader or a screen-less piece, `none` when nothing is written yet.
* **Test:** the acceptance criterion: `file::name` is the test `name` of `tests/file.rs`; a name with a slash, such as `protocol/tests/file::name` or `src/file::name`, is the path from the root without the extension. The test must exist. For a capability that is not written the cell says `planned:` and the name of the test that will show it; the day that test exists, the row must change.
* **Limits:** what is not done or not proven; a row that is `partial` or `blocked` always says it.

The check is `tests/reqs.rs`: it reads this table, finds each test and fails when a state, a test or a count does not agree.

## Reading the plot

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| RPRO-001 | A plot is measured and a rectangle of 300 by 200 mm is read as such. | implemented | done | host-test | `routepro::measure_plot_is_a_300_by_200_mm_rectangle` | - |
| RPRO-002 | Pen-up moves split a polyline, and absolute and relative moves are both read. | implemented | done | host-test | `routepro::pen_up_moves_split_polylines` | - |
| RPRO-003 | Each pen selects a tool. | implemented | done | host-test | `routepro::pens_select_the_tool` | - |
| RPRO-004 | A command that is not understood is counted and ignored, never fatal. | implemented | done | host-test | `routepro::unknown_commands_are_counted_not_fatal` | - |
| RPRO-005 | Every sample plot of the repository is read. | implemented | done | host-test | `routepro::every_real_plt_file_parses` | Only small files written for the tests and the examples of the release; no plot of a real design. |
| RPRO-006 | A plot with an absurd number is turned down with its line. | implemented | done | host-test | `src/app::a_plot_with_an_absurd_number_is_turned_down_with_its_line` | - |
| RPRO-007 | A drawing with a line that never ends, or that is not text, is turned down. | implemented | done | host-test | `src/app::a_drawing_with_a_line_that_never_ends_or_not_text_is_turned_down` | - |
| RPRO-008 | Every example and test plot is inside the limits, and a plot is judged by the line the problem is on. | implemented | done | host-test | `input_limits::every_example_and_every_test_plot_is_inside_the_limits` | - |
| RPRO-009 | A DXF drawing and the outline of a Gerber board load as routing paths. | implemented | done | host-test | `routepro::a_dxf_drawing_and_a_gerber_outline_load_as_routing_paths` | - |
| RPRO-010 | The first routing file of an archive loads. | implemented | done | host-test | `classic_zip::the_first_routing_file_of_an_archive_loads` | - |

## Planning the cut

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| RPRO-011 | A plan returns the tool to the surface and reaches the end. | implemented | done | host-test | `protocol/tests/route::a_plan_returns_the_tool_to_the_surface_and_reaches_the_end` | - |
| RPRO-012 | The tool reaches exactly the depth asked going down and comes back up. | implemented | done | host-test | `protocol/tests/route::the_tool_reaches_exactly_the_depth_asked_going_down_and_comes_back_up` | - |
| RPRO-013 | Every pass goes a part of the depth deeper and the last one is the whole depth. | implemented | done | host-test | `protocol/tests/route_more::every_pass_goes_a_part_of_the_depth_deeper_and_the_last_one_is_the_whole_depth` | - |
| RPRO-014 | A number of passes that is not believable is bounded and not planned for ever. | implemented | done | host-test | `protocol/tests/route_more::a_number_of_passes_that_is_not_believable_is_bounded_and_not_planned_for_ever` | - |
| RPRO-015 | The parameters of a tool are checked before a plan is made. | implemented | done | host-test | `protocol/tests/route_more::the_parameters_of_a_tool_are_checked_before_a_plan_is_made` | - |
| RPRO-016 | The plan is the same every time. | implemented | done | host-test | `protocol/tests/route_more::the_plan_is_the_same_every_time` | - |
| RPRO-017 | Whatever the path, the tool never rises above where it began and ends there. | implemented | done | host-test | `protocol/tests/route_property::whatever_the_path_the_tool_never_rises_above_where_it_began_and_ends_there` | Seeded generation, not a continuous fuzzer. |
| RPRO-018 | Routing goes through the safety gate of the protocol. | implemented | done | host-test | `protocol/tests/route::routing_goes_through_the_safety_gate` | The gate is a function of the protocol; no machine was behind it. |
| RPRO-019 | On a tilted table the depth of the levelled plan follows it along the path. | implemented | done | host-test | `protocol/tests/route_more::a_tilted_table_makes_the_depth_follow_it_along_the_path` | - |
| RPRO-020 | A table much higher than the depth never lifts the tool over the travel height. | implemented | done | host-test | `protocol/tests/route_more::a_table_much_higher_than_the_depth_never_lifts_the_tool_over_the_travel_height` | - |
| RPRO-021 | The plan of each sample file is the stored one. | implemented | done | host-test | `plan_golden::the_plan_of_each_sample_file_is_the_stored_one` | - |

## Running the job

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| RPRO-022 | The job runs on the machine and the head comes back to the origin. | prototype | partial | simulator | `route_job::the_job_runs_on_the_machine_and_the_head_comes_back_to_the_origin` | The test runs on the simulator; a whole job has been run on a real machine, and the return to the origin there is not declared. |
| RPRO-023 | A tool with settings the planner cannot use refuses the job naming its pen. | implemented | done | simulator | `route_job::a_tool_with_settings_the_planner_cannot_use_refuses_the_job_naming_its_pen` | - |
| RPRO-024 | By hand, the router stops the spindle before asking for the next cutter and starts it after. | prototype | partial | simulator | `route_job::by_hand_the_router_stops_the_spindle_before_asking_for_the_next_cutter_and_starts_it_after` | The spindle output is not declared as tested on a real machine. |
| RPRO-025 | With the changer the operator is never asked for a tool. | implemented | done | simulator | `route_job::on_a_machine_with_the_changer_the_operator_is_never_asked_for_a_tool` | - |
| RPRO-026 | The head never cuts outside the work area whatever the places of the tools. | implemented | done | simulator | `route_positions::the_head_never_cuts_outside_the_work_area_whatever_the_places_of_the_tools` | - |
| RPRO-027 | A routing job that follows a drilling job takes the chuck from the place of the last drill. | implemented | done | simulator | `route_positions::a_routing_job_that_follows_a_drilling_job_takes_the_chuck_from_the_place_of_the_last_drill` | - |
| RPRO-028 | The pens switched off and the paths outside the working area are left out. | implemented | done | simulator | `job_options::the_pens_switched_off_are_left_out_of_the_job` | - |
| RPRO-029 | A job that goes on leaves out the paths already done. | implemented | done | simulator | `job_options::a_job_that_goes_on_leaves_out_the_paths_already_done` | - |
| RPRO-030 | The outside of a panel is cut at its tabs. | implemented | done | simulator | `job_options::the_outside_of_a_panel_is_cut_at_its_tabs` | - |

## Server and screens

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| RPRO-031 | The rack of a routing request is one that the server accepts and reads back. | prototype | partial | host-test | `server_contract::the_rack_of_a_routing_request_is_one_the_server_accepts_and_reads_back` | Checked against the contract of the server, not against a running server. |
| RPRO-032 | A rack the server would refuse is refused before the job is planned. | implemented | done | host-test | `src/app::a_rack_the_server_would_refuse_is_refused_before_the_job_is_planned` | - |
| RPRO-033 | The demo sends the very bytes of the plan of the machine. | implemented | done | simulator | `src/app::the_demo_sends_the_very_bytes_of_the_plan_of_the_machine` | - |
| RPRO-034 | The main screen matches the stored image of the original cell by cell. | prototype | partial | host-test | `classic_golden::main_screen_matches_the_original` | Compared with stored images, not with the original program on a screen. |
| RPRO-035 | The hot letters of the menu are unique in each of the eight languages. | implemented | done | host-test | `classic::menu_hot_letters_are_unique_in_the_eight_languages` | - |
| RPRO-036 | Every language draws every screen. | implemented | done | host-test | `routepro::every_language_renders_every_screen` | - |
| RPRO-037 | The chord angle is edited and saved to the real file, and zero is refused. | implemented | done | host-test | `classic_interaction::a_zero_chord_angle_is_refused` | - |
| RPRO-038 | The basic configuration is rewritten without losing its explanations. | implemented | done | host-test | `release_files::the_basic_configuration_is_rewritten_without_losing_its_explanations` | - |

## Not written yet

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| RPRO-039 | A whole routing job runs on a real Bungard machine and the board is cut. | planned | blocked | none | `planned:real_job::a_whole_routing_job_runs_on_a_real_machine` | A whole routing job has been run on a Bungard CCD machine; it is not recorded as bench evidence, and the cut board is not declared. |
| RPRO-040 | The spindle and the vacuum are switched on a real machine by the job. | planned | blocked | none | `planned:real_outputs::the_spindle_and_the_vacuum_are_switched_on_a_real_machine` | Needs a machine. |
| RPRO-041 | The steps per millimetre are measured on a real machine and match the machine file. | planned | blocked | none | `planned:real_steps::the_steps_per_millimetre_match_a_measured_machine` | Needs a machine and a measure. |
| RPRO-042 | The job goes through a running server to a machine. | planned | blocked | none | `planned:real_server::a_job_goes_through_a_running_server_to_a_machine` | Needs the server and a machine. |
| RPRO-043 | Closed paths are offset by the radius of the cutter the machine file gives (`cutter_mm`), outlines outwards and cut-outs inwards, and a cutter that does not fit, a path that crosses itself or two closed paths closer than the cutter refuse the job. | implemented | done | host-test | `route_job::the_cut_is_offset_by_the_radius_of_the_cutter` | Off unless the diameter is given; open paths stay as drawn; no part has been cut and measured. |

## The project of the suite

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| RPRO-044 | The outline layers are read from the job of a `.eh3d` project and each plan is kept in the branch `routepro/` only. | implemented | done | host-test | `project::plan_keeps_a_plan_for_each_outline_layer_in_its_own_branch_only` | Invented files; no job of a real board. The plan is a text, not a file for the machine. |
| RPRO-045 | A job that changes makes the plans out of date, and a refusal writes nothing. | implemented | done | host-test | `project::a_job_that_changes_makes_the_plans_out_of_date_and_a_refusal_writes_nothing` | - |
| RPRO-046 | The screens open the first outline layer of a project, say when its plans are out of date and keep its plan with `Ctrl+S`. | prototype | partial | host-test | `project::the_screens_open_the_first_outline_layer_and_keep_its_plan` | Tested without a screen; only the first outline layer of the job is opened; no person has tried it. |
| RPRO-047 | The screens ask before a write that would remove a signature of the project and write nothing unless it is agreed. | implemented | done | host-test | `project::the_classic_screen_asks_before_removing_a_signature` | The screens are tested without a window; no person has tried them. |
| RPRO-048 | A height map that would lift or lower Z by more than `level_max_lift_mm` of the machine file anywhere along the paths refuses the job, naming the point. | implemented | done | host-test | `route_job::a_height_map_that_asks_for_more_than_the_limit_refuses_the_job_naming_the_point` | - |
| RPRO-049 | A point at the end of the numbers does not wrap round to the other side when a panel or the offset of the machine moves it: it stays at the end and falls outside the area. | implemented | done | host-test | `job_options::a_point_at_the_end_of_the_numbers_stays_there_when_the_panel_moves_it_and_is_left_out_of_the_area` | Calculated on a computer; no machine was moved. |
| RPRO-050 | The height of a path is told point by point (the depth of the tool and the table), with no height where the map cannot say. | implemented | done | host-test | `route_job::the_height_of_a_path_follows_the_table_between_its_points_and_says_where_it_is_not_known` | Calculated on a computer; no machine was moved. |
| RPRO-051 | A job on the server is sent, started, followed and counted by the paths the server has done. | prototype | partial | host-test | `server_job::a_job_is_sent_started_followed_and_counted_by_the_paths_the_server_has_done` | Against a stand-in server; no running server or machine. |
| RPRO-052 | A job on the server stays followed and can be stopped while the server is busy or refuses, and a stop pressed while the job is made never starts it. | prototype | partial | host-test | `server_job::a_cancel_that_is_refused_stops_the_machine_and_is_asked_again` | Against a stand-in server; no running server or machine. |
| RPRO-053 | A program that was not set to the server asks it nothing. | implemented | done | host-test | `server_job::a_program_that_was_not_set_to_the_server_asks_it_nothing` | - |
