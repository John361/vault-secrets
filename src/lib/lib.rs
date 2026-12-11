pub mod app;
pub mod tracing;

mod cli;
mod config;
mod metrics;
mod secret;
mod vault;

static FILE_EXTENSION: &str = ".vs";
