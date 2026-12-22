//! (Lock "stops shapes on the layer from being selected,
//! moved or edited"): **a command that changes the drawing refuses a shape it names by its `ID` that is on a locked layer**, in words that name the layer, and changes nothing.
//! The window cannot select such a shape; this is the same rule for a program that names one.
//!
//! The rule is the registry's, not each command's: it is asked of every command before it runs ([`refuse`], from `Session::check`), so a command added later cannot skip it.
//!
//! * **Which commands.** Every command that is journaled (a query, which only reads, still answers): the shapes it names are the `ids` it is given and its `id`, except for the
//!   commands of [`ID_NAMES_NO_SHAPE`], whose `id` is a page's, a master's or a stencil's, the `container` of a `container.*` command (it is changed: its members and its box), the `lane` or `phase` of a `swimlane.*` command and the `shapes` of `data.link`, `data.unlink` and `data.autolink`. A connector's ends (`from`, `to`, `target`) are not edits of the shapes they are glued to: the
//!   layers' Glue box governs them (`draw::layers::glue_refusal`).
//! * **A call that only reads is no edit**. A command that reads and writes in one call is journaled, as a command that can write is, so the journal flag cannot tell its reads
//!   from its writes: [`READ_UNLESS_GIVEN`] lists those commands with the keys that make a call a write, and a call that gives none of them answers about a shape on a locked layer. Every other
//!   command that reads is a query of its own (`shape.behavior`, `sheet.get`) and is not journaled.
//! * **A command that passes over a shape on a locked layer** ([`PASSES_OVER_LOCKED`]) is not refused here: it leaves that shape as it is, changes the others and names the shape in its
//!   answer, and is refused in the same words when every shape it names is on one (`hyperlink.add`: a link given to the shapes selected).
//! * **A `sheet.*` call**: its `id` is a shape of a page unless it names a `master` (a master's shape, which no page's layer locks), and a `sheet.set_cells` call names a
//!   shape in each of its writes that names one (a write that names any sheet key names its sheet whole, else it takes the call's): one on a locked layer refuses the whole call.
//! * **Which page.** The page the command names, else the first page that holds every shape named (the pages that are not backgrounds first), else the first page that is not a background: the page the commands themselves work on (`page_for`).
//! * **Which shapes.** Each shape by its own `LayerMember`, as the window's pointer reads it ([`crate::draw::layers::first_locked`]).
//! * **What it costs.** A drawing none of whose pages has a locked layer costs the read of each page's table and no walk of any page.
use super::CommandSpec;
use crate::Session;
        Some(Value::Array(items)) => items.iter().take(super::params::MAX_IDS).filter_map(whole).collect(),
        ids.extend(items.iter().take(super::params::MAX_IDS).filter_map(whole));
/// (`sheet_keys_of`), and one that names a master's shape, a page's own sheet, a style or the document names no shape of a page. At most [`super::sheet::MAX_WRITE_ITEMS`]
    for item in items.iter().take(super::sheet::MAX_WRITE_ITEMS) {
        let Value::Object(write) = item else { continue };
        let keys = super::sheet::sheet_keys_of(p, write);
            None | Some(Value::Null) => None,
            Some(v) => match v.as_u64().and_then(|n| u32::try_from(n).ok()) {
                Some(page) => Some(page),
                // The command refuses a page that is no whole number in its own words.
                None => return Ok(()),
            },
        };
        refuse_group(s, spec, named, &ids)?;
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
        for spec in super::super::command_specs() {
        let specs = super::super::command_specs();
            let listed = super::super::param_keys(spec.params).unwrap();
            let listed = super::super::param_keys(spec.params).unwrap();
        let specs = super::super::command_specs();
        let specs = super::super::command_specs();
            assert!(super::super::param_keys(spec.params).unwrap().contains(&"ids"), "{id}: it names shapes by `ids`");
}
