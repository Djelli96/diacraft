use crate::support::{Rest, TempDir, Window, press, run_command};

                run_command(&mut w, "window.askShapeData", json!({"id": id}));
                w
