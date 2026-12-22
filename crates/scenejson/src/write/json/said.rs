impl Serialize for Said<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Setting::Number(n) => Num(*n).serialize(s),
            Setting::Text(word) => s.serialize_str(word),
            _ => s.serialize_none(),
        }
    }
}
