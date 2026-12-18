use std::cell::{Cell, RefCell};
use std::io::Cursor;
use std::ops::ControlFlow;
use std::os::fd::OwnedFd;
use std::rc::Rc;
use std::time::Duration;

use pipewire::buffer::Buffer;
use pipewire::context::ContextRc;
use pipewire::keys::{MEDIA_CATEGORY, MEDIA_ROLE, MEDIA_TYPE};
use pipewire::loop_::Timeout;
use pipewire::main_loop::MainLoopRc;
use pipewire::properties::properties;
use pipewire::spa::buffer::{ChunkFlags, DataType};
use pipewire::spa::param::ParamType;
use pipewire::spa::param::format::{FormatProperties, MediaSubtype, MediaType};
use pipewire::spa::param::video::{VideoFormat, VideoInfoRaw};
use pipewire::spa::pod::serialize::PodSerializer;
use pipewire::spa::pod::{self, Pod};
use pipewire::spa::utils::{Direction, Fraction, Rectangle, SpaTypes};
use pipewire::stream::{StreamFlags, StreamRc, StreamState};

use crate::CastFrame;

/// How long an iteration of PipeWire's loop waits at most for something to
/// happen, before the reader is called without a frame.
const LOOP_INTERVAL: Duration = Duration::from_millis(10);

/// Reads the stream of PipeWire node `node_id`, reached through
/// `pipewire_remote`, as a stream named `stream_name`, until `on_iteration`
/// breaks: it is given the newest frame that came since its last call, or
/// none, at least every [`LOOP_INTERVAL`].
///
/// GNOME sends a stream's first frame as soon as it starts, painted then, and
/// a new one only when the screen changes.
pub(crate) fn read_cast_stream(
    pipewire_remote: OwnedFd,
    node_id: u32,
    stream_name: &str,
    mut on_iteration: impl FnMut(Option<CastFrame<'_>>) -> ControlFlow<()>,
) -> Result<(), String> {
    let describe = |error: pipewire::Error| format!("PipeWire: {error}");
    pipewire::init();
    let main_loop = MainLoopRc::new(None).map_err(describe)?;
    let context = ContextRc::new(&main_loop, None).map_err(describe)?;
    let core = context.connect_fd_rc(pipewire_remote, None).map_err(describe)?;
    let stream = StreamRc::new(
        core,
        stream_name,
        properties! {
            *MEDIA_TYPE => "Video",
            *MEDIA_CATEGORY => "Capture",
            *MEDIA_ROLE => "Screen",
        },
    )
    .map_err(describe)?;
    let video_info = Rc::new(Cell::new(VideoInfoRaw::default()));
    let stream_error: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let negotiated_video_info = Rc::clone(&video_info);
    let state_stream_error = Rc::clone(&stream_error);
    // The buffers are taken from the loop below, between its iterations, so
    // that its reader may borrow: a callback of PipeWire's must own all it
    // holds.
    let _listener = stream
        .add_local_listener_with_user_data(())
        .param_changed(move |_, _, id, param| {
            let Some(param) = param.filter(|_| id == ParamType::Format.as_raw()) else {
                return;
            };
            let mut parsed_video_info = VideoInfoRaw::default();
            match parsed_video_info.parse(param) {
                Ok(_) => negotiated_video_info.set(parsed_video_info),
                Err(error) => eprintln!("cyrano: the screen cast's format: {error:?}"),
            }
        })
        .state_changed(move |_, _, _, new_state| {
            if let StreamState::Error(message) = new_state {
                state_stream_error.borrow_mut().get_or_insert(format!("the screen cast's stream: {message}"));
            }
        })
        .register()
        .map_err(describe)?;
    let format = format_pod()?;
    let mut params = [Pod::from_bytes(&format).ok_or("PipeWire: the format is no pod")?];
    stream
        .connect(Direction::Input, Some(node_id), StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS, &mut params)
        .map_err(describe)?;
    loop {
        if let Some(error) = stream_error.borrow_mut().take() {
            return Err(error);
        }
        main_loop.loop_().iterate(Timeout::Finite(LOOP_INTERVAL));
        // The newest buffer that holds a picture; the older go back to the
        // stream as they are dropped.
        let mut newest_buffer = None;
        while let Some(mut buffer) = stream.dequeue_buffer() {
            if holds_picture(&mut buffer) {
                newest_buffer = Some(buffer);
            }
        }
        let cast_frame = match newest_buffer.as_mut() {
            Some(buffer) => Some(cast_frame_of(buffer, video_info.get())?),
            None => None,
        };
        if on_iteration(cast_frame).is_break() {
            return Ok(());
        }
    }
}

/// Whether `buffer` holds a picture of the screen: not one of the cursor
/// alone, nor one being rewritten.
fn holds_picture(buffer: &mut Buffer<'_>) -> bool {
    buffer.datas_mut().first().is_some_and(|data| {
        let chunk = data.chunk();
        chunk.size() != 0 && !chunk.flags().contains(ChunkFlags::CORRUPTED)
    })
}

/// The frame that `buffer` holds in `video_info`'s format and size.
fn cast_frame_of<'a>(buffer: &'a mut Buffer<'_>, video_info: VideoInfoRaw) -> Result<CastFrame<'a>, String> {
    match video_info.format() {
        VideoFormat::BGRx | VideoFormat::BGRA => {}
        other => return Err(format!("the screen cast's format {other:?} is not one that was offered")),
    }
    let data = buffer.datas_mut().first_mut().ok_or("the screen cast's buffer holds no data")?;
    let (offset, stride) = (data.chunk().offset() as usize, data.chunk().stride());
    let data_type = data.type_();
    let bytes = match data.data() {
        Some(bytes) if data_type == DataType::MemFd || data_type == DataType::MemPtr => bytes,
        _ => return Err("the screen cast's buffers are not in memory".to_string()),
    };
    let size = video_info.size();
    cast_frame_in(bytes.get(offset..).unwrap_or_default(), size.width, size.height, stride)
}

/// The frame of `width` by `height` pixels whose rows `bytes` hold, `stride`
/// bytes apart, checked to hold them all.
fn cast_frame_in(bytes: &[u8], width: u32, height: u32, stride: i32) -> Result<CastFrame<'_>, String> {
    let row_length = width * 4;
    // A stride of 0 means rows that follow each other.
    let stride = match stride {
        0 => row_length,
        stride => u32::try_from(stride).map_err(|_| "the screen cast's stride is negative")?,
    };
    let frame_length = (stride as usize * height.saturating_sub(1) as usize) + row_length as usize;
    if stride < row_length || bytes.len() < frame_length {
        return Err(format!("the screen cast's buffer does not hold its {width}x{height} frame"));
    }
    Ok(CastFrame { width, height, stride, bgrx: &bytes[..frame_length] })
}

/// The formats that the stream takes: BGRx and BGRA, which GNOME sends in
/// memory, of any size and rate. With no modifier offered, GNOME never sends
/// buffers of the graphics card's memory.
fn format_pod() -> Result<Vec<u8>, String> {
    let format = pod::object!(
        SpaTypes::ObjectParamFormat,
        ParamType::EnumFormat,
        pod::property!(FormatProperties::MediaType, Id, MediaType::Video),
        pod::property!(FormatProperties::MediaSubtype, Id, MediaSubtype::Raw),
        pod::property!(
            FormatProperties::VideoFormat,
            Choice,
            Enum,
            Id,
            VideoFormat::BGRx,
            VideoFormat::BGRx,
            VideoFormat::BGRA
        ),
        pod::property!(
            FormatProperties::VideoSize,
            Choice,
            Range,
            Rectangle,
            Rectangle { width: 1920, height: 1080 },
            Rectangle { width: 1, height: 1 },
            Rectangle { width: 16384, height: 16384 }
        ),
        pod::property!(
            FormatProperties::VideoFramerate,
            Choice,
            Range,
            Fraction,
            Fraction { num: 30, denom: 1 },
            Fraction { num: 0, denom: 1 },
            Fraction { num: 1000, denom: 1 }
        ),
    );
    PodSerializer::serialize(Cursor::new(Vec::new()), &pod::Value::Object(format))
        .map(|(cursor, _)| cursor.into_inner())
        .map_err(|error| format!("PipeWire: the format: {error:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_keeps_the_padding_of_its_rows_but_not_after_its_last() {
        // Exercise
        let cast_frame = cast_frame_in(&[1, 2, 3, 4, 9, 9, 5, 6, 7, 8, 9, 9], 1, 2, 6).unwrap();

        // Verify
        assert_eq!((cast_frame.stride, cast_frame.bgrx), (6, &[1, 2, 3, 4, 9, 9, 5, 6, 7, 8][..]));
    }

    #[test]
    fn a_stride_of_zero_is_rows_that_follow_each_other() {
        // Exercise
        let cast_frame = cast_frame_in(&[1, 2, 3, 4, 5, 6, 7, 8], 1, 2, 0).unwrap();

        // Verify
        assert_eq!(cast_frame.stride, 4);
    }

    #[test]
    fn a_buffer_smaller_than_its_frame_is_an_error() {
        // Exercise and verify
        assert!(cast_frame_in(&[1, 2, 3, 4], 1, 2, 4).is_err());
    }

    #[test]
    fn a_negative_stride_is_an_error() {
        // Exercise and verify
        assert!(cast_frame_in(&[1, 2, 3, 4, 5, 6, 7, 8], 1, 2, -4).is_err());
    }
}
