//! #5886: a fixture that moves after generation changes the operation's
//! state, warning count and status banner without a regeneration, and an
//! unchanged document judges nothing again.
//! Gate map: covers ui::state (live_warnings), ui::operation_state,
//! ui::egui_app::op_page (status_text) and egui_app::panes (browser rows).
//! Provenance: our own tests; no HSMWorks material involved.

use std::sync::Arc;

use camcraft_app::commands::{AddTool, CreateOperation, GenerateOperation, SetStock, TagFixture};
use camcraft_app::geometry::{IDENTITY_Q, Point3, cube};
use camcraft_app::model;
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use flecs_ecs::prelude::Entity;

use crate::egui_app::layout::Tone;
use crate::egui_app::op_page;
use crate::egui_app::panes;
use crate::operation_state::{OperationState, Word};
use crate::state::{CommandKind, State};

/// A face at clearance Z25 over a 40 x 40 x 10 block, generated with
/// "Clamp1" (far off every move) `top` mm high.
fn faced(top: f64) -> (State, Entity) {
    let mut state = State::new();
    let w = &state.world;
    let h = &mut state.history;
    let at = Location { pos: Point3::new(60.0, 40.0, 0.0), rot: IDENTITY_Q };
    h.execute(w, SetStock::new(w, StockShape::Box { dx: 40.0, dy: 40.0, dz: 10.0 }, at).expect("stock"));
    let t = catalog().into_iter().find(|(n, _)| *n == "EM-0400-2FL").map(|(_, t)| t).expect("catalog");
    h.execute(w, AddTool::new(w, "EM-0400-2FL", t).expect("tool"));
    let clamp = model::spawn(w, "Clamp1");
    model::set_facets(w, &clamp, cube(Point3::new(150.0, 150.0, 0.0), Point3::new(160.0, 160.0, top)).facets.to_vec().into());
    model::set_rev(w, &clamp, 1);
    h.execute(w, TagFixture::new(w, "Clamp1", None).expect("tagged"));
    let face = OpParams::Face {
        holes: Default::default(),
        tilt: None,
        blend_radius: None,
        blend_turns: false,
        stepover: 3.0,
        clearance_z: Height::fixed(25.0),
        cut_z: Height::fixed(9.0),
        top_z: None,
        stepdown: None,
        feed: 1200.0,
        plunge_feed: 300.0,
        climb: true,
        picks: Default::default(),
    };
    h.execute(w, CreateOperation::new(w, "Face1", "EM-0400-2FL", SrcRef::Stock, face).expect("create"));
    h.execute(w, GenerateOperation::new(w, "Face1").expect("generate"));
    let e = model::find_by_name(w, "Face1").expect("op");
    (state, e)
}

/// The Fixtures page's Apply, through the command queue.
fn move_clamp(state: &mut State, z: f64) {
    let name = "Clamp1".to_owned();
    state.pending.push_back(CommandKind::MoveFixture { name, pos: [0.0, 0.0, z], roll_deg: 0.0, pitch_deg: 0.0, yaw_deg: 0.0 });
    state.drain_actions();
}

fn assert_refused(state: &State, e: &Entity) {
    let os = OperationState::of(state, e);
    assert_eq!((os.word, os.warnings, os.refusing), (Word::PostRefused, 1, 1), "{os:?}");
    let (line, tone, details) = op_page::status_text(state, "Face1");
    assert!(line.starts_with("Post refused") && line.ends_with("1 warning"), "{line}");
    assert_eq!(tone, Tone::Error);
    assert!(details.iter().any(|d| d.contains("under the fixture top at Z30.000")), "{details:?}");
    assert_eq!(details.last().map(String::as_str), Some("1 of 1 warnings stop the post"));
    let (rows, _) = panes::browser_rows(state);
    let row = rows.iter().find(|r| r.label == "Face1").expect("the op row");
    assert!(row.suffix.contains("1 warning"), "{}", row.suffix);
    assert!(row.state.as_ref().is_some_and(|s| s.word.contains("refused")), "the row's state word");
}

fn assert_clear(state: &State, e: &Entity) {
    let os = OperationState::of(state, e);
    assert_eq!((os.word, os.warnings, os.refusing), (Word::UpToDate, 0, 0), "{os:?}");
    let (line, tone, details) = op_page::status_text(state, "Face1");
    assert!(line.starts_with("OK"), "{line}");
    assert_eq!(tone, Tone::Ok);
    assert!(details.is_empty(), "{details:?}");
}

#[test]
fn raising_a_clamp_after_generation_refuses_and_undo_clears() {
    let (mut state, e) = faced(20.0);
    assert_clear(&state, &e);
    move_clamp(&mut state, 10.0);
    assert_refused(&state, &e);
    state.pending.push_back(CommandKind::Undo);
    state.drain_actions();
    assert_clear(&state, &e);
}

#[test]
fn lowering_a_clamp_that_warned_at_generation_clears_the_surfaces() {
    let (mut state, e) = faced(30.0);
    assert_refused(&state, &e);
    move_clamp(&mut state, -10.0);
    assert_clear(&state, &e);
    // The record of the generation stays: only the reading is live.
    let cached = model::toolpath_of(&state.world, &e).expect("cached path");
    assert_eq!(cached.warnings.len(), 1);
}

#[test]
fn an_unchanged_document_is_not_judged_again() {
    let (mut state, e) = faced(20.0);
    let first = state.live_warnings(&e);
    assert!(Arc::ptr_eq(&first, &state.live_warnings(&e)), "a still frame reads the kept answer");
    move_clamp(&mut state, 10.0);
    let moved = state.live_warnings(&e);
    assert!(!Arc::ptr_eq(&first, &moved));
    assert!(Arc::ptr_eq(&moved, &state.live_warnings(&e)));
}
