//! Bounded greetd IPC framing. Never log a message body or secret.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    time::Duration,
};
use zeroize::Zeroizing;

/// Maximum encoded message length, checked before allocation.
pub const MAX_FRAME: usize = 64 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    Visible,
    Secret,
    Info,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    AuthError,
    Error,
}

// Request intentionally has no Debug implementation: response can be secret.
#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request<'a> {
    CreateSession {
        username: &'a str,
    },
    PostAuthMessageResponse {
        response: Option<&'a str>,
    },
    StartSession {
        cmd: &'a [&'a str],
        env: &'a [&'a str],
    },
    CancelSession,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Success,
    Error {
        error_type: ErrorKind,
        description: String,
    },
    AuthMessage {
        auth_message_type: MessageKind,
        auth_message: String,
    },
}

/// Wire errors deliberately omit source bytes and remote descriptions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireError {
    Io,
    Length,
    Json,
}
impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Io => "IPC stopped or timed out",
            Self::Length => "IPC frame length rejected",
            Self::Json => "IPC message rejected",
        })
    }
}
impl std::error::Error for WireError {}
impl From<io::Error> for WireError {
    fn from(_: io::Error) -> Self {
        Self::Io
    }
}

pub(crate) fn write_frame<T: Serialize>(io: &mut impl Write, value: &T) -> Result<(), WireError> {
    let payload = Zeroizing::new(serde_json::to_vec(value).map_err(|_| WireError::Json)?);
    if payload.is_empty() || payload.len() > MAX_FRAME {
        return Err(WireError::Length);
    }
    io.write_all(&(payload.len() as u32).to_ne_bytes())?;
    io.write_all(&payload)?;
    io.flush()?;
    Ok(())
}
pub(crate) fn read_frame<T: DeserializeOwned>(io: &mut impl Read) -> Result<T, WireError> {
    let mut prefix = [0; 4];
    io.read_exact(&mut prefix)?;
    let length = u32::from_ne_bytes(prefix) as usize;
    if length == 0 || length > MAX_FRAME {
        return Err(WireError::Length);
    }
    let mut payload = Zeroizing::new(vec![0; length]);
    io.read_exact(&mut payload)?;
    serde_json::from_slice(&payload).map_err(|_| WireError::Json)
}

/// Connection only supplied by the private mock socket pair. No path-based API.
pub(crate) struct Peer(UnixStream);
impl Peer {
    pub(crate) fn new(stream: UnixStream) -> Result<Self, WireError> {
        crate::endpoint::verify_fixture_peer(&stream)?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        Ok(Self(stream))
    }
    pub(crate) fn exchange(&mut self, request: &Request<'_>) -> Result<Response, WireError> {
        write_frame(&mut self.0, request)?;
        read_frame(&mut self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    #[test]
    fn native_byte_order_and_json_tags() {
        let mut bytes = Vec::new();
        write_frame(&mut bytes, &Request::CreateSession { username: "dragon" }).unwrap();
        assert_eq!(
            u32::from_ne_bytes(bytes[..4].try_into().unwrap()) as usize,
            bytes.len() - 4
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes[4..]).unwrap(),
            serde_json::json!({"type":"create_session","username":"dragon"})
        );
        let mut bytes = Vec::new();
        write_frame(
            &mut bytes,
            &Request::PostAuthMessageResponse { response: None },
        )
        .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes[4..]).unwrap(),
            serde_json::json!({"type":"post_auth_message_response","response":null})
        );
    }
    #[test]
    fn malformed_empty_overlong_and_truncated_frames_rejected() {
        for len in [0, MAX_FRAME + 1] {
            let mut bytes = Cursor::new((len as u32).to_ne_bytes());
            assert!(matches!(
                read_frame::<Response>(&mut bytes),
                Err(WireError::Length)
            ));
        }
        let mut truncated = Cursor::new([4u32.to_ne_bytes().as_slice(), b"x"].concat());
        assert!(matches!(
            read_frame::<Response>(&mut truncated),
            Err(WireError::Io)
        ));
        let mut invalid = Cursor::new([1u32.to_ne_bytes().as_slice(), b"x"].concat());
        assert!(matches!(
            read_frame::<Response>(&mut invalid),
            Err(WireError::Json)
        ));
    }
}
