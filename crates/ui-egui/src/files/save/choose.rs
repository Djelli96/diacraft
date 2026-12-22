            }
            return;
        }
        let Some(picker) = self.saving.picker.clone() else {
            self.set_notice("Saving to a new file needs a file dialog, which this build does not have.");
            return;
        };
