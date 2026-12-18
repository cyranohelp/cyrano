/// One frame of a screen cast, as PipeWire maps it: `width` by `height`
/// pixels of four bytes in BGRx or BGRA order, blue first, rows `stride`
/// bytes apart. `bgrx` holds every row: the reader of the stream checks it.
pub struct CastFrame<'a> {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub bgrx: &'a [u8],
}
