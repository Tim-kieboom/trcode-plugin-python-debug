//! The debugger of Python, a plugin for TerminalCode (see "Debuggers from plugins" in the editor's
//! `docs/design.md`). The editor asks it what to build for the file in front (nothing: Python is
//! not built) and then for the settings `debugpy` is started with; the editor runs the adapter
//! (`python3 -m debugpy.adapter`), starts the program in its terminal tab and keeps the session.
//!
//! The logic is in [`PythonDebug`], which answers messages with messages and knows nothing of
//! WebAssembly; the last line makes it the module.

pub use debugger::PythonDebug;

mod debugger;
#[cfg(test)]
mod tests;

trcode_plugin_api::export_plugin!(PythonDebug);
