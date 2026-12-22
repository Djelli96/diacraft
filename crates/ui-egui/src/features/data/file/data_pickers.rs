
/// The desktop app's native choosers of a file a data set is read from (`DiacraftApp::with_data_pickers`): a workbook, a text file, and either.
#[derive(Clone)]
pub struct DataPickers {
    pub workbook: FilePicker,
    pub text: FilePicker,
    pub any: FilePicker,
}

impl DataPickers {
        match wanted {
            Wanted::Workbook => Arc::clone(&self.workbook),
            Wanted::Text => Arc::clone(&self.text),
            Wanted::Any => Arc::clone(&self.any),
        }
    }
}

