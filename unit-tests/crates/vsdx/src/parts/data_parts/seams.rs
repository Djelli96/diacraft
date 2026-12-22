pub fn rowset_of_bytes(bytes: &[u8]) -> Option<Rowset> {
    let root = diacraft_opc::xml::parse_with(bytes, &diacraft_opc::xml::XmlLimits::default()).ok()?;
    read_rowset(&root)
}

