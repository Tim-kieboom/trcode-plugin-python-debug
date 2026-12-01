use serde::{Deserialize, Serialize};
use serde_json::json;
use trcode_plugin_api::{FromPlugin, Plugin, ToPlugin};

/// What the plugin keeps from the first call for the second: the editor hands it back.
#[derive(Debug, Serialize, Deserialize)]
struct State {
    /// The file to run, as a whole path.
    program: String,
    /// The folder it runs in, as a whole path.
    cwd: String,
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
                ..
            } => vec![prepare(request, &file, &root, &platform)],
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
fn prepare(request: u64, file: &str, root: &str, platform: &str) -> FromPlugin {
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
        cwd: root.to_owned(),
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
    let settings = json!({
        "program": state.program,
        "args": [],
        "cwd": state.cwd,
        // debugpy asks the editor to start the program in its terminal tab, so it can be typed to.
        "console": "integratedTerminal",
        "stopOnEntry": false,
        // Stops in the code of the project, not in the libraries it calls.
        "justMyCode": true,
    });
    FromPlugin::DebugSettings {
        request,
        settings: settings.to_string(),
    }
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
