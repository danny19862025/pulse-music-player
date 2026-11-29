//! Local music library: tag reading, SQLite storage + search, folder scanning.

pub mod db;
pub mod model;
pub mod playlists;
pub mod scanner;
pub mod tags;
pub mod watcher;

pub use db::Db;
pub use model::*;
