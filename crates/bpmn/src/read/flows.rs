//! The flows of a model: sequence and message flows, associations and data associations.

use diacraft_container::xml::El;

use super::{Documentation, Reader};
use crate::error::Error;
use crate::raw::{Inside, Owner, RawFlow, Ref, Sort};

impl<'a> Reader<'a> {
    pub(super) fn message_flow(&mut self, el: &'a El) -> Result<(), Error> {
        self.flow(el, Sort::Message, Inside::default())
    }

    /// Reads a flow whose two ends are attributes.
    pub(super) fn flow(&mut self, el: &'a El, sort: Sort, inside: Inside) -> Result<(), Error> {
        let source = self.reference(el.attr("sourceRef"), "sourceRef");
        let target = self.reference(el.attr("targetRef"), "targetRef");
        self.any_flow(el, sort, inside, vec![source], Some(target))
    }

    /// Reads an association that brings data into an activity or an event, or takes it out.
    pub(super) fn data_association(&mut self, el: &'a El, sort: Sort, inside: Inside) -> Result<(), Error> {
        self.any_flow(el, sort, inside, Vec::new(), None)
    }

    fn any_flow(&mut self, el: &'a El, sort: Sort, inside: Inside, sources: Vec<Ref<'a>>, target: Option<Ref<'a>>) -> Result<(), Error> {
        let id = self.own(el, Owner::Flow(self.raw.flows.len()));
        let name = self.words(el, "name", id);
        let holds_data = matches!(sort, Sort::Input { .. } | Sort::Output { .. });
        let mut flow = RawFlow { id, name, documentation: "".into(), sort, sources, target, inside };
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            match child.local() {
                "conditionExpression" => {
                    if let Sort::Sequence { has_condition } = &mut flow.sort {
                        *has_condition = true;
                    }
                    reader.own(child, Owner::Other);
                    reader.expression(child, id, "");
                }
                "sourceRef" if holds_data => {
                    let source = reader.text_reference(child, "sourceRef");
                    flow.sources.push(source);
                }
                "targetRef" if holds_data => flow.target = Some(reader.text_reference(child, "targetRef")),
                // How the data changes on its way is the program's that runs the process.
                "transformation" | "assignment" if holds_data => {
                    reader.own(child, Owner::Other);
                }
                _ => reader.other(child, &mut documentation),
            }
            Ok(())
        })?;
        flow.documentation = self.finish(documentation.gathered, id);
        self.raw.flows.push(flow);
        Ok(())
    }
}
