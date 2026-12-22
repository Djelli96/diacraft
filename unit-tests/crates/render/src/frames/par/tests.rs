
#[test]
fn the_threads_come_from_the_environment_first_then_the_cores_less_one() {
    assert_eq!(threads_from(None, 32), 31);
    assert_eq!(threads_from(None, 1), 1, "a single core still draws");
    assert_eq!(threads_from(None, 0), 1);
    assert_eq!(threads_from(None, 500), MAX_THREADS);
    assert_eq!(threads_from(Some("1"), 32), 1);
    assert_eq!(threads_from(Some(" 7 "), 32), 7);
    assert_eq!(threads_from(Some("0"), 32), 1, "0 is not a count: the single-threaded way");
    assert_eq!(threads_from(Some("9999"), 32), MAX_THREADS);
    assert_eq!(threads_from(Some("many"), 4), 3, "text that is not a number is not an override");
    assert_eq!(threads_from(Some("-2"), 4), 3);
}

#[test]
fn the_bands_cover_every_row_once_from_tile_edges() {
    for height in [1u16, 3, 4, 31, 32, 33, 63, 64, 65, 100, 1199, 1200, 4097, 16_384] {
        for threads in [1usize, 2, 3, 7, 31, 64] {
            let bands = split_rows(height, threads);
            let mut at = 0u16;
            for (i, &(first, end)) in bands.iter().enumerate() {
                assert_eq!(first, at, "height {height}, {threads} threads: a gap or an overlap at band {i}");
                assert!(end > first);
                if i + 1 < bands.len() {
                    assert_eq!(first % 4, 0);
                    assert!(end - first >= 64, "a band of {} rows", end - first);
                    assert_eq!(end % 4, 0, "a band ends on a tile edge");
                }
                at = end;
            }
            assert_eq!(at, height, "height {height}, {threads} threads: rows left over");
        }
    }
    assert!(split_rows(0, 4).is_empty());
}

#[test]
fn the_threads_of_a_frames_bands_are_held_to_the_scratch_and_the_blur_budgets() {
    let par = Parallel { scratch_bytes: 256 << 20, blur_pixels: 32 << 20, ..Parallel::eager(31) };
    let mib = |n: u64| n << 20;
    assert_eq!(band_threads(31, 62, mib(8), 0, &par), 31, "a window's frame and no blur: every thread asked for");
    assert_eq!(band_threads(31, 10, mib(8), 0, &par), 10, "never more threads than bands");
    assert_eq!(band_threads(31, 62, mib(100), 0, &par), 2, "256 MiB holds two frames of 100 MiB");
    assert_eq!(band_threads(31, 62, mib(256), 0, &par), 1, "a frame of the biggest size is one thread's");
    assert_eq!(band_threads(31, 62, mib(300), 0, &par), 1, "and one past it is still drawn");
    assert_eq!(band_threads(31, 62, mib(8), 10 << 20, &par), 3, "32 million pixels of layers hold three bands' of 10 million");
    assert_eq!(band_threads(31, 62, mib(8), 33 << 20, &par), 1, "a band whose layers pass the cap on their own is drawn alone");
    assert_eq!(band_threads(31, 62, mib(8), 1, &par), 31, "a few pixels of layers leave every thread");
    assert_eq!(band_threads(0, 0, 0, 0, &par), 1, "at least one");
    assert_eq!(band_threads(31, 62, 0, 0, &par), 31, "an empty frame holds nothing");
    let tight = Parallel { scratch_bytes: 0, blur_pixels: 0, ..par };
    assert_eq!(band_threads(31, 62, mib(8), mib(9), &tight), 1, "a budget of nothing is one thread, not none");
}

#[test]
fn the_pixels_of_a_bands_blur_layers_are_the_boxes_that_reach_it_cut_to_its_context() {
    let boxes = [Rect::new(0.0, 100.0, 50.0, 200.0), Rect::new(0.0, 900.0, 80.0, 1000.0), Rect::new(-500.0, -500.0, 5000.0, 5000.0)];
    assert_eq!(layer_pixels(&[], (0, 100), 0, 100, 1200), 0);
    assert_eq!(layer_pixels(&[Rect::new(f64::NAN, 0.0, 10.0, 10.0)], (0, 100), 0, 100, 1200), 0, "a box that is not a number holds no pixel");
}

#[test]
    assert_eq!(masked_pixels(&[], (0, 100)), 0);
}

#[test]
fn a_short_frame_is_one_band_and_a_tall_one_has_enough_to_go_round() {
    assert_eq!(split_rows(70, 31).len(), 2);
    assert_eq!(split_rows(60, 31), vec![(0, 60)]);
    assert_eq!(split_rows(20, 31), vec![(0, 20)]);
    assert!(split_rows(1200, 31).len() >= 18, "{:?}", split_rows(1200, 31));
    assert_eq!(split_rows(1200, 4).len(), 4, "a band for each thread");
}

#[test]
fn the_threads_of_a_frame_leave_room_for_what_they_hold_between_them() {
    // 128 MiB of band rows, 32 Mi pixels of blur layers at four bytes, 250,000 steps of recordings at 560 bytes.
    assert_eq!(Parallel::SINGLE.room(), (128 << 20) + (32 << 20) * 4 + 250_000 * 560);
    assert_eq!(Parallel::with_threads(31).room(), Parallel::SINGLE.room(), "the budgets of a frame are the same at any count");
    let all = Parallel { scratch_bytes: u64::MAX, blur_pixels: u64::MAX, max_steps: usize::MAX, ..Parallel::SINGLE };
    assert_eq!(all.room(), u64::MAX, "no overflow");
}

#[test]
fn the_usable_threads_are_what_was_asked_for_on_a_machine_with_no_limit_and_one_for_one() {
    assert_eq!(Parallel::SINGLE.usable_threads(), 1);
    assert_eq!(Parallel::eager(0).usable_threads(), 1);
    assert!(Parallel::eager(500).usable_threads() <= MAX_THREADS);
}
