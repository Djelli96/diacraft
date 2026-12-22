        Ok(Atoms {
            clipboard: port.atom("CLIPBOARD")?,
            manager: port.atom("CLIPBOARD_MANAGER")?,
            targets: port.atom("TARGETS")?,
            timestamp: port.atom("TIMESTAMP")?,
            multiple: port.atom("MULTIPLE")?,
            save_targets: port.atom("SAVE_TARGETS")?,
            incr: port.atom("INCR")?,
            atom: port.atom("ATOM")?,
            atom_pair: port.atom("ATOM_PAIR")?,
            integer: port.atom("INTEGER")?,
            null: port.atom("NULL")?,
            utf8: port.atom("UTF8_STRING")?,
            string: port.atom("STRING")?,
            text: port.atom("TEXT")?,
            clock: port.atom("DIACRAFT_CLIPBOARD_TIME")?,
            answers: [port.atom("DIACRAFT_CLIPBOARD_DATA_A")?, port.atom("DIACRAFT_CLIPBOARD_DATA_B")?],
            save: port.atom("DIACRAFT_CLIPBOARD_SAVE")?,
        })
    }
}

