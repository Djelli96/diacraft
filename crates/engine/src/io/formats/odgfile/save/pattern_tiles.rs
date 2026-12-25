//! The pictures of a drawing's fill pattern masters that an `.odg` save hands to the writer.

use std::sync::Arc;

use diacraft_doc::Document;

/// The most fill pattern masters whose tiles a save draws (the writer takes as many, `diacraft_odg::write::tiles::MOST_TILES`).
const MOST_PATTERN_TILES: usize = 256;

/// The most pixels a tile's picture has on its long side.
const TILE_PX: u32 = 256;

/// The tiles of the drawing's fill pattern masters: each master whose `PatternFlags` make it a fill pattern, drawn by the renderer as a picture, under its `NameU` and its
/// `UniqueID` (the names a `USE` finds it by). A master that cannot be drawn has none, and a fill that names it keeps its cells in DiaCraft's data alone.
pub(crate) fn pattern_tiles(doc: &Document) -> Vec<diacraft_odg::PatternTile> {
    let mut out = Vec::new();
    for master in doc.masters.iter().filter(|m| m.pattern_flags.is_some_and(|f| f & 4 != 0)).take(MOST_PATTERN_TILES) {
        let names: Vec<&str> = [master.name_u.as_deref(), master.unique_id.as_deref()].into_iter().flatten().collect();
        let Some(first) = names.first() else { continue };
        crate::tally::io::pattern_tile_drawn();
        let Some(picture) = diacraft_render::fill_tile_picture(doc, first, TILE_PX) else { continue };
        let png: Arc<[u8]> = Arc::from(picture.png);
        let repeat = match picture.repeat {
            diacraft_render::TileRepeat::Repeat => diacraft_odg::TileRepeat::Repeat,
            diacraft_render::TileRepeat::Centre => diacraft_odg::TileRepeat::Centre,
            diacraft_render::TileRepeat::Stretch => diacraft_odg::TileRepeat::Stretch,
        };
        for name in names {
            out.push(diacraft_odg::PatternTile {
                name: name.to_owned(),
                png: Arc::clone(&png),
                repeat,
                width: picture.width,
                height: picture.height,
            });
        }
    }
    out
}
