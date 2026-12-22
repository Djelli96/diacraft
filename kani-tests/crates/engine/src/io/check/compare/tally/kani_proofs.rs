#[kani::proof]
#[kani::unwind(27)]
fn a_class_of_a_loss_has_a_bit_of_its_own_and_is_counted_alone() {
    assert!(ALL.len() <= 32);
    let (i, j): (usize, usize) = (kani::any(), kani::any());
    kani::assume(i < ALL.len() && j < ALL.len());
    let (ci, cj) = (ALL[i], ALL[j]);
    assert!(u64::from(ci.bit()) < 1u64 << ALL.len() && ci.bit().count_ones() == 1);
    assert!((ci.bit() == cj.bit()) == (i == j));
    let (a, b): (u64, u64) = (kani::any(), kani::any());
    let mut tally = Tally::default();
    tally.add(ci, a);
    tally.add(cj, b);
    let both = if i == j { a.saturating_add(b) } else { a };
    assert!(tally.count(ci) == both);
    let k: usize = kani::any();
    kani::assume(k < ALL.len() && k != i && k != j);
    assert!(tally.count(ALL[k]) == 0);
    let flags: u32 = kani::any();
    let before = tally.count(ALL[k]);
    tally.flagged(flags);
    assert!(tally.count(ALL[k]) == before + u64::from(flags & ALL[k].bit() != 0));
    kani::cover!((i != j) & (tally.count(cj) == b.saturating_add(1)), "a class added to and flagged");
}

