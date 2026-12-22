//! The site's checks over the pages `cargo xtask help --write` makes: the committed pages are what the help tree makes, and a tree with help topics beside the
//! guides makes pages that pass every check a page passes, with their structured data and their place in the sitemap.

use std::fs;
use std::path::Path;

use xtask::help::keys::Keys;
use xtask::help::site::{MARK, verify, write};

use super::app_tests::Dir;
    publish(&root.join("help/topics/design/page-setup.md"));
}
