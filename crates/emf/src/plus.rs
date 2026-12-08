//! EMF+ records beside the GDI records: the file is EMF+ Dual (section I; owner ruling
//! 2026-11-30, Q42 (c)).
//!
//! **What this module makes.** The bytes of EMF+ records (MS-EMFPLUS §2.3) and their packing into `EMR_COMMENT` records ([`Comment`]): each
//! comment is the identifier `EMF+` and whole EMF+ records laid end to end, at most [`MAX_COMMENT_BYTES`] bytes, cut only at a record's end
//! It makes the header and the settings that start the file and the end of file, the GetDC record that opens a
//! section of GDI-only records, path and pen objects, `FillPath` and `DrawPath`, and the saves and clip
//! paths of clips. Which item writes what, and when, is `dual.rs`'s.
//!
//! **Objects.** Three ids of the 64: [`id::PATH`], the path being drawn; [`id::PEN`], the pen; [`id::CLIP`], a clip's path. EMF+
//! has no deletion: an object written to an id replaces the one there. Text has no EMF+ records: it is GDI in GetDC sections, as the
//! reference app writes its own (owner ruling 2026-11-30, Q43-A revised).
//!
//! **Caps.** Every record is sized before it is made, every comment counts toward the records and bytes of through [`Out`], and
//! every EMF+ record toward what DiaCraft's own reader spends on the EMF+ half (`Out::charge_plus`).

use crate::limits::{MAX_COMMENT_BYTES, MAX_PATH_OBJECT_POINTS, PIXELS_PER_INCH, TWIPS_PER_INCH, TWIPS_PER_PIXEL};
use crate::records::{Out, ty};

/// The identifier of a comment that carries EMF+ records: the bytes `EMF+` (MS-EMF §2.3.3.2, MS-EMFPLUS §2.3).
pub(crate) const IDENTIFIER: u32 = 0x2B46_4D45;

/// The bytes of a comment before its records: type, size, data size and the identifier.
pub(crate) const COMMENT_HEAD: usize = 16;

/// The bytes of an EMF+ record before its data: type, flags, size and data size (MS-EMFPLUS §2.3).
pub(crate) const RECORD_HEAD: usize = 12;

/// `EmfPlusGraphicsVersion`: the signature `0xDBC01` and `GraphicsVersion1_1` (MS-EMFPLUS §2.2.2.19, §2.1.1.12).
pub(crate) const VERSION: u32 = 0xDBC0_1002;

/// EMF+ record types (MS-EMFPLUS §2.1.1.1), the ones the writer writes and no others.
pub(crate) mod pty {
    pub const HEADER: u16 = 0x4001;
    pub const END_OF_FILE: u16 = 0x4002;
    pub const GET_DC: u16 = 0x4004;
    pub const OBJECT: u16 = 0x4008;
    pub const FILL_PATH: u16 = 0x4014;
    pub const DRAW_PATH: u16 = 0x4015;
    pub const SET_ANTI_ALIAS_MODE: u16 = 0x401E;
    pub const SET_TEXT_RENDERING_HINT: u16 = 0x401F;
    pub const SET_INTERPOLATION_MODE: u16 = 0x4021;
    pub const SET_PIXEL_OFFSET_MODE: u16 = 0x4022;
    pub const SAVE: u16 = 0x4025;
    pub const RESTORE: u16 = 0x4026;
    pub const SET_WORLD_TRANSFORM: u16 = 0x402A;
    pub const SET_PAGE_TRANSFORM: u16 = 0x4030;
    pub const SET_CLIP_RECT: u16 = 0x4032;
    pub const SET_CLIP_PATH: u16 = 0x4033;
    pub const SET_CLIP_REGION: u16 = 0x4034;
}

/// The object ids the writer uses: 3 of the 64.
pub(crate) mod id {
    /// The path being drawn.
    pub const PATH: u8 = 0;
    /// The pen of the line being drawn.
    pub const PEN: u8 = 1;
    /// The path of a clip.
    pub const CLIP: u8 = 2;
    /// How many: the table [`super::Objects`] keeps.
    pub const COUNT: usize = 3;
}

/// Object types, in bits 8 to 14 of an `EmfPlusObject`'s flags (MS-EMFPLUS §2.1.1.22).
pub(crate) mod kind {
    pub const PEN: u16 = 2;
    pub const PATH: u16 = 3;
    /// The region of the clip reset at the end.
    pub const REGION: u16 = 4;
}

/// `PathPointType` values (MS-EMFPLUS §2.1.1.23, §2.1.2.6): a figure's start, the end of a line, a point of a cubic, and the flag that
/// closes the figure at its last point.
pub(crate) const POINT_START: u8 = 0x00;
pub(crate) const POINT_LINE: u8 = 0x01;
pub(crate) const POINT_BEZIER: u8 = 0x03;
pub(crate) const POINT_CLOSE: u8 = 0x80;

/// `LineCapType` (MS-EMFPLUS §2.1.1.18) and `LineJoinType` (§2.1.1.19).
pub(crate) const CAP_FLAT: i32 = 0;
pub(crate) const CAP_SQUARE: i32 = 1;
pub(crate) const CAP_ROUND: i32 = 2;
pub(crate) const JOIN_BEVEL: i32 = 1;
pub(crate) const JOIN_ROUND: i32 = 2;
pub(crate) const JOIN_MITER_CLIPPED: i32 = 3;

/// `PenDataFlags` (MS-EMFPLUS §2.1.2.7): the start cap, the end cap, the join and the mitre limit are given.
const PEN_START_CAP: u32 = 0x02;
const PEN_END_CAP: u32 = 0x04;
const PEN_JOIN: u32 = 0x08;
const PEN_MITER_LIMIT: u32 = 0x10;
const PEN_LINE_STYLE: u32 = 0x20;
const PEN_DASHED_LINE_CAP: u32 = 0x40;
const PEN_DASH_OFFSET: u32 = 0x80;
const PEN_DASHED_LINE: u32 = 0x100;

/// `LineStyleCustom` (MS-EMFPLUS §2.1.1.21): the dashes are the pen's lengths.
const LINE_STYLE_CUSTOM: i32 = 5;

/// Whether a dashed line's EMF+ pen carries its dashes (the owner's ruling Q43-B); off, every dashed line is its dashes as figures
/// in the EMF+ half too.
pub(crate) const PEN_DASHES: bool = true;

/// `DashedLineCapType` (MS-EMFPLUS §2.1.1.10): flat and round.
pub(crate) const DASH_CAP_FLAT: i32 = 0;
pub(crate) const DASH_CAP_ROUND: i32 = 2;

/// The data of one EMF+ record or object, little-endian.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Data(pub(crate) Vec<u8>);

impl Data {
    pub(crate) fn with_capacity(n: usize) -> Data {
        Data(Vec::with_capacity(n))
    }

    pub(crate) fn u32(&mut self, v: u32) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn i32(&mut self, v: i32) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn f32(&mut self, v: f32) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn bytes(&mut self, v: &[u8]) -> &mut Self {
        self.0.extend_from_slice(v);
        self
    }

    /// Zeros to a whole number of 4-byte words.
    pub(crate) fn pad(&mut self) -> &mut Self {
        let n = self.0.len().next_multiple_of(4);
        self.0.resize(n, 0);
        self
    }
}

/// `EmfPlusARGB` (MS-EMFPLUS §2.2.2.1): the bytes blue, green, red and alpha, the `u32` `0xAARRGGBB`. Straight, not premultiplied.
pub(crate) fn argb(c: diacraft_color::Rgba) -> u32 {
    (u32::from(c.a) << 24) | (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b)
}

/// The flags of an `EmfPlusObject` record: the object type in bits 8 to 14 and the id in the low byte (MS-EMFPLUS §2.3.5.1).
pub(crate) fn object_flags(kind: u16, id: u8) -> u16 {
    ((kind & 0x7F) << 8) | u16::from(id)
}

/// The bytes of a path object of `n` points: `Version`, the count, the flags, the points, the types, padding. `None` past `u32`.
pub(crate) fn path_object_len(n: usize) -> Option<usize> {
    n.checked_mul(9)?.checked_add(12)?.checked_next_multiple_of(4)
}

/// The EMF+ records of one item (or of the start, a clip, a section), packed into comments as they come: a record that would take the
/// comment past [`MAX_COMMENT_BYTES`] goes on in the next one, with no EMF record between them.
#[derive(Default)]
pub(crate) struct Comment {
    records: Vec<u8>,
}

impl Comment {
    pub(crate) fn new() -> Comment {
        Comment::default()
    }

    /// Adds the record of type `ty`, flags `flags` and data `data`. False when the file is refused (a cap passed).
    pub(crate) fn record(&mut self, out: &mut Out, ty: u16, flags: u16, data: &[u8]) -> bool {
        let Some(size) = data.len().checked_add(RECORD_HEAD).filter(|s| s.is_multiple_of(4)) else {
            // Every record the writer makes is whole words; anything else is a bug, and nothing is written for it.
            return out.ok();
        };
        if size.saturating_add(COMMENT_HEAD) > MAX_COMMENT_BYTES {
            return out.ok();
        }
        if self.records.len().saturating_add(size).saturating_add(COMMENT_HEAD) > MAX_COMMENT_BYTES && !self.flush(out) {
            return false;
        }
        // The reader reads each EMF+ record, and its words, as it reads an EMF record.
        if !out.charge_plus_record(size) {
            return false;
        }
        let (Ok(size32), Ok(data32)) = (u32::try_from(size), u32::try_from(data.len())) else {
            return out.ok();
        };
        self.records.extend_from_slice(&ty.to_le_bytes());
        self.records.extend_from_slice(&flags.to_le_bytes());
        self.records.extend_from_slice(&size32.to_le_bytes());
        self.records.extend_from_slice(&data32.to_le_bytes());
        self.records.extend_from_slice(data);
        out.ok()
    }

    /// Writes the records held as one comment, if there are any. False when the file is refused.
    pub(crate) fn flush(&mut self, out: &mut Out) -> bool {
        if self.records.is_empty() {
            return out.ok();
        }
        let n = self.records.len();
        if let Some(mut r) = out.rec(ty::COMMENT, 8usize.saturating_add(n)) {
            r.u32(u32::try_from(n.saturating_add(4)).unwrap_or(u32::MAX)).u32(IDENTIFIER).bytes(&self.records);
        }
        self.records.clear();
        out.ok()
    }
}

/// The comment right after the EMF header: the `EmfPlusHeader` alone, Dual, made for a video display, at `dpi` dots to the inch
/// both ways (the display's logical DPI; nothing DiaCraft writes is measured in it).
pub(crate) fn header(out: &mut Out, dpi: u32) {
    let mut c = Comment::new();
    let mut d = Data::with_capacity(16);
    d.u32(VERSION).u32(1).u32(dpi).u32(dpi);
    // Flags bit 0x0001: the file is Dual.
    c.record(out, pty::HEADER, 0x0001, &d.0);
    c.flush(out);
}

/// The second comment, after the prologue (the reference app's second comment): the page unit pixel at scale 1, pixel centres at
/// half-integers, the identity, the clip intersected with the picture's frame of `w` by `h` px, the identity again, and `GetDC`, which
/// opens the first GetDC section.
pub(crate) fn settings(out: &mut Out, w: f32, h: f32) {
    let mut c = Comment::new();
    let mut d = Data::with_capacity(4);
    d.f32(1.0);
    // UnitTypePixel (2) in the low byte.
    c.record(out, pty::SET_PAGE_TRANSFORM, 0x0002, &d.0);
    // PixelOffsetModeHalf.
    c.record(out, pty::SET_PIXEL_OFFSET_MODE, 0x0004, &[]);
    c.record(out, pty::SET_WORLD_TRANSFORM, 0, &matrix(&IDENTITY).0);
    let mut d = Data::with_capacity(16);
    d.f32(0.0).f32(0.0).f32(w).f32(h);
    // CombineModeIntersect (1) in flag bits 8 to 11.
    c.record(out, pty::SET_CLIP_RECT, 0x0100, &d.0);
    c.record(out, pty::SET_WORLD_TRANSFORM, 0, &matrix(&IDENTITY).0);
    c.record(out, pty::GET_DC, 0, &[]);
    c.flush(out);
}

/// The identity, and the world transforms of an item in inches and in English Metric Units (914,400 to the inch), each to the reference
/// device's pixels at 96 to the inch.
pub(crate) const IDENTITY: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// EMUs to an inch.
pub(crate) const EMU_PER_INCH: f64 = 914_400.0;

/// The units of an item's points and widths: pixels for clips, inches for an item, EMUs for an item drawn with a dashed pen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    Px,
    Inch,
    Emu,
}

impl Unit {
    /// `v` twips in this unit.
    pub(crate) fn of_twips(self, v: f64) -> f64 {
        match self {
            Unit::Px => v / f64::from(TWIPS_PER_PIXEL),
            Unit::Inch => v / TWIPS_PER_INCH,
            // 914,400 / 1,440 = 635 EMUs to a twip.
            Unit::Emu => v * (EMU_PER_INCH / TWIPS_PER_INCH),
        }
    }

    /// The world transform that takes this unit to the reference device's pixels.
    pub(crate) fn matrix(self) -> [f32; 6] {
        let k = match self {
            Unit::Px => 1.0,
            Unit::Inch => f64::from(PIXELS_PER_INCH),
            Unit::Emu => f64::from(PIXELS_PER_INCH) / EMU_PER_INCH,
        };
        let k = k as f32;
        [k, 0.0, 0.0, k, 0.0, 0.0]
    }
}

/// The data of `SetWorldTransform`: the six numbers of the matrix.
fn matrix(m: &[f32; 6]) -> Data {
    let mut d = Data::with_capacity(24);
    for v in m {
        d.f32(*v);
    }
    d
}

/// `RegionNodeDataTypeInfinite` (MS-EMFPLUS §2.1.1.26).
const REGION_INFINITE: u32 = 0x1000_0003;

/// A path in EMF+ points (pixels of the reference device, y down, as `f32`) and their types. It holds at least one figure of a
/// start and a segment.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Floats {
    pub pts: Vec<[f32; 2]>,
    pub types: Vec<u8>,
}

impl Floats {
    pub(crate) fn len(&self) -> usize {
        self.pts.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.pts.is_empty()
    }

    /// Whether it fits one path object.
    pub(crate) fn fits(&self) -> bool {
        self.pts.len() <= MAX_PATH_OBJECT_POINTS
    }
}

/// What a pen object says: its width in pixels, its caps and join, its mitre limit (with a mitre join), its dashes (the
/// dash cap and the lengths in widths of the pen) and its colour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pen {
    pub width: f32,
    pub start_cap: i32,
    pub end_cap: i32,
    pub join: i32,
    pub miter: Option<f32>,
    pub dashes: Option<(i32, Vec<f32>)>,
    pub argb: u32,
}

impl Pen {
    /// The pen's `PenDataFlags` (as the census amends them): the join and `DashOffset` always; the start and end
    /// caps unless both are flat (the default); the mitre limit with a mitre join; and for a dashed pen `LineStyle`, the dash cap when it is
    /// not flat, and the lengths. `0x8E` round, `0x98` flat with a mitre, `0x1B8` and `0x1EE` dashed: the reference app's own values but for
    /// `LineStyle`.
    pub(crate) fn flags(&self) -> u32 {
        let mut flags = PEN_JOIN | PEN_DASH_OFFSET;
        if !(self.start_cap == CAP_FLAT && self.end_cap == CAP_FLAT) {
            flags |= PEN_START_CAP | PEN_END_CAP;
        }
        if self.miter.is_some() {
            flags |= PEN_MITER_LIMIT;
        }
        if let Some((cap, _)) = &self.dashes {
            flags |= PEN_LINE_STYLE | PEN_DASHED_LINE;
            if *cap != DASH_CAP_FLAT {
                flags |= PEN_DASHED_LINE_CAP;
            }
        }
        flags
    }

    /// The bytes of the pen object: `Version`, type 0, the pen data with its optional data in MS-EMFPLUS's order, and a solid brush.
    pub(crate) fn data(&self) -> Data {
        let k = self.dashes.as_ref().map_or(0, |(_, l)| l.len());
        let mut d = Data::with_capacity(64usize.saturating_add(k.saturating_mul(4)));
        let flags = self.flags();
        // PenUnit 0 (UnitTypeWorld): the width grows and shrinks with the picture, as its paths do.
        d.u32(VERSION).u32(0).u32(flags).u32(0).f32(self.width);
        if flags & PEN_START_CAP != 0 {
            d.i32(self.start_cap).i32(self.end_cap);
        }
        d.i32(self.join);
        if let Some(limit) = self.miter {
            d.f32(limit);
        }
        if let Some((cap, _)) = &self.dashes {
            d.i32(LINE_STYLE_CUSTOM);
            if flags & PEN_DASHED_LINE_CAP != 0 {
                d.i32(*cap);
            }
        }
        // DashOffset 0 on every pen, as the reference app writes it: the pattern starts with its first dash (writes no other).
        d.f32(0.0);
        if let Some((_, lengths)) = &self.dashes {
            d.u32(u32::try_from(lengths.len()).unwrap_or(0));
            for l in lengths {
                d.f32(*l);
            }
        }
        // The brush: Version, BrushTypeSolidColor, and the colour.
        d.u32(VERSION).u32(0).u32(self.argb);
        d
    }
}

/// The objects the file holds, by id: the bytes last written to each, so that an object equal to the one there is not written
/// again. EMF+ has no deletion: an object written to an id replaces the one there.
#[derive(Default)]
pub(crate) struct Objects {
    held: [Option<Vec<u8>>; id::COUNT],
}

impl Objects {
    /// Whether `id` holds an object of these bytes.
    pub(crate) fn holds(&self, id: u8, data: &[u8]) -> bool {
        matches!(self.held.get(usize::from(id)), Some(Some(d)) if d.as_slice() == data)
    }

    fn keep(&mut self, id: u8, data: &[u8]) {
        if let Some(slot) = self.held.get_mut(usize::from(id)) {
            let mut v = slot.take().unwrap_or_default();
            v.clear();
            v.extend_from_slice(data);
            *slot = Some(v);
        }
    }
}

/// The EMF+ records of one item, as it writes them: the comment they go in, the bytes of the file, and the objects it holds. Made by the
/// target's item hook (`EmfTarget::plus_item`), which writes the comment before the item's GDI records and outside any GetDC section.
pub(crate) struct Item<'a> {
    pub(crate) out: &'a mut Out,
    pub(crate) comment: &'a mut Comment,
    pub(crate) objects: &'a mut Objects,
}

impl Item<'_> {
    /// Adds a record. False when the file is refused.
    pub(crate) fn record(&mut self, ty: u16, flags: u16, data: &[u8]) -> bool {
        self.comment.record(self.out, ty, flags, data)
    }

    /// Writes the object `data` of kind `kind` to `id`, unless `id` holds the same bytes already (a pen or a font equal to the one in use).
    /// False when the file is refused.
    pub(crate) fn object(&mut self, kind: u16, id: u8, data: &[u8]) -> bool {
        if self.objects.holds(id, data) {
            return self.out.ok();
        }
        self.put(kind, id, data)
    }

    /// Writes the object `data` of kind `kind` to `id` whatever it holds. False when the file is refused.
    pub(crate) fn put(&mut self, kind: u16, id: u8, data: &[u8]) -> bool {
        if !self.record(pty::OBJECT, object_flags(kind, id), data) {
            return false;
        }
        self.objects.keep(id, data);
        true
    }

    /// Writes `path` as the path object `id`, charging its points to the EMF+ half, and answers its points; `None` when the file
    /// is refused. A path of no point, or past [`MAX_PATH_OBJECT_POINTS`], is the caller's to keep out: it is not written (`Some(0)`).
    pub(crate) fn path(&mut self, id: u8, path: &Floats) -> Option<u64> {
        let n = path.pts.len();
        if n == 0 || n > MAX_PATH_OBJECT_POINTS || path.types.len() != n {
            return self.out.ok().then_some(0);
        }
        // The reader keeps the object's points while it is held (the second count, and the reader's).
        if !self.out.charge_plus_points(n as u64) || !self.out.charge_plus_reader(n as u64, 1) {
            return None;
        }
        let mut d = Data::with_capacity(path_object_len(n).unwrap_or(0));
        // Version, the count, and PathPointFlags 0: float points, a plain type byte to each.
        d.u32(VERSION).u32(n as u32).u32(0);
        for p in &path.pts {
            d.f32(p[0]).f32(p[1]);
        }
        d.bytes(&path.types).pad();
        self.put(kind::PATH, id, &d.0).then_some(n as u64)
    }

    /// Writes `pen` to [`id::PEN`] unless it is the pen there. False when the file is refused.
    pub(crate) fn pen(&mut self, pen: &Pen) -> bool {
        self.object(kind::PEN, id::PEN, &pen.data().0)
    }

    /// `FillPath` of the path in `path_id`, its colour in the record (flag `0x8000`), as `ARGB`. The reader charges the path's
    /// `points` again for the item, and works through it.
    pub(crate) fn fill_path(&mut self, path_id: u8, argb: u32, points: u64) -> bool {
        if !self.out.charge_plus_reader(points, points.saturating_add(1)) {
            return false;
        }
        let mut d = Data::with_capacity(4);
        d.u32(argb);
        self.record(pty::FILL_PATH, 0x8000 | u16::from(path_id), &d.0)
    }

    /// `DrawPath` of the path in `path_id` with the pen in [`id::PEN`].
    pub(crate) fn draw_path(&mut self, path_id: u8, points: u64) -> bool {
        if !self.out.charge_plus_reader(points, points.saturating_add(1)) {
            return false;
        }
        let mut d = Data::with_capacity(4);
        d.u32(u32::from(id::PEN));
        self.record(pty::DRAW_PATH, u16::from(path_id), &d.0)
    }

    /// `Save` with the stack index `k`.
    pub(crate) fn save(&mut self, k: u32) -> bool {
        let mut d = Data::with_capacity(4);
        d.u32(k);
        self.record(pty::SAVE, 0, &d.0)
    }

    /// `Restore` of the stack index `k`.
    pub(crate) fn restore(&mut self, k: u32) -> bool {
        let mut d = Data::with_capacity(4);
        d.u32(k);
        self.record(pty::RESTORE, 0, &d.0)
    }

    /// `SetClipPath` of the path in `path_id`, intersected with the clip in force (`CombineModeIntersect`, 1, in flag bits 8 to 11).
    pub(crate) fn set_clip_path(&mut self, path_id: u8) -> bool {
        self.record(pty::SET_CLIP_PATH, 0x0100 | u16::from(path_id), &[])
    }

    /// The opening of an item's frame (the reference app's order): `Save` with the stack index `k`, the text rendering hint
    /// `AntialiasGridFit` (3), anti-aliasing on at `AntiAlias8x4` (`0x0009`), the interpolation mode `HighQualityBicubic` (7), and the
    /// item's world transform `m`. 88 bytes.
    pub(crate) fn open(&mut self, k: u32, m: &[f32; 6]) -> bool {
        self.save(k)
            && self.record(pty::SET_TEXT_RENDERING_HINT, 0x0003, &[])
            && self.record(pty::SET_ANTI_ALIAS_MODE, 0x0009, &[])
            && self.record(pty::SET_INTERPOLATION_MODE, 0x0007, &[])
            && self.record(pty::SET_WORLD_TRANSFORM, 0, &matrix(m).0)
    }

    /// The close of an item's frame: the identity twice and `Restore` of `k`. 88 bytes.
    pub(crate) fn close(&mut self, k: u32) -> bool {
        self.record(pty::SET_WORLD_TRANSFORM, 0, &matrix(&IDENTITY).0)
            && self.record(pty::SET_WORLD_TRANSFORM, 0, &matrix(&IDENTITY).0)
            && self.restore(k)
    }

    /// `GetDC`: the EMF records after the comment, up to the next EMF+ record, are a GetDC section.
    pub(crate) fn get_dc(&mut self) -> bool {
        self.record(pty::GET_DC, 0, &[])
    }

    /// The clip reset at the end: a region of one infinite node in id 2, and `SetClipRegion` replace of it.
    pub(crate) fn reset_clip(&mut self) -> bool {
        let mut d = Data::with_capacity(12);
        d.u32(VERSION).u32(0).u32(REGION_INFINITE);
        // CombineModeReplace (0) in flag bits 8 to 11, the region's id in the low byte.
        self.put(kind::REGION, id::CLIP, &d.0) && self.record(pty::SET_CLIP_REGION, u16::from(id::CLIP), &[])
    }

    /// `EmfPlusEndOfFile`.
    pub(crate) fn end_of_file(&mut self) -> bool {
        self.record(pty::END_OF_FILE, 0, &[])
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn argb_is_alpha_red_green_blue_high_to_low() {
        assert_eq!(argb(diacraft_color::Rgba { r: 255, g: 0, b: 0, a: 255 }), 0xFFFF_0000);
        assert_eq!(argb(diacraft_color::Rgba { r: 0, g: 128, b: 0, a: 128 }), 0x8000_8000);
        assert_eq!(argb(diacraft_color::Rgba { r: 1, g: 2, b: 3, a: 4 }), 0x0401_0203);
    }

    #[test]
    fn object_flags_hold_the_type_and_the_id() {
        assert_eq!(object_flags(kind::PATH, 0), 0x0300);
        assert_eq!(object_flags(kind::PEN, 1), 0x0201);
        assert_eq!(object_flags(kind::PATH, 2), 0x0302);
        assert_eq!(object_flags(0xFF, 0xFF), 0x7FFF, "the type is seven bits");
    }

    #[test]
    fn a_path_object_is_its_points_and_types_in_whole_words() {
        assert_eq!(path_object_len(4), Some(48));
        assert_eq!(path_object_len(2), Some(32));
        assert_eq!(path_object_len(3), Some(40));
        // The most points whose record fits a comment with its head.
        let most = path_object_len(MAX_PATH_OBJECT_POINTS).unwrap() + RECORD_HEAD + COMMENT_HEAD;
        assert!(most <= MAX_COMMENT_BYTES, "{most}");
        assert!(path_object_len(MAX_PATH_OBJECT_POINTS + 1).unwrap() + RECORD_HEAD + COMMENT_HEAD > MAX_COMMENT_BYTES);
    }

    #[test]
    fn a_pen_has_the_reference_app_s_flags_and_sizes() {
        let pen = Pen { width: 4.0, start_cap: CAP_FLAT, end_cap: CAP_FLAT, join: JOIN_ROUND, miter: None, dashes: None, argb: 0xFF00_0000 };
        // Flat caps, a round join: no cap fields.
        assert_eq!((pen.flags(), pen.data().0.len()), (0x88, 40));
        // The reference app's two pens: flat with a mitre 44 bytes (a 56-byte record), round 48 (60).
        let mitred = Pen { miter: Some(3.0), join: JOIN_MITER_CLIPPED, ..pen.clone() };
        assert_eq!((mitred.flags(), mitred.data().0.len()), (0x98, 44));
        let round = Pen { start_cap: CAP_ROUND, end_cap: CAP_ROUND, ..pen.clone() };
        assert_eq!((round.flags(), round.data().0.len()), (0x8E, 48));
        // Dashed: 60 bytes with two lengths, flat caps and a mitre; round 68; 4 more a length.
        let dashed = Pen { dashes: Some((DASH_CAP_FLAT, vec![7.0, 5.0])), ..mitred.clone() };
        assert_eq!((dashed.flags(), dashed.data().0.len()), (0x1B8, 60));
        let round_dashed = Pen { dashes: Some((DASH_CAP_ROUND, vec![7.0, 5.0])), ..round };
        assert_eq!((round_dashed.flags(), round_dashed.data().0.len()), (0x1EE, 68));
        assert_eq!(Pen { dashes: Some((DASH_CAP_FLAT, vec![1.0; 4])), ..mitred }.data().0.len(), 68);
        // Two caps that differ are both written.
        assert_eq!(Pen { end_cap: CAP_ROUND, ..pen }.flags(), 0x8E);
    }

    #[test]
    fn records_go_on_in_the_next_comment_at_a_record_s_end() {
        let mut out = Out::new(1 << 20);
        let mut c = Comment::new();
        let big = vec![0u8; 40_000];
        assert!(c.record(&mut out, pty::OBJECT, 0x0300, &big));
        assert_eq!(out.records(), 0, "held");
        assert!(c.record(&mut out, pty::OBJECT, 0x0300, &big));
        assert_eq!(out.records(), 1, "the first comment written when the second record would pass the cap");
        assert!(c.flush(&mut out));
        assert_eq!(out.records(), 2);
        assert_eq!(out.len(), 2 * (COMMENT_HEAD + RECORD_HEAD + 40_000));
    }
}
