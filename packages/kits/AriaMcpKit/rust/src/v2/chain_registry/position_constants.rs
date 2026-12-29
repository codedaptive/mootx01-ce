//! The chain position constants. They share one file because they are one
//! family: each names a slot in the transform, ingress or egress chain, and
//! the slots are read together to see the order the concerns run in.

// MARK: - Position constants

/// Transform position 1: used by the mode concern to strip the `mode` global
/// modifier and inject the sticky recall `answer` arg before decode.
///
/// The transform phase runs before `AriaSurfaceDecoder` so a hook can remove
/// or add a key before the strict decoder sees the arguments.  The mode concern
/// occupies this position in production via `aria_v2_pre_decode_registrations`.
pub const TRANSFORM_RESERVED: i32 = 1;

/// Mode concern reads the call-local declaration at ingress position 5.
///
/// Returns the `unknown_hint` text as per-concern ingress state so the mode
/// egress hook at position 20 can append the hint without re-reading mutex state.
pub const INGRESS_MODE: i32 = 5;

/// Ingress (record) position for the session-accounting (coaching) concern.
///
/// Counting runs here because a refused or decode-failed call is not a call.
/// The transform phase runs before decode and must not advance the counter.
pub const INGRESS_COACHING: i32 = 10;

/// Egress position 1 is the exit-gate slot, reserved for HammerGuard.
///
/// No production registration uses this slot.  The test
/// `gate1_production_registrations_leave_egress_slot1_unoccupied` proves the
/// production registrations leave the slot free and that a gate placed there
/// halts the egress chain with its own payload.
pub const EGRESS_GATE_RESERVED: i32 = 1;

/// Coaching hint and periodic-block transform run at egress position 10.
pub const EGRESS_COACHING: i32 = 10;

/// Mode hint egress runs at position 20, after the coaching hint at position 10.
///
/// Appends an `unknown_hint` line when the transform phase parsed a mode
/// declaration whose name or variant is not recognised.  Recognised modes
/// (e.g. `Recall=Auto`) produce no hint here.
pub const EGRESS_MODE: i32 = 20;
