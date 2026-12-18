//! The comparisons a list of blobs in memory makes when every stamp is the same, counted at the one place it compares two byte strings, and the bucket they are made in.

use super::*;

/// How many times two byte strings were compared, and how many bytes the left sides held.
#[derive(Default)]
struct Compared {
    calls: u64,
    bytes: u64,
}

impl Compared {
    /// The comparison of `put_stamped`, with each call counted.
    fn equal(&mut self) -> impl FnMut(&[u8], &[u8]) -> bool + '_ {
        move |held, new| {
            self.calls += 1;
            self.bytes += u64::try_from(held.len()).unwrap_or(u64::MAX);
            held == new
        }
    }
}

/// `n` different byte strings of one size that share all but their last four bytes, as a file made of collisions would hold them.
fn colliding(n: u32) -> Vec<Arc<[u8]>> {
    (0..n).map(|i| Arc::from([&[0x55u8; 60][..], &i.to_le_bytes()].concat())).collect()
}

fn copy_of(bytes: &Arc<[u8]>) -> Arc<[u8]> {
    Arc::from(bytes.to_vec())
}

/// The comparisons of `n` puts that each find at most the cap: the first compares with none, the second with one, and so on up to the cap.
fn expected_calls(n: u32) -> u64 {
    let cap = u32::try_from(BUCKET_MAX).unwrap();
    (0..n).map(|i| u64::from(i.min(cap))).sum()
}

#[test]
fn a_bucket_is_asked_about_at_most_the_cap_whatever_it_holds() {
    // A bucket made as no `add` would make it, to show that the walk alone is bounded.
    let bucket = StampBucket((0..1000).collect());
    let mut asked = 0usize;
    assert_eq!(
        bucket.find(|_| {
            asked += 1;
            false
        }),
        None
    );
    assert_eq!(asked, BUCKET_MAX);
    assert_eq!(bucket.find(|id| id == 1), Some(1));
    assert_eq!(bucket.find(|id| id == u32::try_from(BUCKET_MAX).unwrap()), None, "an entry past the cap is not asked about");
    assert_eq!(StampBucket::default().find(|_| true), None);
}

#[test]
fn a_bucket_takes_the_cap_and_no_more() {
    let mut bucket = StampBucket::default();
    for id in 0..u32::try_from(BUCKET_MAX).unwrap() {
        assert!(bucket.add(id));
    }
    assert!(!bucket.add(99), "a full bucket does not enter another");
    assert_eq!(bucket.0.len(), BUCKET_MAX);
    assert_eq!(bucket.find(|id| id == 99), None);
    assert_eq!(bucket.find(|id| id == 0), Some(0));
}

#[test]
fn n_colliding_byte_strings_cost_the_cap_for_each_and_not_n_squared() {
    let mut list = MemBlobs::new();
    let mut compared = Compared::default();
    let blobs = colliding(200);
    for (i, blob) in blobs.iter().enumerate() {
        let id = list.put_stamped(blob, "image/png", Stamp(0), &mut compared.equal()).unwrap();
        assert_eq!(id, BlobId(u32::try_from(i).unwrap()), "different bytes are different blobs, whatever their stamp");
    }
    assert_eq!(list.len(), 200);
    // 4n - 10 for a cap of four. A list that compared each with every one before it made 19,900.
    assert_eq!(compared.calls, expected_calls(200), "{} comparisons of 200 colliding byte strings", compared.calls);
    assert_eq!(compared.bytes, compared.calls * 64, "each comparison is of two byte strings of 64 bytes");
}

#[test]
fn a_byte_string_past_a_full_bucket_is_a_blob_of_its_own_and_the_rest_are_still_found() {
    let cap = u32::try_from(BUCKET_MAX).unwrap();
    let mut list = MemBlobs::new();
    let blobs = colliding(cap + 1);
    for blob in &blobs {
        list.put_stamped(blob, "image/png", Stamp(0), &mut |held, new| held == new).unwrap();
    }
    assert_eq!(list.len(), BUCKET_MAX + 1);
    let mut compared = Compared::default();
    let first = list.put_stamped(&copy_of(&blobs[0]), "image/png", Stamp(0), &mut compared.equal()).unwrap();
    let last_held = list.put_stamped(&copy_of(&blobs[BUCKET_MAX - 1]), "image/png", Stamp(0), &mut compared.equal()).unwrap();
    assert_eq!((first, last_held), (BlobId(0), BlobId(cap - 1)));
    assert_eq!(compared.calls, 1 + u64::from(cap), "the first is found by the first comparison, the last by the cap's");
    let past = &blobs[BUCKET_MAX];
    let again = list.put_stamped(&copy_of(past), "image/png", Stamp(0), &mut compared.equal()).unwrap();
    assert_eq!(again, BlobId(cap + 1), "not joined: the list compares what is in the bucket and the bucket is full");
    assert_eq!(list.put_stamped(past, "image/png", Stamp(0), &mut |held, new| held == new).unwrap(), BlobId(cap), "found by its address");
    assert_eq!(list.len(), BUCKET_MAX + 2);
    assert_eq!(compared.calls, 1 + u64::from(cap) + u64::from(cap), "a full bucket costs the cap");
}

#[test]
fn the_put_of_the_sink_is_the_same_put_with_the_stamp_of_the_bytes() {
    let mut list = MemBlobs::new();
    let blobs = colliding(6);
    let ids: Vec<u32> = blobs.iter().map(|blob| list.put(blob, "image/png").unwrap().0).collect();
    assert_eq!(ids, [0, 1, 2, 3, 4, 5]);
    assert_eq!(list.put(&copy_of(&blobs[3]), "image/png").unwrap(), BlobId(3));
    assert_eq!(list.len(), 6);
}
