impl Dib<'_> {
    /// The pixel `x` of a row as red, green, blue and alpha.
        Some(match self.bits {
            32 => [*row.get(x * 4 + 2)?, *row.get(x * 4 + 1)?, *row.get(x * 4)?, *row.get(x * 4 + 3)?],
            24 => [*row.get(x * 3 + 2)?, *row.get(x * 3 + 1)?, *row.get(x * 3)?, 255],
            bits => {
                let per_byte = 8 / bits;
                let byte = *row.get(x / per_byte)?;
                let entry = usize::from((byte >> (8 - bits * (x % per_byte + 1))) & (0xff >> (8 - bits)));
                let p = self.palette.get(entry * 4..entry * 4 + 3)?;
                [p[2], p[1], p[0], 255]
            }
        })
    }

    /// Whether the mask makes pixel `x` of the picture's row `y` (from the top) clear.
        let from = if self.top_down { y } else { self.height - 1 - y };
        self.mask.and_then(|mask| mask.get(from * self.mask_stride + x / 8)).is_some_and(|byte| (byte >> (7 - x % 8)) & 1 == 1)
    }
}

