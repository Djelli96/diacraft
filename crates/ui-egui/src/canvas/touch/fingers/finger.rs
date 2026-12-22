    since: Duration,
    /// It has gone more than [`SLOP`] points from where it came down.
        self.at = at;
        self.moved |= (at - self.start).length() > SLOP;
    }

    /// Whether lifting it now would be a tap.
        !self.moved && now.saturating_sub(self.since) <= TAP_TIME
    }
}

