impl Serialize for Pictures<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        struct One<'a>(&'a File, i64);
        impl Serialize for One<'_> {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                let mut map = s.serialize_map(Some(4))?;
                map.serialize_entry("mimeType", self.0.mime)?;
                map.serialize_entry("id", &self.0.id)?;
                map.serialize_entry("dataURL", &self.0.url)?;
                map.serialize_entry("created", &self.1)?;
                map.end()
            }
        }
        s.collect_map(self.0.files.entries.iter().map(|file| (&file.id, One(file, self.0.now))))
    }
}
