        self.attributes.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)).map(|(_, value)| *value)
    }

        self.name.eq_ignore_ascii_case(name)
    }

    /// The value of `key` as an alignment.
        match self.value(key)? {
            value if value.eq_ignore_ascii_case("left") => Some(Align::Left),
            value if value.eq_ignore_ascii_case("right") => Some(Align::Right),
            value if value.eq_ignore_ascii_case("center") => Some(Align::Centre),
            _ => None,
        }
    }
}

