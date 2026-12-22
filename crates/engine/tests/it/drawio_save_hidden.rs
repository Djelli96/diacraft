//! A hidden shape and a hidden connector saved as a draw.io file: `visible="0"` hides the cell, and what it draws when it
//! is shown again is written as for the same cell shown: its outline, its fill, its line and its route.

use crate::drawio_save_shapes::{cell, reopen, save, style_of};
