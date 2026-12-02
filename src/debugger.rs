use serde::{Deserialize, Serialize};
use serde_json::json;
use serde_json::{Map, Value};
use trcode_plugin_api::{DebugConfig, FromPlugin, Plugin, ToPlugin};

/// What the plugin keeps from the first call for the second: the editor hands it back.
#[derive(Debug, Serialize, Deserialize)]
struct State {
    /// The file to run, as a whole path.
    program: String,
    /// The folder it runs in, as a whole path.
    cwd: String,
    /// Arguments of the program, from the run configuration the editor was told of (the
    /// `[[debug]]` entry of `.trcode/launch.toml` for the file), when there is one.
    #[serde(default)]
    args: Vec<String>,
    /// Variables as `NAME=value`, from the same.
    #[serde(default)]
    env: Vec<String>,
}

#[derive(Debug, Default)]
pub struct PythonDebug;

impl Plugin for PythonDebug {
    fn handle(&mut self, message: ToPlugin) -> Vec<FromPlugin> {
        match message {
            ToPlugin::DebugPrepare {
                request,
                file,
                root,
                platform,
                config,
                ..
            } => vec![prepare(request, &file, &root, &platform, config.as_deref())],
            ToPlugin::DebugLaunch { request, state } => vec![launch(request, &state)],
            _ => Vec::new(),
        }
    }
}

fn failed(request: u64, message: impl Into<String>) -> FromPlugin {
    FromPlugin::DebugFailed {
        request,
        message: message.into(),
    }
}

/// The first call: there is nothing to build, the file in front is the program.
fn prepare(
    request: u64,
    file: &str,
    root: &str,
    platform: &str,
    config: Option<&DebugConfig>,
) -> FromPlugin {
    if file.is_empty() {
        return failed(
            request,
            "nothing to debug: the file in front has no name (save it first) or is not in the project",
        );
    }
    if root.is_empty() {
        return failed(request, "the editor did not say where the project is");
    }
    let state = State {
        program: join(root, file, platform),
        cwd: folder_of(root, config),
        args: config.map(|config| config.args.clone()).unwrap_or_default(),
        env: config.map(|config| config.env.clone()).unwrap_or_default(),
    };
    FromPlugin::DebugBuild {
        request,
        build: None,
        state: json!(state).to_string(),
    }
}

/// The second call: the settings `debugpy` is started with.
fn launch(request: u64, state: &str) -> FromPlugin {
    let Ok(state) = serde_json::from_str::<State>(state) else {
        return failed(
            request,
            "the editor handed back what the plugin did not give it",
        );
    };
    let mut settings = json!({
        "program": state.program,
        "args": state.args,
        "cwd": state.cwd,
        // debugpy asks the editor to start the program in its terminal tab, so it can be typed to.
        "console": "integratedTerminal",
        "stopOnEntry": false,
        // Stops in the code of the project, not in the libraries it calls.
        "justMyCode": true,
    });
    if !state.env.is_empty() {
        settings["env"] = Value::Object(variables(&state.env));
    }
    FromPlugin::DebugSettings {
        request,
        settings: settings.to_string(),
    }
}

/// The folder the program runs in: the one the run configuration names, or else the project's.
fn folder_of(root: &str, config: Option<&DebugConfig>) -> String {
    match config.map(|config| config.cwd.as_str()) {
        Some(cwd) if !cwd.is_empty() => cwd.to_owned(),
        _ => root.to_owned(),
    }
}

/// `NAME=value` pairs as the object the adapter takes.
fn variables(pairs: &[String]) -> Map<String, Value> {
    pairs
        .iter()
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (name.to_owned(), Value::String(value.to_owned())))
        .collect()
}

/// `file` (from the root, with `/`) as a whole path under `root`, with the separator of the
/// system the editor runs on.
fn join(root: &str, file: &str, platform: &str) -> String {
    let windows = platform.starts_with("windows");
    let separator = if windows { '\\' } else { '/' };
    let mut path = root.trim_end_matches(['/', '\\']).to_owned();
    for part in file.split('/').filter(|part| !part.is_empty()) {
        path.push(separator);
        path.push_str(part);
    }
    path
}
