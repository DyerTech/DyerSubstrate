//! DyerSubstrateOS Phase 2 protocol framing.
//!
//! The codec is transport-agnostic and performs strict size/version/type
//! validation. It does not provide peer authentication, encryption, replay
//! protection, authorization, or a network listener. Those belong to reviewed
//! transport and governance adapters.

#![forbid(unsafe_code)]

use std::fmt;
use std::io::{Read, Write};

pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;
const HEADER_BYTES: usize = 12;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum MessageKind {
    Hello = 1,
    Ping = 2,
    Pong = 3,
    Health = 4,
    SubmitGraph = 5,
    Cancel = 6,
    Result = 7,
    Error = 8,
}

impl TryFrom<u16> for MessageKind {
    type Error = FrameError;
    fn try_from(value: u16) -> Result<Self, FrameError> {
        match value {
            1 => Ok(Self::Hello),
            2 => Ok(Self::Ping),
            3 => Ok(Self::Pong),
            4 => Ok(Self::Health),
            5 => Ok(Self::SubmitGraph),
            6 => Ok(Self::Cancel),
            7 => Ok(Self::Result),
            8 => Ok(Self::Error),
            other => Err(FrameError::UnknownMessageKind(other)),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FrameError {
    Truncated,
    InvalidLength,
    FrameTooLarge { actual: usize, maximum: usize },
    UnsupportedVersion(u16),
    UnknownMessageKind(u16),
    Io(String),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => write!(f, "truncated protocol frame"),
            Self::InvalidLength => write!(f, "invalid protocol frame length"),
            Self::FrameTooLarge { actual, maximum } => write!(f, "frame length {actual} exceeds maximum {maximum}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported protocol version {v}"),
            Self::UnknownMessageKind(k) => write!(f, "unknown message kind {k}"),
            Self::Io(message) => write!(f, "protocol I/O error: {message}"),
        }
    }
}

impl std::error::Error for FrameError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Frame {
    pub version: u16,
    pub kind: MessageKind,
    pub request_id: u64,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn new(kind: MessageKind, request_id: u64, payload: Vec<u8>) -> Result<Self, FrameError> {
        let frame = Self { version: PROTOCOL_VERSION, kind, request_id, payload };
        frame.validate()?;
        Ok(frame)
    }

    pub fn validate(&self) -> Result<(), FrameError> {
        if self.version != PROTOCOL_VERSION {
            return Err(FrameError::UnsupportedVersion(self.version));
        }
        let body_len = HEADER_BYTES.checked_add(self.payload.len()).ok_or(FrameError::InvalidLength)?;
        if body_len > MAX_FRAME_BYTES {
            return Err(FrameError::FrameTooLarge { actual: body_len, maximum: MAX_FRAME_BYTES });
        }
        Ok(())
    }

    /// Encodes one frame: 4-byte big-endian body length, then a 12-byte header
    /// (version, message kind, request ID), then the opaque bounded payload.
    pub fn encode(&self) -> Result<Vec<u8>, FrameError> {
        self.validate()?;
        let body_len = HEADER_BYTES + self.payload.len();
        let body_len_u32 = u32::try_from(body_len).map_err(|_| FrameError::InvalidLength)?;
        let mut output = Vec::with_capacity(4 + body_len);
        output.extend_from_slice(&body_len_u32.to_be_bytes());
        output.extend_from_slice(&self.version.to_be_bytes());
        output.extend_from_slice(&(self.kind as u16).to_be_bytes());
        output.extend_from_slice(&self.request_id.to_be_bytes());
        output.extend_from_slice(&self.payload);
        Ok(output)
    }

    /// Decodes exactly one frame. Extra bytes are rejected rather than silently
    /// ignored; stream transports should use read_frame for concatenated frames.
    pub fn decode(input: &[u8]) -> Result<Self, FrameError> {
        if input.len() < 4 {
            return Err(FrameError::Truncated);
        }
        let body_len = u32::from_be_bytes([input[0], input[1], input[2], input[3]]) as usize;
        if body_len < HEADER_BYTES {
            return Err(FrameError::InvalidLength);
        }
        if body_len > MAX_FRAME_BYTES {
            return Err(FrameError::FrameTooLarge { actual: body_len, maximum: MAX_FRAME_BYTES });
        }
        let expected = 4usize.checked_add(body_len).ok_or(FrameError::InvalidLength)?;
        if input.len() < expected {
            return Err(FrameError::Truncated);
        }
        if input.len() != expected {
            return Err(FrameError::InvalidLength);
        }
        let version = u16::from_be_bytes([input[4], input[5]]);
        if version != PROTOCOL_VERSION {
            return Err(FrameError::UnsupportedVersion(version));
        }
        let kind_raw = u16::from_be_bytes([input[6], input[7]]);
        let kind = MessageKind::try_from(kind_raw)?;
        let request_id = u64::from_be_bytes(input[8..16].try_into().map_err(|_| FrameError::Truncated)?);
        Ok(Self { version, kind, request_id, payload: input[16..expected].to_vec() })
    }
}

/// Reads exactly one frame from a stream and rejects oversized lengths before
/// allocating the body buffer. Socket read/write timeouts must be configured
/// by the transport owner before calling this function.
pub fn read_frame<R: Read>(reader: &mut R) -> Result<Frame, FrameError> {
    let mut prefix = [0u8; 4];
    reader.read_exact(&mut prefix).map_err(map_io)?;
    let body_len = u32::from_be_bytes(prefix) as usize;
    if body_len < HEADER_BYTES {
        return Err(FrameError::InvalidLength);
    }
    if body_len > MAX_FRAME_BYTES {
        return Err(FrameError::FrameTooLarge { actual: body_len, maximum: MAX_FRAME_BYTES });
    }
    let mut bytes = Vec::with_capacity(4 + body_len);
    bytes.extend_from_slice(&prefix);
    bytes.resize(4 + body_len, 0);
    reader.read_exact(&mut bytes[4..]).map_err(map_io)?;
    Frame::decode(&bytes)
}

pub fn write_frame<W: Write>(writer: &mut W, frame: &Frame) -> Result<(), FrameError> {
    let bytes = frame.encode()?;
    writer.write_all(&bytes).map_err(map_io)
}

fn map_io(error: std::io::Error) -> FrameError {
    if error.kind() == std::io::ErrorKind::UnexpectedEof {
        FrameError::Truncated
    } else {
        FrameError::Io(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn frame_round_trip_preserves_fields() {
        let frame = Frame::new(MessageKind::SubmitGraph, 0x0102_0304_0506_0708, vec![1, 2, 3]).unwrap();
        assert_eq!(Frame::decode(&frame.encode().unwrap()).unwrap(), frame);
    }

    #[test]
    fn rejects_short_prefix() {
        assert_eq!(Frame::decode(&[0, 0, 0]), Err(FrameError::Truncated));
    }

    #[test]
    fn rejects_body_shorter_than_header() {
        assert_eq!(Frame::decode(&[0, 0, 0, 11]), Err(FrameError::InvalidLength));
    }

    #[test]
    fn rejects_truncated_body() {
        assert_eq!(Frame::decode(&[0, 0, 0, 12, 0, 1]), Err(FrameError::Truncated));
    }

    #[test]
    fn rejects_oversized_body_before_allocation() {
        let length = (MAX_FRAME_BYTES as u32 + 1).to_be_bytes();
        assert!(matches!(Frame::decode(&length), Err(FrameError::FrameTooLarge { .. })));
    }

    #[test]
    fn rejects_unknown_message_kind() {
        let bytes = [0, 0, 0, 12, 0, 1, 0, 99, 0, 0, 0, 0, 0, 0, 0, 1];
        assert_eq!(Frame::decode(&bytes), Err(FrameError::UnknownMessageKind(99)));
    }

    #[test]
    fn rejects_unsupported_version() {
        let bytes = [0, 0, 0, 12, 0, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1];
        assert_eq!(Frame::decode(&bytes), Err(FrameError::UnsupportedVersion(2)));
    }

    #[test]
    fn rejects_trailing_bytes() {
        let frame = Frame::new(MessageKind::Ping, 7, vec![]).unwrap();
        let mut bytes = frame.encode().unwrap();
        bytes.push(0);
        assert_eq!(Frame::decode(&bytes), Err(FrameError::InvalidLength));
    }

    #[test]
    fn stream_reader_handles_multiple_frames_without_overread() {
        let first = Frame::new(MessageKind::Ping, 1, vec![9]).unwrap();
        let second = Frame::new(MessageKind::Pong, 2, vec![8]).unwrap();
        let mut bytes = first.encode().unwrap();
        bytes.extend_from_slice(&second.encode().unwrap());
        let mut cursor = Cursor::new(bytes);
        assert_eq!(read_frame(&mut cursor).unwrap(), first);
        assert_eq!(read_frame(&mut cursor).unwrap(), second);
    }

    #[test]
    fn writer_emits_round_trip_frame() {
        let frame = Frame::new(MessageKind::Health, 11, vec![0, 1]).unwrap();
        let mut output = Vec::new();
        write_frame(&mut output, &frame).unwrap();
        assert_eq!(Frame::decode(&output).unwrap(), frame);
    }
}
