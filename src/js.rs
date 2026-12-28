pub mod helper;

use deno_core::{Extension, JsRuntime, RuntimeOptions};
use serde::Serialize;

/// Initialize the V8 platform.
///
/// Must be called before the Tokio runtime starts: V8 requires every thread that runs
/// an isolate to descend from the thread that initialized the platform.
pub fn init_platform() {
    JsRuntime::init_platform(None);
}

pub fn prepare_js_runtime(mut extra_extensions: Vec<Extension>) -> anyhow::Result<JsRuntime> {
    let mut extensions = Vec::with_capacity(1 + extra_extensions.len());

    extensions.push(helper::checkpoint_common::init());
    extensions.append(&mut extra_extensions);

    let options = RuntimeOptions {
        extensions,
        ..Default::default()
    };
    let mut js_runtime = JsRuntime::new(options);

    // Set up context
    js_runtime.execute_script("<checkpoint>", include_str!("js/runtime.js"))?;

    Ok(js_runtime)
}

pub fn eval<T>(js_runtime: &mut JsRuntime, code: &'static str) -> anyhow::Result<T>
where
    for<'a> T: serde::Deserialize<'a>,
{
    let global = js_runtime.execute_script("<checkpoint>", code)?;
    deno_core::scope!(scope, js_runtime);
    let local = deno_core::v8::Local::new(scope, global);
    Ok(serde_v8::from_v8::<T>(scope, local)?)
}

pub fn set_context<T>(
    js_runtime: &mut JsRuntime,
    key: &'static str,
    value: &T,
) -> anyhow::Result<()>
where
    T: Serialize,
{
    js_runtime.execute_script(
        "<checkpoint>",
        format!(
            "globalThis.__checkpoint_context[\"{}\"]={};",
            key,
            serde_json::to_string(value)?
        ),
    )?;
    Ok(())
}
