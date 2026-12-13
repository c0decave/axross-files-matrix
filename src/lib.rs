//! axross-files-matrix as a library: the parts of the city (the binary is
//! `src/main.rs`; the tests drive the window through [`app::App`]).

pub mod anon;
pub mod app;
pub mod bench;
pub mod cache;
pub mod camera;
pub mod city;
pub mod cli;
pub mod demo;
pub mod demo_mcp;
pub mod detach;
/// The log file, crash.log, thread dumps on `kill -USR1`, the GUI-stall
/// watchdog: axross-shared's diag/diag.rs, copied (kit.lock).
pub mod diag;
pub mod dump;
pub mod flash;
pub mod fonts;
pub mod fspath;
pub mod gpu;
pub mod hw;
pub mod keys;
pub mod layout;
pub mod macos_menu;
pub mod math;
pub mod mcp;
#[doc(hidden)]
pub mod memserve;
pub mod mounts;
pub mod offload;
pub mod open;
pub mod pick;
pub mod preview;
pub mod render;
#[doc(hidden)]
pub mod samples;
pub mod search;
pub mod settings;
pub mod systems;
pub mod systree;
#[doc(hidden)]
pub mod testdir;
pub mod theme;
pub mod tls;
pub mod tree;
pub mod treemap;
pub mod update;
pub mod update_ui;
pub mod viewer;
#[cfg(feature = "vr")]
pub mod vr;
pub mod walk;
pub mod wire;
pub mod world;
