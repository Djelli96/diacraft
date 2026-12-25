//! The style of a shape written as a new element: the attributes that draw what the shape shows, and what a reader makes of them beside its cells.

use diacraft_doc::{CellAddr, Owner, Sheet, SheetRef};

use super::native_style::native_style_filled;
use super::{Editor, NewShape, native_style_as};
use crate::ext::native::Display;
use crate::write::styling::fx::{self, Fill};
use crate::write::styling::stylemap::Op;
use crate::write::styling::{gradient, held, shadow};

impl Editor<'_, '_> {
    /// The attributes of the style, the cells they say, and the display forms among them, for the new shape `n` whose cells are `sheet`. The shadow and the gradient are the ones the shape shows, and
    /// the cells that say another stay the shape's own in DiaCraft's data. `read`: the shape is one an `.odg` reader made.
    pub(in crate::write) fn shown_style(&self, n: &NewShape, sheet: &Sheet, read: bool) -> (Vec<Op>, Vec<&'static str>, Display) {
        let look = shadow::shown(&self.resolver, &n.at, sheet);
        let followed = self.followed_gradient(n, sheet, read);
        let (_, mut ops, mut names) = match followed {
            Some(fill) => native_style_filled(&look, read, fill),
            None => native_style_as(&look, &[], read, true),
        };
        held::graphic_ops_said(&n.shape, &mut ops, &mut names);
        crate::ext::native::gradient::say_solid(&mut ops, &self.resolver, &SheetRef::Shape(n.at.clone()), sheet);
        let ops = if read || self.work.model_path { self.in_cell_units(ops, sheet) } else { ops };
        let mut display = fx::display_of(sheet, &ops, read);
        shadow::unsay(sheet, &look, &ops, &mut names, &mut display);
        if followed.is_some() {
            gradient::unsay(sheet, &ops, &mut names, &mut display);
        }
        (ops, names, display)
    }

    /// The gradient the shape shows that its own cells do not say. A shape an `.odg` reader made has a gradient of its own only from a master, from its own switch or from a pattern of cells: any
    /// other one is the gradient of its common style, which the new element names again.
    fn followed_gradient(&self, n: &NewShape, sheet: &Sheet, read: bool) -> Option<Fill> {
        let Owner::Page(page) = n.at.owner else { return None };
        if read && n.shape.master.is_none() && !gradient::is_switched_on(sheet) && !self.has_gradient_pattern(n) {
            return None;
        }
        gradient::followed(sheet, self.work.shown.gradients.get(&(page, n.shape.id)))
    }

    /// Whether the pattern the shape has, its own or an inherited one, is one of the patterns that are gradients.
    fn has_gradient_pattern(&self, n: &NewShape) -> bool {
        let found = self.resolver.resolve(&SheetRef::Shape(n.at.clone()), &CellAddr::direct("FillPattern"));
        found.and_then(|found| found.value.cell?.value.as_ref()?.number()).is_some_and(|pattern| (25.0..=40.0).contains(&pattern))
    }
}
