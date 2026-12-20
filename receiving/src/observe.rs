// OUTFLŌ — RECEIVING
// Owner: Source observation

use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> io::Result<i64> {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_millis()
    ).map_err(io::Error::other)
}
