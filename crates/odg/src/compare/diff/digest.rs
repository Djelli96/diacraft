
/// A 128-bit digest: two SipHash states started differently, fed the same.
        let (mut a, mut b) = (DefaultHasher::new(), DefaultHasher::new());
        0x5A_u8.hash(&mut a);
        0xA5_u8.hash(&mut b);
        Digest(a, b)
    }

        (u128::from(self.0.finish()) << 64) | u128::from(self.1.finish())
    }
}

