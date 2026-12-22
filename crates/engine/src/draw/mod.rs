//! Every function here edits a [`Document`] and nothing else, so a command makes one undo step of it (`Session::edit`), and a test or a
//! tool can build a page without the session. The commands (`cmd/shape.rs`, `cmd/connector.rs`) check their parameters, convert paper
//! inches to drawing units, and call these.
//!
//! * [`shapes`]: drop an instance of a master, move, resize, delete. [`drop_scale`]: what a drop does on a page of another drawing scale than the master's (the range of eight);
//!   [`page_sized`]: what a drop does with a master that takes the page's size and stands on its middle.
//! * [`arrange`]: rotate, flip, drawing order and align; [`scale`]: several shapes, or a group, resized as one.
//! * [`placement`] and [`line_ends`]: what the Size & Position window sends and reads: the pin, one size for several shapes, a line's ends and
//!   length, and where a shape is; [`place`]: an absolute place for the pins of many shapes.
//! * [`clipboard`]: copy, cut, paste and duplicate; [`group`]: group and ungroup; [`lift`] carries a shape's cells from one frame to another
//!   so that it draws where it did; [`remap`] gives a copy the `ID`s of its own in the formulas that name its shapes; [`scan`] walks a page
//!   once for the commands that take many `ID`s.
//! * [`local`]: a member that is an instance carries its master's `Geometry` itself, so that a reader that does not know the master draws it (
//!   kept); [`nested`]: it holds its `Width`, `Height`, `PinX` and `PinY` as formulas of its group, as a file's does.
//! * [`change`]: Change Shape: shapes swapped for another master, keeping their place, size, text, formatting, data and glue; `change_copy`: the cells the
//!   new master's `ReplaceCopyCells` names, carried over whatever the locks say.
//! * [`double_click`]: what a double click on a shape does as far as its `EventDblClick` says: a group whose cell calls `OPENGROUPWIN()` opens nothing and the status bar says
//!   there are no group windows (OPENGROUPWIN).
//! * [`shapeops`]: Union, Combine, Fragment, Intersect and Subtract, Join and Trim, and Offset and Fit Curve, on the path library
//!   the Craft apps share.
//! * [`garden`] and [`panel`]: the rules that follow an edit of a raised bed garden or an electrical panel.
//! * [`alt_text`]: the title and the description of a shape, a page and a master, found through the master and set to the sheet's own row; [`accessibility`]: the first check over a drawing's pages and top-level
//!   shapes, five rules, which only reads.
//! * [`text_edit`]: the text of a shape: replace it, or a range of its characters with its runs and fields kept.
//! * [`text_box`]: the shape the Text tool makes, a box of text with no master; [`text_block`]: a shape's text block on its own, where it is, and
//!   moving, resizing and turning it.
//! * [`connectors`]: add a connector glued at its ends, move an end. **Glue** is a `Connect` row and a formula on the end cell that names
//!   the target's connection point (`PAR(PNT(Sheet.<id>!Connections.X<n>,Sheet.<id>!Connections.Y<n>))`), so a recalculation moves the end.
//! * [`route`]: the right-angle route, written as `Geometry` rows with values after each recalculation.
//! * [`routable`]: the cells that make a connector one the VSDX application routes again, `ObjType` 2 and `GlueType` 2, which a connector made here holds and one of DiaCraft's that lacks
//!   them is given when it is routed again, saved across to a VSDX type or saved with Save As from a VSDX file.
//! * [`obstacle`]: which shapes a route goes round (placeable by `ObjType`, a group of members, hidden layers, guides) and the write that gluing a connector makes
//!   [`behavior`]: the Behavior dialog's Placement tab as cells, `shape.behavior` and `shape.set_behavior`.
//! * [`protection`]: the 25 locks of the `Protection` section as the Protection dialog sets them, `shape.protection` and `shape.protect`.
//! * [`routing`]: the page's routing settings, the Layout and Routing tab's cells, and the new route a new page style asks of the connectors that follow
//!   the page; `style` holds the routing styles.
//! * [`route_scene`]: the page's routing scene, which a session keeps and puts right by pointer: the obstacles and the legs of the connectors as the router takes them, and the page's
//!   routing cells as its settings.
//! * [`settle`]: after an edit, the recalculation of what it changed and what reads it (through `calc`, not of the whole page), and the routes
//!   of the connectors it moved.
//! * [`worked`]: a cell that holds a formula and no saved value, read as the picture draws it (by what the formula works out to) by the readers that edit and pick: the commands' reader,
//!   the pointer's scene and the group's text target, with the steps for it shared by all the readers of one command.
//! * [`page_setup`], [`page_fit`], [`pages`] and [`paper`]: a page's size, orientation, drawing scale, printer paper and Auto Size, the growth of
//!   a page that has it on, and deleting and reordering pages.
//! * [`ruler_grid`]: a page's grid kind, minimum spacing and origin and its rulers' subdivisions and zero, per axis: the Ruler & Grid dialog's cells.
//!
//! **Why a command writes the route and no hook does.** A route is not a formula's result: it depends on the exit directions of the two
//! connection points and on a rule that later work replaces. If recalculation wrote it, every `calc::commit` (a file open, a cell edit
//! through some future command) would rewrite geometry the user may have changed by hand; and an undo step would hold a route that a
//! hook then recomputes. Here only the commands that move an end write rows, on exactly the connectors they moved, and an undo step
//! simply holds the rows that were there.

pub mod accessibility;
pub mod actions;
mod align_box;
pub mod alt_text;
mod arrange;
mod array;
mod autoconnect;
mod behavior;
mod behavior_tab;
mod beside;
pub mod callout_fields;
pub mod callout_preview;
pub mod callouts;
mod change;
mod change_copy;
mod change_ids;
mod clipboard;
pub mod comments;
pub(crate) mod component_tags;
mod connectors;
pub mod container;
pub mod controls;
pub mod convert_group;
pub mod data_graphic;
pub mod decor;
mod diagram_copy;
mod distribute;
pub mod double_click;
pub(crate) mod drop_scale;
mod entry_names;
mod external;
pub mod fields;
pub mod find;
mod fit_drawing;
pub(crate) mod floorplan;
mod forget;
pub mod garden;
mod glue;
mod group;
pub mod group_drop;
mod hand;
mod jump_settings;
mod jumps;
mod label;
mod label_line;
mod landing;
pub mod layers;
mod lift;
mod line_ends;
mod line_glue;
mod link_page_ref;
pub mod links;
mod local;
#[cfg(test)]
mod loops_cost;
mod members;
pub mod move_lock;
pub(crate) mod names;
mod nested;
mod obstacle;
mod obstacle_detour;
mod odg_glue;
pub(crate) mod one_point;
pub mod overlap;
mod page_fit;
pub(crate) mod page_index;
mod page_setup;
pub(crate) mod page_sized;
mod pages;
pub mod panel;
pub mod paper;
pub mod pen;
pub mod pictures;
mod place;
mod placement;
pub mod protect;
pub mod protection;
mod read;
#[cfg(test)]
pub(crate) use read::{FINDS, POINT_READS};
mod refit;
pub mod relayout;
mod remap;
mod rename;
mod reroute;
mod reverse;
pub(crate) mod routable;
pub mod route;
mod route_clear;
#[cfg(test)]
mod route_cost;
pub(crate) mod route_scene;
pub mod routing;
mod rows;
pub mod ruler_grid;
mod scale;
mod scan;
pub mod screen_tip;
mod select;
mod settle;
pub mod shapedata;
pub mod shapedata_sets;
mod shapeops;
mod shapes;
pub mod sheet;
mod sheet_copy;
mod sheet_follow;
pub mod sheet_rows;
mod slant_glue;
mod style;
mod text_block;
mod text_box;
mod text_edit;
pub(crate) use text_edit::unfit_char;
pub(crate) mod ties;
mod unpaged;
pub(crate) mod walkglue;
pub mod worked;

use std::sync::Arc;

pub use align_box::{Skipped as UnfittedShape, Updated as BoxesUpdated, update as update_alignment_box};
pub use arrange::{Align, FlipAxis, Flipped, Stack, Turn, Turned, align_shapes, flip_shapes, order_shapes, rotate_shapes, turn_shapes};
pub use array::{ArrayGrid, Between, array_shapes};
pub use autoconnect::{AutoConnected, DEFAULT_GAP, autoconnect, autoconnect_centre, autoconnect_join, neighbour};
pub use behavior::{Behavior, BehaviorChange, Placement as PlacementBehavior, Plow, set_behavior, shape_behavior};
pub use behavior_tab::{Change as TabChange, Content, Field as TabField, Resize, Select, Values as TabValues};
pub(crate) use beside::{Beside, set_beside};
pub use change::{
    Changed, Glued, MAX_CHANGED_SHAPES, MAX_DATA_ROWS, MAX_NEW_MEMBERS, MAX_RECONNECTED_ENDS, Reglued, Replacement, Skipped, change_shapes,
    swapping_locked,
};
pub use clipboard::{
    Clipboard, ClipboardPicture, MAX_COPY_SHAPES, MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE, PICTURE_PPI, PICTURE_TIME, PasteRoute, Pasted, PictureBudget,
    PictureError, Placement, Raster, copy_page, copy_shapes, cut_takes, duplicate_shapes, page_shapes, paste_shapes,
};
pub(crate) use clipboard::{carry_layers, check_cut, cut_copy, cut_remove, paste_step, transfer_shapes};
pub use connectors::{
    ConnectorInfo, End, EndGlue, Which, add_connector, add_connector_above, attach_connector, attach_connector_above, connector_info,
    reconnect_connector,
};
pub(crate) use connectors::{ImportedEnd, imported_connector, imported_line};
pub use diagram_copy::{
    DiagramCopy, DrawingBudgets, DrawioOptions, DrawioSave, SceneMade, SceneRequest, copy_diagram, make_scene, save_drawio, save_drawio_in_picture,
    save_drawio_within, save_drawio_within_budgets, save_drawio_within_rows,
};
pub(crate) use diagram_copy::{line_thickness, scene_refused};
pub use distribute::{Along, Guided, LEAST as DISTRIBUTE_LEAST, Way, distribute_count, distribute_shapes, distribute_with_guides};
pub use drop_scale::{
    Class as DropClass, EDGE_TOLERANCE as DROP_EDGE_TOLERANCE, Follow, RANGE as DROP_RANGE, class_of as drop_class_of, scale_of, usable_length,
};
pub(crate) use external::insert_link;
pub use external::paper_step as paste_step_on_paper;
pub use fit_drawing::{FitPlan, Fitted, Margins as FitMargins, PaperBox, contents_box, fit_to_drawing, plan_fit};
pub use group::{Grouped, MAX_GROUP_DEPTH, MAX_UNGROUP_MEMBERS, Ungrouped, group_shapes, ungroup_shapes};
pub(crate) use group::{ungroup_names_a_graphic, ungroup_takes_nothing_apart};
pub use hand::{ConnectorPath, HAND_EDITED, LegSubject, MAX_HAND_POINTS, connector_path, edit_leg, leg_subject, moved_route, reset_connectors};
pub use jump_settings::{JumpChange, LineJumpSettings, line_jump_settings, set_line_jumps};
pub(crate) use jumps::refresh as refresh_jumps;
pub use jumps::{MAX_JUMP_ROWS, MAX_PARTICIPANTS as MAX_JUMP_PARTICIPANTS};
pub use line_ends::{set_end, set_length};
pub use local::MAX_LOCALISED_WORK;
pub(crate) use local::{below, charge_all, localise_geometry, unlink_master};
pub use members::{Removed, add_to_group, remove_from_group};
pub(crate) use nested::tie_to_group;
pub use page_fit::{MAX_SHIFT_SHAPES, enlarge_page, fit_page};
pub(crate) use page_setup::set_size_with_origin;
pub use page_setup::{
    MAX_PAGE_INCHES, MIN_PAGE_INCHES, PageSetup, PaperChoice, PaperSetup, ScaleChoice, ScaleSetup, SizeChoice, copy_setup, drawing_length_code,
    length_unit, read_setup, set_auto_size, set_orientation, set_paper, set_scale, set_size, set_units,
};
pub use pages::{
    Deleted, Duplicated, Moved, Retyped, add_background_page, delete_page, duplicate_page, move_page, put_page_after, set_background, set_page_type,
};
pub use place::{Placed, place_shapes};
pub use placement::{Glue, LineEnd, LineFacts, PinAt, Place, ShapePlacement, SizedShapes, pin_shapes, placements, size_shapes};
pub(crate) use read::Reader;
pub use read::{ConnectionPoint, Frame, Pose, connection_points, connection_points_within, shape_corners, shape_frame, units_per_inch};
pub use refit::{Left, MAX_LEFT_LISTED, MAX_OWN_POINT_ROWS, MAX_REFIT_MEMBERS, MAX_REROUTED, Refit, refit_groups};
pub(crate) use remap::{freeze_refs_of, may_name_by_id, rewrite_refs, sheet_refs};
pub use rename::is_built_in_style;
pub(crate) use rename::{Renaming, level_of, reads_style};
pub use reroute::{MAX_CROSSING_POINT_ROWS, MAX_CROSSING_ROWS, Reroute, connector_reroute, set_reroute};
pub use reverse::{MAX_REVERSE_ROWS, NotReversed, Reversal, reverse_ends};
pub use rows::cubic::curved_line;
pub use scale::{MAX_SCALED_MEMBERS, Scaled, left_alone, resize_shapes, set_factors};
/// For the Kani harnesses of the crate (`crate::kani_proofs`).
#[cfg(kani)]
pub(crate) use scale::{carry as scale_carry, factor as scale_factor};
#[cfg(test)]
pub(crate) use scan::NODES_WALKED;
pub use scan::page_holding;
pub(crate) use scan::{Named, find_named, scan};
pub use select::{
    Choices, Kind as SelectKind, LayerInfo, LayerPick, MAX_SELECT_POINTS, MAX_SELECT_REGION_SHAPES, MAX_SELECT_TYPE_SHAPES, MAX_SELECT_WORK,
    MAX_SHAPE_POINTS, Picked, Role as SelectRole, TypeQuery, by_region, by_type, choices as select_choices,
};
#[cfg(test)]
pub(crate) use settle::SETTLES;
pub(crate) use settle::{EditRoutes, follow_imported, route_imported};
pub use settle::{MAX_ROUTED_PER_EDIT, MAX_WORK_PER_EDIT, settle, settle_forced, settle_pages};
pub(crate) use settle::{route_recalculated, route_recalculated_on_within, route_recalculated_pages, settle_cells_on_pages, settle_part_names};
pub use shapeops::{Args as ShapeOpsArgs, MAX_OFFSET as MAX_SHAPE_OPS_OFFSET, MIN_OFFSET as MIN_SHAPE_OPS_OFFSET};
pub use shapeops::{MAX_OPERANDS as MAX_SHAPE_OPS_OPERANDS, MAX_PRODUCED as MAX_SHAPE_OPS_PRODUCED};
pub use shapeops::{Made, Op, check as check_shape_ops, run as shape_ops, run_with as shape_ops_with};
pub use shapes::{
    DropInfo, MAX_CONNECTORS_ALONG, ShapesMoved, delete_shapes, drop_shape, drop_shape_above, drop_shape_following, glued_connectors, move_shapes,
    move_shapes_leaving, resize_shape,
};
pub(crate) use shapes::{apply_membership, drop_shape_from, left_words, page_stats};
pub use style::{
    ConnectorStyle, Flow, PathStyle, RouteStyle, StyleChoice, connector_style, lean_of, page_style, route_style_of, set_connector_route_style,
    set_connector_style, set_page_route_style, set_page_style,
};
pub(crate) use style::{path_style, style_of};
pub(crate) use text_block::reading_direction;
pub use text_block::{BlockPlace, move_text_block, resize_text_block, rotate_text_block, text_block_in_frame, text_block_place};
pub(crate) use text_block::{TextExtent, texts_box};
pub use text_box::{TextBoxInfo, add_text_box_above};
pub use text_edit::{TextField, TextView, set_text, set_text_range, shown_parts_with, shown_text_view, text_edit_refusal, text_view};
pub(crate) use text_edit::{kept_over, master_text, replaced, shown_parts, shows_something};
/// For the Kani harnesses of the crate (`crate::kani_proofs`).
#[cfg(kani)]
pub(crate) use {
    change::glue_index,
    odg_glue::{axes_of, better_of, id_of},
    select::box_inside,
};
#[derive(Debug, Clone, PartialEq, Eq)]
        Problem { bad_params: true, message: message.into(), stencil_unavailable: None, not_loaded: None }
        Problem { bad_params: false, message: message.into(), stencil_unavailable: None, not_loaded: None }
            None => crate::error::failed(cmd, self.message),
        }
pub fn require_shape_ref(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
