//! OpenExam — library crate shared by the app binary and tools.

pub mod app;
pub mod components;
pub mod db;
pub mod icons;
pub mod models;
pub mod pages;
pub mod seed;
pub mod text_input;
pub mod theme;

pub use app::OpenExamApp;
