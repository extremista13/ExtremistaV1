//! Quiet title memory sleeps (`VICTORY_ASK_SLEEP=1`, off by default).
//!
//! A frame asks the kernel about some 840 MB of write-watched title memory to
//! find some 600 written pages of 4 KiB: 110 askings, 9 ms of the submitting
//! thread. Most of what is asked is never written. Memory that no asking found
//! written for [`QUIET`] is made read-only here and not asked about: until the
//! title writes there, which faults, the answer is known. The first write wakes
//! its MiB, and that is asked about as before.
//!
//! What an asking answers is what the kernel would have answered. A block is
//! [`ASLEEP`] only once it is read-only and the kernel was asked (without its
//! account being reset) and knew of no write; a write after that faults, and
//! [`ASLEEP`] is cleared before the memory is writable again. So who finds the
//! bit set asks before the write, like one who asks the kernel just before it.
//!
//! The kernel's own writes do not fault: the runtime tells of them first
//! (`super::kernel_writing`), and what it frees, commits or protects itself
//! ([`wake`], [`forget`]).

use super::{BLOCK, Bits, kernel_left_alone_in};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, RwLock};
use std::time::{Duration, Instant};

/// What wakes together: 1 MiB, in blocks.
const CHUNK: usize = (1 << 20) / BLOCK;
/// How long memory is not found written before it sleeps, at first; twice as
/// long after each write that wakes it, up to [`MOST`].
const QUIET: Duration = Duration::from_secs(2);
const MOST: Duration = Duration::from_secs(64);
/// Blocks put to sleep by one asking, at most (8 MiB).
const AT_ONCE: usize = 8 * CHUNK;
/// Blocks asleep between two that are not, from which on the two are asked
/// about apart (4 MiB: walking them takes the kernel some 20 us).
const APART: usize = 4 * CHUNK;

/// Read-only by our hand, or about to be: a write there faults and wakes it.
static SHUT: Bits = Bits::new();
/// Read-only, and not written since an asking: nothing to ask about.
static ASLEEP: Bits = Bits::new();
/// The allocations (blocks) that have memory asleep: an asking that reaches
/// out of one may meet memory the kernel refuses to tell of, and is not cut.
static PLACES: RwLock<Vec<(usize, usize)>> = RwLock::new(Vec::new());

struct Chunk {
    /// Last found written, or first asked about.
    since: Instant,
    need: Duration,
}

/// By chunk. Held while [`SHUT`] and [`ASLEEP`] change; nothing of the title's
/// is written with it held.
static CHUNKS: Mutex<Option<HashMap<usize, Chunk>>> = Mutex::new(None);

/// Since the last line: askings that were not made, 64 KiB blocks that were
/// not asked about, blocks that fell asleep, chunks woken by a write, by the
/// runtime; nanoseconds of making blocks read-only or writable.
static COUNTS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

#[cfg(feature = "diagnostics")]
pub(crate) fn line(frames: f64) {
    let [whole, blocks, slept, woken, told, ns] = COUNTS.each_ref().map(|n| n.swap(0, Relaxed) as f64 / frames);
    tracing::info!(
        "quiet memory (VICTORY_ASK_SLEEP), per frame: {whole:.1} askings not made, {:.0} MB not asked about; {:.2} MB fell asleep, \
         {woken:.2} MiB woken by a write and {told:.2} by the runtime, {:.2} ms changing protections",
        blocks * (BLOCK >> 10) as f64 / 1024.0,
        slept * (BLOCK >> 10) as f64 / 1024.0,
        ns / 1e6,
    );
}

fn on() -> bool {
    #[cfg(test)]
    if tests::ON.get() {
        return true;
    }
    static SET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SET.get_or_init(|| crate::switch::on("VICTORY_ASK_SLEEP")) && crate::toggled!("VICTORY_ASK_SLEEP")
}

fn quiet() -> Duration {
    #[cfg(test)]
    if tests::ON.get() {
        return Duration::ZERO;
    }
    QUIET
}

fn chunks() -> MutexGuard<'static, Option<HashMap<usize, Chunk>>> {
    CHUNKS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The runs of blocks of `[first, last)` to ask the kernel about; `None`:
/// all of it at once, as if nothing slept.
pub(super) fn awake(first: usize, last: usize) -> Option<Vec<(usize, usize)>> {
    // (Switched off while it runs, what sleeps is asked about again.)
    if !ASLEEP.any(first, last) || !on() {
        return None;
    }
    let one = |&(from, to): &(usize, usize)| from <= first && last <= to;
    if !PLACES.read().unwrap_or_else(|e| e.into_inner()).iter().any(one) {
        return None;
    }
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut asleep = 0;
    for block in first..last {
        if ASLEEP.any(block, block + 1) {
            asleep += 1;
            continue;
        }
        match runs.last_mut() {
            Some(run) if block - run.1 < APART => run.1 = block + 1,
            _ => runs.push((block, block + 1)),
        }
    }
    COUNTS[0].fetch_add(u64::from(runs.is_empty()), Relaxed);
    COUNTS[1].fetch_add(asleep, Relaxed);
    Some(runs)
}

/// The kernel was asked about blocks `[first, last)` and found `written` (block
/// numbers, in order): what has been quiet long enough falls asleep.
pub(super) fn asked(first: usize, last: usize, written: &[(usize, u16)]) {
    if !on() {
        return;
    }
    let now = Instant::now();
    let mut guard = chunks();
    let chunks = guard.get_or_insert_default();
    let mut due: Vec<(usize, usize)> = Vec::new();
    let mut left = AT_ONCE;
    for chunk in first / CHUNK..last.div_ceil(CHUNK) {
        let (from, to) = ((chunk * CHUNK).max(first), ((chunk + 1) * CHUNK).min(last));
        if SHUT.all(from, to) {
            continue;
        }
        let c = chunks.entry(chunk).or_insert(Chunk { since: now, need: quiet() });
        let wrote = written.get(written.partition_point(|w| w.0 < from)).is_some_and(|w| w.0 < to);
        if wrote {
            c.since = now;
        } else if now.duration_since(c.since) >= c.need && to - from <= left {
            left -= to - from;
            match due.last_mut() {
                Some(run) if run.1 == from => run.1 = to,
                _ => due.push((from, to)),
            }
        }
    }
    for (from, to) in due {
        if !sleep(from, to) {
            // Not now: looked at again after as long.
            for chunk in from / CHUNK..to.div_ceil(CHUNK) {
                if let Some(c) = chunks.get_mut(&chunk) {
                    c.since = now;
                }
            }
        }
    }
}

/// Puts blocks `[from, to)` to sleep, if they can be ([`CHUNKS`] held).
fn sleep(from: usize, to: usize) -> bool {
    use windows_sys::Win32::System::Memory::{
        GetWriteWatch, MEM_COMMIT, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_READONLY, PAGE_READWRITE, VirtualProtect, VirtualQuery,
    };
    let (at, len) = (from * BLOCK, (to - from) * BLOCK);
    // SAFETY: plain data filled in by the query.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer of the right size.
    let n = unsafe { VirtualQuery(at as *const _, &mut info, size_of_val(&info)) };
    let whole = (info.BaseAddress as usize).saturating_add(info.RegionSize) >= at + len;
    if n == 0 || info.State != MEM_COMMIT || info.Type != MEM_PRIVATE || info.Protect != PAGE_READWRITE || !whole {
        return false;
    }
    (from..to).for_each(|block| SHUT.set(block));
    // After the bits: a write of the kernel's told of before is seen here, and
    // one told of after this sees them and waits for the lock we hold.
    let mut slept = kernel_left_alone_in(from, to).is_empty();
    if slept {
        let began = Instant::now();
        let mut old = 0;
        // SAFETY: committed memory, read-write until here.
        slept = unsafe { VirtualProtect(at as *const _, len, PAGE_READONLY, &mut old) } != 0;
        if slept {
            // Written since the asking (or never asked about)? Its pages stay
            // in the kernel's account, for the next asking.
            let (mut page, mut count, mut unit) = (std::ptr::null_mut(), 1usize, 0u32);
            // SAFETY: room for one page's address.
            let failed = unsafe { GetWriteWatch(0, at as *const _, len, &mut page, &mut count, &mut unit) };
            if failed != 0 || count != 0 {
                // SAFETY: as above.
                unsafe { VirtualProtect(at as *const _, len, PAGE_READWRITE, &mut old) };
                slept = false;
            }
        }
        COUNTS[5].fetch_add(began.elapsed().as_nanos() as u64, Relaxed);
    }
    if !slept {
        (from..to).for_each(|block| SHUT.clear(block));
        return false;
    }
    {
        let mut places = PLACES.write().unwrap_or_else(|e| e.into_inner());
        let base = info.AllocationBase as usize / BLOCK;
        let end = (info.BaseAddress as usize + info.RegionSize) / BLOCK;
        match places.iter_mut().find(|place| place.0 == base) {
            Some(place) => place.1 = place.1.max(end),
            None => places.push((base, end)),
        }
    }
    (from..to).for_each(|block| ASLEEP.set(block));
    COUNTS[2].fetch_add((to - from) as u64, Relaxed);
    true
}

/// Wakes what sleeps of `chunk` ([`CHUNKS`] held). Whether anything did.
fn wake_chunk(chunks: &mut HashMap<usize, Chunk>, chunk: usize) -> bool {
    use windows_sys::Win32::System::Memory::{PAGE_READONLY, PAGE_READWRITE, VirtualProtect};
    let blocks: Vec<usize> = SHUT.set_in(chunk * CHUNK, (chunk + 1) * CHUNK).collect();
    if blocks.is_empty() {
        return false;
    }
    let began = Instant::now();
    blocks.iter().for_each(|&block| ASLEEP.clear(block));
    let open = |run: &[usize]| {
        let (at, len) = (run[0] * BLOCK, run.len() * BLOCK);
        let mut old = 0;
        // SAFETY: blocks we made read-only.
        unsafe {
            let done = VirtualProtect(at as *const _, len, PAGE_READWRITE, &mut old) != 0;
            if done && !matches!(old, PAGE_READONLY | PAGE_READWRITE) {
                // Not what we left there: other memory's now.
                VirtualProtect(at as *const _, len, old, &mut old);
            }
            done
        }
    };
    for run in blocks.chunk_by(|a, b| a + 1 == *b) {
        // (Two allocations side by side: the kernel refuses them in one call.)
        if !open(run) {
            run.chunks(1).for_each(|block| {
                open(block);
            });
        }
    }
    blocks.iter().for_each(|&block| SHUT.clear(block));
    COUNTS[5].fetch_add(began.elapsed().as_nanos() as u64, Relaxed);
    if let Some(c) = chunks.get_mut(&chunk) {
        c.since = Instant::now();
        c.need = (c.need * 2).min(MOST);
    }
    true
}

/// A write fault at `at`: whether it was memory asleep, and the write is to be
/// made again.
pub(super) fn fault(at: usize) -> bool {
    let block = at / BLOCK;
    if !SHUT.any(block, block + 1) {
        return false;
    }
    let mut guard = chunks();
    if wake_chunk(guard.get_or_insert_default(), block / CHUNK) {
        COUNTS[3].fetch_add(1, Relaxed);
    }
    true
}

/// The kernel or the card's driver is about to write or lock `[at, at + len)`,
/// or the title to change its protection: what sleeps there wakes, and stays
/// awake for a while.
pub fn wake(at: usize, len: usize) {
    let (first, last) = (at / BLOCK, at.saturating_add(len).div_ceil(BLOCK));
    if !SHUT.any(first, last) {
        return;
    }
    let mut guard = chunks();
    let chunks = guard.get_or_insert_default();
    let shut: Vec<usize> = SHUT.set_in(first, last).map(|block| block / CHUNK).collect();
    for run in shut.chunk_by(|a, b| a == b) {
        if wake_chunk(chunks, run[0]) {
            COUNTS[4].fetch_add(1, Relaxed);
        }
    }
}

/// The title frees or commits `[at, at + len)` (with no length the whole
/// allocation at `at`): nothing is known of it any more.
pub(super) fn forget(at: usize, len: usize) {
    let block = at / BLOCK;
    let of = |place: &&(usize, usize)| (place.0..place.1).contains(&block);
    let Some((_, end)) = PLACES.read().unwrap_or_else(|e| e.into_inner()).iter().find(of).copied() else {
        return;
    };
    let len = if len == 0 { (end - block) * BLOCK } else { len };
    wake(at, len);
    let gone = at / BLOCK / CHUNK..at.saturating_add(len).div_ceil(BLOCK).div_ceil(CHUNK);
    if let Some(chunks) = chunks().as_mut() {
        chunks.retain(|chunk, _| !gone.contains(chunk));
    }
    PLACES
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|place| place.0 * BLOCK != at || place.1 * BLOCK > at.saturating_add(len));
}

#[cfg(test)]
mod tests {
    use super::super::{PAGE, kernel_writing, writes};
    use super::*;

    thread_local! {
        /// Memory sleeps at the second asking that finds nothing, on this thread.
        pub(super) static ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    fn watched(bytes: usize) -> usize {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};
        const MEM_WRITE_WATCH: u32 = 0x20_0000;
        super::super::install();
        // SAFETY: fresh memory.
        unsafe { VirtualAlloc(std::ptr::null(), bytes, MEM_RESERVE | MEM_COMMIT | MEM_WRITE_WATCH, PAGE_READWRITE) as usize }
    }

    fn read_only(at: usize) -> bool {
        use windows_sys::Win32::System::Memory::{MEMORY_BASIC_INFORMATION, PAGE_READONLY, VirtualQuery};
        // SAFETY: plain data filled in by the query, with its size.
        unsafe {
            let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
            VirtualQuery(at as *const _, &mut info, size_of_val(&info));
            info.Protect == PAGE_READONLY
        }
    }

    #[test]
    fn quiet_memory_sleeps_and_a_write_wakes_its_mib() {
        ON.set(true);
        const BYTES: usize = 4 << 20;
        let at = watched(BYTES);
        let last_of = |page: usize| writes(at, at + BYTES, true).unwrap().1.iter().find(|w| w.0 == at / PAGE + page).map(|w| w.1);
        for _ in 0..3 {
            let _ = writes(at, at + BYTES, true);
        }
        assert!(read_only(at) && read_only(at + BYTES - 1), "asleep");
        assert_eq!(last_of(20), None);
        // SAFETY: our own memory.
        unsafe { ((at + 20 * PAGE + 5) as *mut u8).write_volatile(7) };
        assert!(!read_only(at + 20 * PAGE) && read_only(at), "its MiB alone is awake");
        let first = last_of(20).expect("the write is told");
        assert_eq!(last_of(20), Some(first), "and not told again");
        assert_eq!(last_of(21), None);
        // Another, after it fell asleep again.
        for _ in 0..3 {
            let _ = writes(at, at + BYTES, true);
        }
        std::thread::sleep(Duration::from_millis(2));
        // SAFETY: as above.
        unsafe { ((at + 20 * PAGE) as *mut u8).write_volatile(8) };
        assert!(last_of(20).unwrap() > first);
        // The kernel's writes are told of first.
        for _ in 0..3 {
            let _ = writes(at, at + BYTES, true);
        }
        let writing = kernel_writing(at + PAGE, 100);
        assert!(!read_only(at + PAGE));
        for _ in 0..3 {
            let _ = writes(at, at + BYTES, true);
        }
        assert!(!read_only(at + PAGE), "left alone while the kernel writes");
        drop(writing);
        // Freed and there again: nothing known.
        super::super::title_memory_freed(at, 0);
        assert!(!read_only(at) && !ASLEEP.any(at / BLOCK, (at + BYTES) / BLOCK) && !SHUT.any(at / BLOCK, (at + BYTES) / BLOCK));
        ON.set(false);
    }

    /// Two allocations that share a MiB wake together.
    #[test]
    fn neighbours_asleep_wake_together() {
        use windows_sys::Win32::System::Memory::{MEM_RELEASE, VirtualAlloc, VirtualFree};
        const HALF: usize = 1 << 19;
        ON.set(true);
        // A MiB that is free, then taken by two allocations.
        let at = watched(2 << 20).next_multiple_of(1 << 20);
        // SAFETY: our own memory, given back and taken again.
        let halves = unsafe {
            let mut info: windows_sys::Win32::System::Memory::MEMORY_BASIC_INFORMATION = std::mem::zeroed();
            windows_sys::Win32::System::Memory::VirtualQuery(at as *const _, &mut info, size_of_val(&info));
            VirtualFree(info.AllocationBase, 0, MEM_RELEASE);
            [at, at + HALF].map(|at| VirtualAlloc(at as *const _, HALF, 0x20_3000, 4) as usize)
        };
        if halves != [at, at + HALF] {
            return; // (Taken by another test in between.)
        }
        for half in halves {
            for _ in 0..3 {
                let _ = writes(half, half + HALF, true);
            }
            assert!(read_only(half), "asleep");
        }
        // SAFETY: as above.
        unsafe { (at as *mut u8).write_volatile(1) };
        assert!(!read_only(at) && !read_only(at + HALF));
        ON.set(false);
    }

    /// Four threads write pages at random while one asks and copies what it is
    /// told was written: in the end its copy is the memory.
    #[test]
    fn no_write_into_memory_asleep_is_lost() {
        const BYTES: usize = 8 << 20;
        let at = watched(BYTES);
        let stop = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|s| {
            let asker = s.spawn(|| {
                ON.set(true);
                let mut copy = vec![0u64; BYTES / PAGE];
                let mut seen = vec![0u64; BYTES / PAGE];
                let mut round = || {
                    for (page, asking) in writes(at, at + BYTES, true).unwrap().1 {
                        let page = page - at / PAGE;
                        if seen[page] < asking {
                            seen[page] = asking;
                            // SAFETY: our own memory; the writers store whole words.
                            copy[page] = unsafe { ((at + page * PAGE) as *const u64).read_volatile() };
                        }
                    }
                    copy.clone()
                };
                let mut rounds = 0;
                while !stop.load(Relaxed) {
                    round();
                    rounds += 1;
                }
                (round(), rounds)
            });
            let writers: Vec<_> = (0..4u64)
                .map(|n| {
                    s.spawn(move || {
                        let mut x = n + 1;
                        for k in 0..4000u64 {
                            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                            // (Each its own pages.)
                            let page = (x >> 33) as usize % (BYTES / PAGE / 4) * 4 + n as usize;
                            // SAFETY: our own memory.
                            unsafe { ((at + page * PAGE) as *mut u64).write_volatile(k + 1) };
                            if k % 16 == 0 {
                                std::thread::sleep(Duration::from_micros(200));
                            }
                        }
                    })
                })
                .collect();
            for w in writers {
                w.join().unwrap();
            }
            stop.store(true, Relaxed);
            let (copy, rounds) = asker.join().unwrap();
            assert!(rounds > 10, "{rounds}");
            for (page, &word) in copy.iter().enumerate() {
                // SAFETY: our own memory.
                assert_eq!(word, unsafe { ((at + page * PAGE) as *const u64).read_volatile() }, "page {page}");
            }
        });
        assert!(COUNTS[2].load(Relaxed) > 0 && COUNTS[3].load(Relaxed) > 0, "some fell asleep and some were woken");
    }
}
