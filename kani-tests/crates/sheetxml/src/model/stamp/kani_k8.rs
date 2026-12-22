//! and 28 bytes). With every byte free, the check of the text's UTF-8 runs past 600 s, ASCII or not; with only the first byte and the last two
//! free, and the text built around them as a `String`, CBMC runs out of memory.
