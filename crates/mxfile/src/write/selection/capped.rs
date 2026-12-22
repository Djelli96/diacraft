        if self.out.len() > self.cap { Err(WriteError::TooLarge(self.cap)) } else { Ok(()) }
    }
}

