        let mut out = Hashing { a: self.a.build_hasher(), b: self.b.build_hasher(), len: 0, relative: false };
        walk(root, sc, &mut out);
        let key = if self.collide { 0 } else { (u128::from(out.a.finish()) << 64) | u128::from(out.b.finish()) };
        (key, out.len, out.relative)
    }
}

