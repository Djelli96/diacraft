//! The kinds of picture DiaCraft draws, told by the picture's own first bytes: **one table for the reader and the writer**. The reader judges
//! a picture by it (its content type, and the `ForeignType` it gives the shape), and the writer types a new picture by it (the manifest row's media type, and the extension of the
//! entry's name). Two tables that had to be kept in step by hand were two chances for a picture the writer writes to read back as another kind, or as none (the review
//!
//! A picture is judged by its bytes and never by its name or by the media type a file says: PNG (0x89 `PNG`), JPEG (0xFF 0xD8), GIF (`GIF8`) and BMP (`BM`) are bitmaps, and EMF
//! (` EMF` at bytes 40 to 43) is an enhanced metafile. **SVG and WebP** (`diacraft_doc::standin`) are held too, as bitmaps, with a PNG that stands for each in the frame
//! (the SVG and WebP bullet). Another format (WMF, TIFF and the rest) is none of these, and the reader keeps it as a placeholder.
//!
//! **An EMF is typed `image/emf`** (owner ruling C2, 2026-11-17): the media type [RFC 7903](https://www.rfc-editor.org/rfc/rfc7903.html) (Windows Image
//! Media Types, read 2026-11-17) registers for it. The `image/x-emf` that files made by other programs carry is the older, unregistered spelling: **a row that says it is
//! kept as the file has it** (the writer never rewrites a row of an entry it does not write), and **the reader takes both** because it judges a picture by its bytes
//! and never by the type a row gives.
mod tests {
}
