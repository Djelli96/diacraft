//! The cells that make a connector one the VSDX application routes.
//!
//! **Why DiaCraft writes them.** The application's check of the files DiaCraft writes (on the project's test PC): a person dragged a shape that a DiaCraft connector was glued to; the glue held
//! and the end followed, but the legs tilted and the arrowhead stopped short of the shape, for the application did not route the connector again. The specification says just that of a
//! one-dimensional shape that is no connector: "a shape that isn't one never reroutes; its glued ends follow their targets by their formulas". **A
//! connector is a one-dimensional shape whose effective `ObjType` holds the routable flag 2 and not 4** (`visLOFlagsRoutable`), and a connector DiaCraft made, with no master and
//! no `ObjType` of its own, read the root style's 0, "the application chooses". **Glue to the whole of a shape is dynamic glue,** which `GlueType` 0 lets only the application's own dynamic connector
//! make and 2 allows, and the routable one-dimensional shapes of the corpus hold `GlueType` 2 on 17,268 of 17,359.
//!
//! **What a connector of DiaCraft's holds.** `ObjType` 2 and `GlueType` 2, plain values of its own: a connector is made with them (`connectors.rs`), so `connector.add`, the Connector tool,
//! AutoConnect, a dropped connector master and the connectors a layout makes have them, and every writer writes what the model holds (an `.odg` carries them in DiaCraft's data, as it
//! carries every cell it cannot say). **A connector of DiaCraft's that lacks them** (one an `.odg` reader read, which carries the route marker `User.DiaCraftRoute`) **is given them in a
//! save across to a VSDX type** (`across/onto.rs`), in the copy the writer is given, **and by a Save As of a drawing from a VSDX file** (`across/onto.rs` `for_splice`), in the drawing
//! itself, which is spliced into the file it was read from; **routing it again writes neither cell** (the cells say nothing to LibreOffice, and nothing is owed to what an older DiaCraft
//! made). **Left as they are:** a shape with no route marker (a file's own connector, routable already by its master, and a file's plain line, which the application does not route), a
//! fixed one-dimensional figure (no marker: `shapes.rs`), and a connector whose `ObjType` says something already (flag 1, 2 or 4: a person's choice of placement is kept) or holds a formula
//! of its own. `GlueType` is written only where it reads 0 and holds no formula of its own.
//!
//! **What DiaCraft does with them:** nothing. Its own routing takes a connector by its route marker and its glue, and reads neither cell, so a file read back routes as the
//! drawing did. The cells a connector holds are no reason to route it.
use super::obstacle::{ROUTABLE, flags_of, obj_kind};
use super::read::Reader;
#[cfg(kani)]
mod kani_proofs;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}
