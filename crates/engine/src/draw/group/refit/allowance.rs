
/// The most rows of the groups' own `Geometry`, `Connection` and `Control` sections that **one edit** carries, **in all**: 20,000. A group a `.odg` is read into
/// has four of them, so this is the own points of 5,000 groups (a group with a shape of its own has a few dozen). A row counts for the points it holds (a line for
/// one, an ellipse for three), because a point is two writes: the most an edit writes for them is 40,000 cells, about half a second at the rate measured (13 us a
/// write). A group with more than what is left of the allowance is left as it was, and said, **before any of its rows is read or written**: a sheet of 100,000
/// rows would be 200,000 writes for the edit of one member, and 10,000 groups of 999 rows ten million.

/// The most connectors that **one edit** tries to route again, **in all** (the connectors glued to the groups it refitted, whatever the number of groups and of
/// pages): 500. A route is made from the shapes the connector's ends are glued to and costs more than a cell, and a try costs the same whatever comes of it, so
/// it is the tries that are counted. Past the most the ends are where the commit put them (they follow the frame), the route is the one the connector had, and
/// the connector is said.
pub const MAX_REROUTED: usize = 500;

/// What one edit may spend, **in all** (a cap for each group, or for each page, would be a cap times their number): the members whose boxes it reads
/// ([`MAX_REFIT_MEMBERS`]), the rows of their own points it carries ([`MAX_OWN_POINT_ROWS`]) and the connectors it tries to route again ([`MAX_REROUTED`]).
        Allowance { members: MAX_REFIT_MEMBERS, own_points: MAX_OWN_POINT_ROWS, rerouted: MAX_REROUTED }
    }
}

