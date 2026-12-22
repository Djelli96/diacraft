        let mut share = Share::new(mode);
        share.keyer.collide = true;
        share
    }

        let len = u64::try_from(entry.stream.len()).unwrap_or(u64::MAX);
        if T::table(self).put(key, entry) {
            self.streams = self.streams.saturating_add(len);
        }
    }
impl Sink for Recording {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}
