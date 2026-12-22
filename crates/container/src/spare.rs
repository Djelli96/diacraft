//! How many threads a piece of work may use **beside what it may hold**: **the one rule** by which a read, a save (`diacraft_engine::threads`) and a frame
//! (`diacraft_render::Parallel::usable_threads`) hold their threads to the address space ([`threads_fit`]).
//!
//! A thread that allocates takes address space for as long as the process lives: its stack and the arena of the allocator that is made for it (66 MiB on Linux), **and the
//! heaps that arena grows to hold what the thread allocates, which the allocator keeps after the thread is gone**: a thread that parses trees of a few megabytes at a time was measured to leave 66 to
//! 150 MiB of address space mapped for the rest of the process's life. That is no memory, but a process under an address-space limit (`ulimit -v`, which the memory tests of this project set, and which a
//! container may set) spends it from what it may map, and a process that cannot map what it asks for **aborts**, and not only in the read: the save that follows needs the space the read's threads left
//! mapped (a frame drawn on threads for the thumbnail of an `.odg` of 50,000 shapes aborted the save that followed it when it took half of what the limit left at 80 MiB a thread). A piece of work is
//! held to a budget of memory, which is what it may hold beside the address space it has already: the threads it may use are the ones whose cost ([`THREAD_COST_BYTES`]) fits in an eighth of what the
//! limit leaves beside the process's own and the work's whole budget ([`threads_fit`]; a read also puts no more than [`READ_THREADS_MOST`] to work, [`threads_beside`]). Where the process has no limit,
//! or the system does not say (only Linux does), every thread asked for is used.
/// measured for a read).
pub const THREAD_COST_BYTES: u64 = 192 << 20;
pub fn address_space_used() -> Option<u64> {
/// has one, the threads ([`THREAD_COST_BYTES`] each, the thread of the caller counted for nothing) that fit in an eighth of what is left of the limit beside the address space in use now and `room`;
mod tests {
        for (limit, used, room) in [
            (None, None, 0),
            (Some(3_072_000_000), Some(250_000_000), 0),
            (Some(16 << 30), Some(100_000_000), 1 << 30),
            (Some(8 * 3 * t), Some(0), 0),
        ] {
}
