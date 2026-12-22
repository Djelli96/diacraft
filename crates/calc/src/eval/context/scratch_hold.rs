        let Some(total) = self.bytes.checked_add(bytes) else { return false };
        if !self.allowance.try_hold(bytes) {
            return false;
        }
        self.bytes = total;
        true
    }

        let freed = self.bytes.min(bytes);
        self.allowance.release(freed);
        self.bytes -= freed;
    }
}

impl Drop for ScratchHold {
    fn drop(&mut self) {
        self.allowance.release(self.bytes);
    }
}
