use super::*;
use std::sync::Mutex;

#[derive(Debug)]
struct Free(Mutex<u64>);

impl ScratchAllowance for Free {
    fn try_hold(&self, bytes: u64) -> bool {
        let mut free = self.0.lock().unwrap();
        let Some(left) = free.checked_sub(bytes) else { return false };
        *free = left;
        true
    }
    fn release(&self, bytes: u64) {
        *self.0.lock().unwrap() += bytes;
    }
}

#[test]
fn live_evaluators_share_room_and_release_only_their_own_successful_charges() {
    let free = Arc::new(Free(Mutex::new(11)));
    let reader = || EvalCtx::new(EvalOptions::default(), Budget { bytes: 11, ..Budget::default() });
    let mut independent = reader();
    with_scratch_allowance(free.clone(), || {
        let mut first = reader();
        let mut second = reader();
        assert!(first.hold_bytes(7) && second.hold_bytes(4));
        assert!(second.account_peer_bytes(7), "the first reader already owns this charge");
        assert!(independent.hold_bytes(11), "a reader created outside the scope retains its normal budget");
        let mut refused = reader();
        assert!(!refused.hold_bytes(1) && refused.stats.memory_exhausted);
        assert_eq!(refused.bytes_held(), 0);
        first.release_bytes(1);
        let mut retry = reader();
        assert!(retry.hold_bytes(1));
        drop(second);
        assert_eq!(*free.0.lock().unwrap(), 4, "only the four bytes the second reader owned were released");
        assert!(retry.hold_bytes(4));
    });
    assert_eq!(*free.0.lock().unwrap(), 11);
    assert!(!independent.hold_bytes(1) && independent.stats.memory_exhausted);
    assert!(reader().hold_bytes(11));
}
