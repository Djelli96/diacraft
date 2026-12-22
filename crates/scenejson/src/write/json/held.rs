impl Serialize for Held<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let Held(binding, target) = self;
        let mut map = s.serialize_map(None)?;
        map.serialize_entry("elementId", target)?;
        map.serialize_entry("mode", &binding.mode)?;
        map.serialize_entry("fixedPoint", &binding.fixed_point.as_ref().map(Point))?;
        map.serialize_entry("focus", &binding.focus.map(Num))?;
        map.serialize_entry("gap", &binding.gap.map(Num))?;
        map.end()
    }
}
