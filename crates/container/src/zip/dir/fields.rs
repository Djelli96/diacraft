        let end = self.at.checked_add(n).ok_or_else(cut)?;
        let taken = self.bytes.get(self.at..end).ok_or_else(cut)?;
        self.at = end;
        Ok(taken)
    }

        Ok(u16::from_le_bytes(self.take(2)?.try_into().map_err(|_| cut())?))
    }

        Ok(u32::from_le_bytes(self.take(4)?.try_into().map_err(|_| cut())?))
    }

        Ok(u64::from_le_bytes(self.take(8)?.try_into().map_err(|_| cut())?))
    }
}

