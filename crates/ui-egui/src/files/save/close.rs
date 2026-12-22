            Ok(_) => self.ui.backstage = None,
            Err(e) => self.set_notice(&e.to_string()),
        }
    }
