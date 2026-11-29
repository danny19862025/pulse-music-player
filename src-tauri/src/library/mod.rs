//! Local music library: tag reading, SQLite storage + search, folder scanning.

pub mod db;
pub mod model;
pub mod scanner;
pub mod tags;

pub use db::Db;
pub use model::*;
