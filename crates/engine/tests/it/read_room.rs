//! The room for a file is taken before the file is loaded (the scan's MEDIUM on main after a change): in children under `ulimit -v 3000000`, as `native_memory.rs`
//! and `vsdx_memory.rs` run theirs, since a process that is out of memory *aborts*.
//!
//! **The regression.** `file.open` loaded the file whole, up to the package cap, **before** its read took or waited for its reservation of the budget, so a read that was running held all the
//! budget while a second open loaded its file beside it, and two large opens at the same moment held two files at once and could pass 3 GB. Now the size of the file is looked at first (a path
//! that names nothing is refused at once, before a read that is running is waited for), the reservation is taken, **a file larger than the room it holds is refused from its size, in words, and not
//! a byte of it is read**, and the file is loaded held to that room. The children read files of 900 MB (junk: they are refused after they are read, which is the point), and the peak of the
//! process says whether a file was loaded: `VmHWM` stays small when it was not, and is one file's when two opens ran one after the other.
//!
//! The cases: a read that holds the budget, and a second open of a 900 MB file by each of the four ways a file is read (`file.open` of a VSDX-looking file and of a `.diacraft`-looking one,
//! `file.new` of a template path, `stencil.open`): refused in words (`out_of_memory`) and never loaded; and two sessions opening a 900 MB file each at the same moment, on two threads: each ends
//! as a refusal in words, the child never aborts, and its address space peaks at one file's, not two.
//!
//! **The room is given back only once the file is out of memory**: a read that waits for the room starts to load its file the moment it is given back, so the bytes of the
//! file must be gone by then on every way out, or a thread that a loaded machine takes off its core between the two holds two files at once. A `.diacraft` file, a flat OpenDocument drawing
//! and a template path refused after they were loaded gave the room back first (the reader took the reservation as its last parameter, which Rust drops first), and the test of two opens at
//! once failed in loaded runs with two files in its address space. The tests look at the moment itself ([`diacraft_engine::memory::when_room_given_back`]): what is resident when the room
//! goes, for every way a file is read and refused; and, in a child, a first read that pauses there, as a loaded machine would make it, while the second loads its file.
use crate::native_common::Dir;

const SCENARIO: &str = "READ_ROOM_SCENARIO";

const MB900: u64 = 900 << 20;

        "refused_unread" => {
            let vsdx = write_junk(&dir, "big.vsdx", b"PK\x03\x04junk", MB900);
            let native = write_junk(&dir, "big.diacraft", &diacraft_head(), MB900);
            diacraft_engine::memory::set_read_wait(Duration::ZERO);
            assert!(
                words.iter().all(|(_, w)| w.contains("not enough memory beside what is open") && w.contains("another file is being read")),
                "{words:?}"
            );
        "two_at_once" => {
            let a = write_junk(&dir, "a.vsdx", b"PK\x03\x04junk", MB900);
            let b = write_junk(&dir, "b.diacraft", &diacraft_head(), MB900);
                    words.contains("not a drawing file")
                        || words.contains("too big")
                        || words.contains("damaged")
                        || words.contains("not enough memory"),
        // The same two opens, in the order and with the pause a loaded machine made of them: a `.diacraft` file is read first and refused after it is loaded (larger
        "paused_at_the_room" => {
            let a = write_junk(&dir, "a.diacraft", &diacraft_head(), MB900);
            let b = write_junk(&dir, "b.vsdx", b"PK\x03\x04junk", MB900);
                    diacraft_engine::memory::when_room_given_back(probe, || how(&s.execute("file.open", &json!({ "path": path }))))
        other => panic!("no scenario {other}"),
    }
}
    let script = format!("ulimit -v {limit_kib} && exec \"$0\" --exact read_room::child --ignored --nocapture --test-threads=1");
/// ([`diacraft_engine::memory::when_room_given_back`]); a file still held there is 64 MiB more than before the open.
        let result = diacraft_engine::memory::when_room_given_back(probe, || s.execute(cmd, &params));
