//! JS common helper functions

use deno_core::op2;
use json_patch::Patch;

deno_core::extension!(
    checkpoint_common,
    ops = [ops_print, ops_jsonpatch_diff, ops_json_clone],
);

/// JS helper function to debug-print JS value with JSON format
#[op2]
fn ops_print(#[serde] v: serde_json::Value) {
    tracing::info!(
        "debug print fron JS code: {}",
        serde_json::to_string(&v).expect("failed to serialize JSON value"),
    );
}

/// JS helper function to generate jsonpatch with diff of two table
#[op2]
#[serde]
fn ops_jsonpatch_diff(#[serde] v1: serde_json::Value, #[serde] v2: serde_json::Value) -> Patch {
    json_patch::diff(&v1, &v2)
}

/// JS helper function to clone object as JSON value
#[op2]
#[serde]
fn ops_json_clone(#[serde] value: serde_json::Value) -> serde_json::Value {
    value
}
