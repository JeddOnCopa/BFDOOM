#![forbid(unsafe_code)]

pub mod benchmarking;
pub mod compiler;
pub mod diagnostics;
pub mod io;
pub mod ir;
pub mod live;
pub mod memory;
mod native_input;
mod optimizer;
pub mod parser;
pub mod terminal;
pub mod vm;
