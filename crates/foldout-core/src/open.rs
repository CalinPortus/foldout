//! Opening of `atlas.db`, shared by the writer and the readers.

use rusqlite::{Connection, OpenFlags, Result};
use std::ffi::CStr;
use std::path::Path;

/// SQLite file layer that takes no lock.
///
/// - Network folders refuse locks: `\\wsl.localhost\…` answers "database is locked".
/// - No lock is needed: the writer works on a private file, renamed once complete, and the
///   readers never write.
const NO_LOCK: &CStr = if cfg!(windows) {
    c"win32-none"
} else {
    c"unix-none"
};

/// Opens an existing atlas for reading.
pub fn read_only(path: &Path) -> Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    Connection::open_with_flags_and_vfs(path, flags, NO_LOCK)
}

/// Opens an existing file that no other program knows.
pub(crate) fn private(path: &Path) -> Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    Connection::open_with_flags_and_vfs(path, flags, NO_LOCK)
}
