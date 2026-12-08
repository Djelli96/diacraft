//! Computers and Monitors (`computers`, GUID series 18; the Computers and Devices, renamed): the 12 masters of
//! in DiaCraft's order, drawn by the Network family (`family_network.rs`), and DiaCraft's own Storage, which stays.
//!
//! Laptop keeps the identity the first batch gave it. Desktop, Tablet, the servers, the phones, the printer and the user move to the stencils where the reference has them: their masters
//! stay here, **hidden**, under their old identities, so that a drawing that holds one opens as it was, and their old ids and names find the masters that replace them.
//!
//! **Original figures.** Each master of the first batch is a pictogram made by the functions of `network::glyphs` (the glyph kit Network Devices shares), with the label under it. A server of a
//! role is a tower with a small badge of the role (a cylinder, a globe, a folder, an envelope, a window, a printer): generic metaphors, no vendor's mark.

use super::kit;
use super::network::fields::device;
use super::network::glyphs::{self, Pane};
use super::{MasterSpec, More, Outline, OwnedPath, Point, SIDES, pt};

/// The series of the stencil's masters in their GUIDs (`D1AC0012-...`).
const SERIES: u16 = 18;

// The statics of the devices. A computer holds the computer group; a phone, a telephone, a printer, storage and a user do not.
device!(server, "Server", Computer);
device!(desktop, "Desktop", Computer);
device!(database_server, "Database Server", Computer);
device!(web_server, "Web Server", Computer);
device!(file_server, "File Server", Computer);
device!(mail_server, "Mail Server", Computer);
device!(application_server, "Application Server", Computer);
device!(print_server, "Print Server", Computer);
device!(rack_server, "Rack Server", Computer);
device!(tablet, "Tablet", Computer);
device!(mobile_phone, "Mobile Phone", Networked);
device!(telephone, "Telephone", Networked);
device!(printer, "Printer", Networked);
device!(storage, "Storage", Networked);
device!(user, "User", Networked);

/// A device: a glyph in its icon box with its label under it.
const fn device_master(
    at: u16,
    id: &'static str,
    name: &'static str,
    pane: Pane,
    build: fn() -> Vec<OwnedPath>,
    points: &'static [Point],
    more: &'static More,
) -> MasterSpec {
    MasterSpec {
        identity: (SERIES, at),
        id,
        name,
        width: pane.w,
        height: pane.h,
        outline: Outline::Code { build, text: kit::LABEL_BELOW },
        points,
        more,
    }
}

/// The user's places: the top of the head, the shoulders' sides low down (the head and the shoulders are narrower than the box at its middle), and the shoulders' foot.
static USER_POINTS: [Point; 4] =
    [pt(0.5, 1.0, 0.0, 1.0), pt(0.033_333_333, 0.1, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(0.966_666_667, 0.1, 1.0, 0.0)];

/// The masters: the spec's 12 in DiaCraft's order and DiaCraft's own Storage, then the masters of Computers and Devices that other stencils replace, hidden.
pub(super) static MASTERS: [MasterSpec; 27] = [
    MasterSpec {
        identity: (18, 17),
        id: "computers.pc",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.pc"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_PC_MORE,
    },
    MasterSpec {
        identity: (18, 18),
        id: "computers.virtual-pc",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.virtual-pc"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_VIRTUAL_PC_MORE,
    },
    MasterSpec {
        identity: (18, 3),
        id: "computers.laptop",
        name: super::names::master("computers.laptop"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_LAPTOP_MORE,
    },
    MasterSpec {
        identity: (18, 19),
        id: "computers.terminal",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.terminal"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_TERMINAL_MORE,
    },
    MasterSpec {
        identity: (18, 20),
        id: "computers.slate-device",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.slate-device"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_SLATE_DEVICE_MORE,
    },
    MasterSpec {
        identity: (18, 21),
        id: "computers.tablet-device",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.tablet-device"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_TABLET_DEVICE_MORE,
    },
    MasterSpec {
        identity: (18, 22),
        id: "computers.pda",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.pda"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_PDA_MORE,
    },
    MasterSpec {
        identity: (18, 23),
        id: "computers.crt-monitor",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.crt-monitor"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_CRT_MONITOR_MORE,
    },
    MasterSpec {
        identity: (18, 24),
        id: "computers.lcd-monitor",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.lcd-monitor"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_LCD_MONITOR_MORE,
    },
    MasterSpec {
        identity: (18, 25),
        id: "computers.wdm",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.wdm"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_WDM_MORE,
    },
    MasterSpec {
        identity: (18, 26),
        id: "computers.data-pipe",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.data-pipe"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_DATA_PIPE_MORE,
    },
    MasterSpec {
        identity: (18, 27),
        id: "computers.dynamic-connector",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.dynamic-connector"),
        width: 1.447637795,
        height: 0.0,
        outline: Outline::Connector(super::family_network::DYNAMIC),
        points: &[],
        more: &super::family_network::tables::COMPUTERS_DYNAMIC_CONNECTOR_MORE,
    },
    device_master(15, "computers.storage", super::names::master("computers.storage"), glyphs::STORAGE, glyphs::storage, &SIDES, &storage::MORE),
    device_master(1, "computers.server", super::names::master("computers.server"), glyphs::SERVER, glyphs::server, &SIDES, &server::HIDDEN),
    device_master(2, "computers.desktop", super::names::master("computers.desktop"), glyphs::DESKTOP, glyphs::desktop, &SIDES, &desktop::HIDDEN),
    device_master(
        4,
        "computers.database-server",
        super::names::master("computers.database-server"),
        glyphs::TOWER,
        glyphs::database_server,
        &SIDES,
        &database_server::HIDDEN,
    ),
    device_master(
        5,
        "computers.web-server",
        super::names::master("computers.web-server"),
        glyphs::TOWER,
        glyphs::web_server,
        &SIDES,
        &web_server::HIDDEN,
    ),
    device_master(
        6,
        "computers.file-server",
        super::names::master("computers.file-server"),
        glyphs::TOWER,
        glyphs::file_server,
        &SIDES,
        &file_server::HIDDEN,
    ),
    device_master(
        7,
        "computers.mail-server",
        super::names::master("computers.mail-server"),
        glyphs::TOWER,
        glyphs::mail_server,
        &SIDES,
        &mail_server::HIDDEN,
    ),
    device_master(
        8,
        "computers.application-server",
        super::names::master("computers.application-server"),
        glyphs::TOWER,
        glyphs::application_server,
        &SIDES,
        &application_server::HIDDEN,
    ),
    device_master(
        9,
        "computers.print-server",
        super::names::master("computers.print-server"),
        glyphs::TOWER,
        glyphs::print_server,
        &SIDES,
        &print_server::HIDDEN,
    ),
    device_master(
        10,
        "computers.rack-server",
        super::names::master("computers.rack-server"),
        glyphs::RACK,
        glyphs::rack_server,
        &SIDES,
        &rack_server::HIDDEN,
    ),
    device_master(11, "computers.tablet", super::names::master("computers.tablet"), glyphs::TABLET, glyphs::tablet, &SIDES, &tablet::HIDDEN),
    device_master(
        12,
        "computers.mobile-phone",
        super::names::master("computers.mobile-phone"),
        glyphs::PHONE,
        glyphs::mobile_phone,
        &SIDES,
        &mobile_phone::HIDDEN,
    ),
    device_master(
        13,
        "computers.telephone",
        super::names::master("computers.telephone"),
        glyphs::TELEPHONE,
        glyphs::telephone,
        &SIDES,
        &telephone::HIDDEN,
    ),
    device_master(14, "computers.printer", super::names::master("computers.printer"), glyphs::PRINTER, glyphs::printer, &SIDES, &printer::HIDDEN),
    device_master(16, "computers.user", super::names::master("computers.user"), glyphs::USER, glyphs::user, &USER_POINTS, &user::HIDDEN),
];

/// The search words of the master with this id, space separated, or `""`. Plain English: what the figure is called elsewhere and what it is used for, and the names of the
/// inventory's sample list that its purpose serves ("PC" is the desktop).
pub(super) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "computers.server" => "host machine tower",
        "computers.desktop" => "pc personal computer workstation monitor screen",
        "computers.laptop" => "notebook portable computer",
        "computers.database-server" => "db sql data storage",
        "computers.web-server" => "http www site",
        "computers.file-server" => "files share",
        "computers.mail-server" => "email smtp imap messaging",
        "computers.application-server" => "app middleware",
        "computers.print-server" => "printing queue",
        "computers.rack-server" => "rack mount datacentre datacenter blade",
        "computers.tablet" => "slate touch pad",
        "computers.mobile-phone" => "smartphone cell handset mobile",
        "computers.telephone" => "phone desk voip handset",
        "computers.printer" => "print paper office",
        "computers.storage" => "disk array drives san nas",
        "computers.user" => "person people client end account",
        _ => "",
    }
}
