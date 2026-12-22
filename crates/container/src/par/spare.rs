
use crate::par;

/// The most threads a read puts to work whatever it is asked for: the read builds its model on one thread, and the others (inflating the package, parsing the parts ahead) keep up with it, which a few do.
pub const READ_THREADS_MOST: usize = 8;

/// What a thread that works for a read, a save or a frame takes of the address space for good: its stack, its arena and the heaps the arena grows to hold what it makes (192 MiB; 66 to 150 MiB was

/// The memory a read is taken to hold at the most when its limits do not say (the budget of the VSDX reader, 2.6 GB).
pub const READ_ROOM_BYTES: u64 = 2_600_000_000;

/// The address space this process has mapped now, in bytes: `None` where the system does not say.
    if !cfg!(target_os = "linux") {
        return None;
    }
    size_in(&std::fs::read_to_string("/proc/self/status").ok()?)
}

/// `VmSize` of the text of `/proc/self/status`, in bytes.
fn size_in(status: &str) -> Option<u64> {
    let line = status.lines().find_map(|line| line.strip_prefix("VmSize:"))?;
    let kib: u64 = line.split_whitespace().next()?.parse().ok()?;
    kib.checked_mul(1024)
}

/// How many of the `wanted` threads (held to 1 to [`par::MAX_THREADS`]) a piece of work that may hold `room` bytes may use: all of them where the process has no address-space limit, and where it
/// one (no thread is made) when none fits, or when the figures are not known. **A read, a save and a frame are each held by it**, each passing what it may hold.
pub fn threads_fit(wanted: usize, room: u64) -> usize {
    fit(wanted.clamp(1, par::MAX_THREADS), par::address_space_limit(), address_space_used(), room)
}

/// How many of the `wanted` threads a read that may hold `room` bytes may use, whatever its caller asks (never more than [`READ_THREADS_MOST`]): [`threads_fit`] of them.
pub fn threads_beside(wanted: usize, room: u64) -> usize {
    beside(wanted, par::address_space_limit(), address_space_used(), room)
}

pub(crate) fn beside(wanted: usize, limit: Option<u64>, used: Option<u64>, room: u64) -> usize {
    fit(wanted.clamp(1, READ_THREADS_MOST), limit, used, room)
}

/// `wanted` (at least 1) held to the threads whose cost fits in an eighth of what `limit` leaves beside `used` and `room`.
pub(crate) fn fit(wanted: usize, limit: Option<u64>, used: Option<u64>, room: u64) -> usize {
    match limit {
        None => wanted,
        Some(limit) => {
            let Some(used) = used else { return 1 };
            let fit = usize::try_from(limit.saturating_sub(used).saturating_sub(room) / 8 / THREAD_COST_BYTES).unwrap_or(usize::MAX);
            wanted.min(fit.saturating_add(1))
        }
    }
}

#[cfg(test)]
