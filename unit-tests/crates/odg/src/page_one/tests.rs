use super::{display_of, names_its_master, read};
use crate::write::splice::styles::newstyles::style_name;

/// Every name comes back from what is written of it, and the one name has no display name.
#[test]
fn a_name_is_read_from_the_master_page_it_is_written_on() {
    for page in ["Page 1", "Page 2", "page 1", "Page  1", "Page_20_1", "Background", ""] {
        let master = style_name(page);
        let display = display_of(&master, page);
        assert_eq!(display.is_none(), page == "Page 1", "{page}");
        assert_eq!(names_its_master(page), page == "Page 1", "{page}");
        assert_eq!(read(display.as_deref(), &master), page);
    }
    // Where the name of the master page is taken, the display name says the page's.
    assert_eq!(display_of("Page_20_1_2", "Page 1").as_deref(), Some("Page 1"));
    assert_eq!(read(None, "Page_20_2"), "Page_20_2", "the name of a master page of another program");
}
