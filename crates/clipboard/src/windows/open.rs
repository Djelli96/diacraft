/// The clipboard while it is open. Each of `clipboard-win`'s setters makes its memory block or its metafile handle first and empties the clipboard
/// only then, when it is the setter that empties.

impl Board for Open {
    fn put(&mut self, format: &Format, bytes: &[u8], empty: bool) -> Result<(), ClipboardError> {
        match format.windows_data() {
            WindowsData::Text => {
                let text = to_windows(std::str::from_utf8(bytes).map_err(|_| ClipboardError::NotText)?);
                if empty { raw::set_string(&text) } else { raw::set_string_with(&text, NoClear) }.map_err(failed)
            }
            // A handle the system makes from the bytes, and owns once it holds it: a refusal leaves the EMF out.
            WindowsData::EnhancedMetafile => {
            }
            WindowsData::Memory => {
                let id = number(format)?;
                if empty { raw::set(id, bytes) } else { raw::set_without_clear(id, bytes) }.map_err(failed)
            }
        }
    }
}

