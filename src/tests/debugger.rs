use serde_json::{Value, json};
use trcode_plugin_api::{DebugConfig, FromPlugin, Plugin, ToPlugin};

use crate::PythonDebug;

fn prepare(file: &str, root: &str, platform: &str) -> FromPlugin {
    let mut answers = PythonDebug.handle(ToPlugin::DebugPrepare {
        request: 3,
        file: file.to_owned(),
        root: root.to_owned(),
        platform: platform.to_owned(),
        config: None,
    });
    assert_eq!(answers.len(), 1);
    answers.remove(0)
}

fn prepare_with(file: &str, config: DebugConfig) -> FromPlugin {
    let mut answers = PythonDebug.handle(ToPlugin::DebugPrepare {
        request: 3,
        file: file.to_owned(),
        root: "/p".to_owned(),
        platform: "linux-x86_64".to_owned(),
        config: Some(Box::new(config)),
    });
    assert_eq!(answers.len(), 1);
    answers.remove(0)
}

fn state_of(answer: FromPlugin) -> String {
    match answer {
        FromPlugin::DebugBuild {
            request,
            build: None,
            state,
        } => {
            assert_eq!(request, 3);
            state
        }
        other => panic!("not a build of nothing: {other:?}"),
    }
}

fn settings_of(state: &str) -> Value {
    let answers = PythonDebug.handle(ToPlugin::DebugLaunch {
        request: 4,
        state: state.to_owned(),
    });
    let [FromPlugin::DebugSettings { request, settings }] = answers.as_slice() else {
        panic!("{answers:?}");
    };
    assert_eq!(*request, 4);
    serde_json::from_str(settings).unwrap()
}

#[test]
fn a_python_file_needs_no_build() {
    let answer = prepare("tools/run.py", "/p", "linux-x86_64");

    assert!(matches!(answer, FromPlugin::DebugBuild { build: None, .. }));
}

#[test]
fn the_file_runs_by_its_whole_path_in_the_project_folder_under_debugpy() {
    let state = state_of(prepare("tools/run.py", "/p", "linux-x86_64"));

    let settings = settings_of(&state);

    assert_eq!(settings["program"], "/p/tools/run.py");
    assert_eq!(settings["cwd"], "/p");
    assert_eq!(settings["args"], json!([]));
    assert_eq!(settings["console"], "integratedTerminal");
    assert_eq!(settings["stopOnEntry"], false);
    assert_eq!(settings["justMyCode"], true);
    assert_eq!(settings.as_object().unwrap().len(), 6);
}

#[test]
fn a_root_with_a_slash_at_its_end_is_not_doubled() {
    let state = state_of(prepare("a.py", "/p/", "macos-aarch64"));

    assert_eq!(settings_of(&state)["program"], "/p/a.py");
}

#[test]
fn on_windows_the_path_has_backslashes() {
    let state = state_of(prepare("tools/run.py", "C:\\p", "windows-x86_64"));

    let settings = settings_of(&state);

    assert_eq!(settings["program"], "C:\\p\\tools\\run.py");
    assert_eq!(settings["cwd"], "C:\\p");
}

#[test]
fn a_buffer_with_no_file_says_to_save_it() {
    let answer = prepare("", "/p", "linux-x86_64");

    let FromPlugin::DebugFailed { request, message } = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(request, 3);
    assert!(message.contains("save it first"), "{message}");
}

#[test]
fn without_a_project_folder_there_is_nothing_to_run_in() {
    assert!(matches!(
        prepare("a.py", "", "linux-x86_64"),
        FromPlugin::DebugFailed { .. }
    ));
}

#[test]
fn a_state_that_is_not_what_the_plugin_gave_is_told_not_a_panic() {
    for state in ["", "{}", "not json", r#"{"program":1}"#] {
        let answers = PythonDebug.handle(ToPlugin::DebugLaunch {
            request: 4,
            state: state.to_owned(),
        });
        assert!(
            matches!(
                answers.as_slice(),
                [FromPlugin::DebugFailed { request: 4, .. }]
            ),
            "{state:?}: {answers:?}"
        );
    }
}

#[test]
fn what_the_plugin_is_not_asked_it_does_not_answer() {
    assert!(PythonDebug.handle(ToPlugin::Start).is_empty());
    assert!(PythonDebug.handle(ToPlugin::Refresh).is_empty());
}

#[test]
fn every_key_of_the_settings_is_one_the_manifest_lists_and_it_asks_for_no_command() {
    let manifest: toml::Table = include_str!("../../manifest.toml").parse().unwrap();
    let keys: Vec<&str> = manifest["debugger"]["launch_keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| key.as_str().unwrap())
        .collect();
    let settings = settings_of(&state_of(prepare("a.py", "/p", "linux-x86_64")));

    for key in settings.as_object().unwrap().keys() {
        assert!(keys.contains(&key.as_str()), "{key} is not in launch_keys");
    }
    assert_eq!(
        manifest["capabilities"].as_array().unwrap().len(),
        1,
        "debug.adapter and nothing else: it runs nothing itself"
    );
    assert!(manifest.get("run").is_none());
}

#[test]
fn on_windows_the_interpreter_is_python_and_is_what_is_looked_for() {
    let manifest: toml::Table = include_str!("../../manifest.toml").parse().unwrap();
    let debugger = &manifest["debugger"];

    assert_eq!(debugger["command"][0].as_str(), Some("python3"));
    assert_eq!(debugger["windows"]["command"][0].as_str(), Some("python"));
    assert_eq!(
        debugger["windows"]["requires"][0]["command"].as_str(),
        Some("python")
    );
    assert_eq!(
        debugger["windows"]["command"].as_array().unwrap()[1..],
        debugger["command"].as_array().unwrap()[1..],
        "the same arguments"
    );
}

#[test]
fn the_arguments_variables_and_folder_of_a_run_configuration_are_what_the_program_gets() {
    let mut config = DebugConfig::new("tools/run.py");
    config.args = vec!["--fast".to_owned(), "a b".to_owned()];
    config.env = vec![
        "MODE=test".to_owned(),
        "EMPTY=".to_owned(),
        "NOT_A_PAIR".to_owned(),
    ];
    config.cwd = "/p/sub".to_owned();

    let settings = settings_of(&state_of(prepare_with("tools/run.py", config)));

    assert_eq!(settings["args"], json!(["--fast", "a b"]));
    assert_eq!(settings["env"], json!({ "MODE": "test", "EMPTY": "" }));
    assert_eq!(settings["cwd"], "/p/sub");
}

#[test]
fn without_variables_the_settings_have_no_env_and_a_run_configuration_with_no_folder_runs_in_the_project()
 {
    let mut config = DebugConfig::new("tools/run.py");
    config.args = vec!["x".to_owned()];

    let settings = settings_of(&state_of(prepare_with("tools/run.py", config)));

    assert!(settings.get("env").is_none(), "{settings}");
    assert_eq!(settings["cwd"], "/p");
    assert_eq!(settings["args"], json!(["x"]));
}
