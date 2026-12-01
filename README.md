# Python Debugger

The debugger of Python for [TerminalCode](https://github.com/Tim-kieboom/TerminalCode): `F5`
(or `ctrl+k g`) on a `.py` file starts it under [debugpy](https://github.com/microsoft/debugpy),
stops at your breakpoints (`F9`), and shows the stack and variables in the Debug pane; the program runs in a terminal tab, so it can be typed to.

It is a plugin that only *describes* how to debug a file: the editor starts the adapter
(`python3 -m debugpy.adapter`), runs the program in its tab and keeps the session. It asks to be
allowed one thing, `debug.adapter` (start the debugger on files of the project, in a folder you
trust), and runs no command of its own: Python is not built.

## What you need

`python3` 3.8 or later on the `PATH` with debugpy installed in it:

```
python3 -m pip install debugpy
```

The editor checks this before it starts and says what is missing.

## Not yet

Arguments and variables for a run (`.trcode/launch.toml` for a file that a plugin debugs is
not built yet), attaching to a process, and modules (`python -m`). On Windows the interpreter is `python` (the manifest says so with `[debugger.windows]`); that
is not tried on Windows yet.

## Building

```
rustup target add wasm32-unknown-unknown
cargo test
cargo build --target wasm32-unknown-unknown --release   # target/.../trcode_plugin_python_debug.wasm
```

Needs plugin API 1.16 of the editor; until that is released `Cargo.toml` points at the editor's
checkout next to this one.

Licensed under either of Apache License 2.0 or MIT, at your option.
