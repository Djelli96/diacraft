#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cut {
    pub connects: bool,
}

impl Cut {
    /// Whether anything was left unread.
    pub(crate) fn any(&self) -> bool {
        self.shapes || self.lines || self.route_rows || self.long_routes || self.connects
    }

    /// What was left unread, in words for the command's answer.
    pub(crate) fn words(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.shapes {
            parts.push("the shapes past the first 10,000 of the page");
        }
        if self.lines {
            parts.push("the connectors past the first 100,000 of the page");
        }
        if self.route_rows || self.long_routes {
            parts.push("the routes of the connectors past the rows read for routing");
        }
        if self.connects {
            parts.push("the glue past the first 400,000 rows");
        }
        if parts.is_empty() {
            return String::new();
        }
        format!("the page was read in part for routing: {} were not read, so a route may go through what they hold", parts.join(" and "))
    }
}

