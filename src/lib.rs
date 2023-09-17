#![warn(clippy::all, rust_2018_idioms)]

mod app;
pub use app::AppModel;

mod efire;
use efire::generate_palette;
