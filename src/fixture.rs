//! Private in-process mock greetd. No inherited socket variable, PAM, account,
//! command execution, login manager or filesystem socket path is consulted.
use crate::{
    session::Session,
    wire::{ErrorKind, MessageKind, Response, WireError, read_frame, write_frame},
};
use serde::Deserialize;
use std::{os::unix::net::UnixStream, time::Duration};
use zeroize::Zeroize;

/// Synthetic challenge strings only; the UI never accepts real credential input.
pub const VISIBLE_FIXTURE: &str = "fixture-code";
pub const SECRET_FIXTURE: &str = "fixture-secret";

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MockRequest {
    CreateSession { username: String },
    PostAuthMessageResponse { response: Option<String> },
    StartSession { cmd: Vec<String>, env: Vec<String> },
    CancelSession,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Idle,
    Info,
    Visible,
    Secret,
    Error,
    Ready,
    Completed,
}

/// Creates an unnamed Unix socket pair restricted to this process. The mock
/// does not start any process or authenticate an actual user.
pub fn connect() -> Result<Session, WireError> {
    let (client, server) = UnixStream::pair()?;
    server.set_read_timeout(Some(Duration::from_secs(300)))?;
    server.set_write_timeout(Some(Duration::from_secs(2)))?;
    std::thread::Builder::new()
        .name("fixture-greetd".into())
        .spawn(move || serve(server))?;
    Session::new(client)
}
fn prompt(auth_message_type: MessageKind, auth_message: &str) -> Response {
    Response::AuthMessage {
        auth_message_type,
        auth_message: auth_message.into(),
    }
}
fn rejected() -> Response {
    Response::Error {
        error_type: ErrorKind::AuthError,
        description: "Synthetic authentication rejected".into(),
    }
}
fn protocol_error() -> Response {
    Response::Error {
        error_type: ErrorKind::Error,
        description: "Unexpected mock request".into(),
    }
}
fn serve(mut stream: UnixStream) {
    let mut step = Step::Idle;
    let mut visitor = false;
    while let Ok(request) = read_frame::<MockRequest>(&mut stream) {
        let reply = match request {
            MockRequest::CreateSession { username } if step == Step::Idle => {
                visitor = username == "visitor";
                if username == "dragon" || visitor {
                    step = Step::Info;
                    prompt(MessageKind::Info, "Private mock daemon connected.")
                } else {
                    rejected()
                }
            }
            MockRequest::PostAuthMessageResponse { mut response } => {
                let reply = match (step, response.as_deref()) {
                    (Step::Info, None) => {
                        step = Step::Visible;
                        prompt(MessageKind::Visible, "Fixture verification code")
                    }
                    (Step::Visible, Some(VISIBLE_FIXTURE)) => {
                        step = Step::Secret;
                        prompt(MessageKind::Secret, "Fixture secret challenge")
                    }
                    (Step::Secret, Some(SECRET_FIXTURE)) if visitor => {
                        step = Step::Error;
                        prompt(
                            MessageKind::Error,
                            "Visitor fixture is intentionally rejected.",
                        )
                    }
                    (Step::Error, None) => {
                        step = Step::Idle;
                        rejected()
                    }
                    (Step::Secret, Some(SECRET_FIXTURE)) => {
                        step = Step::Ready;
                        Response::Success
                    }
                    (Step::Visible | Step::Secret, Some(_)) => {
                        step = Step::Idle;
                        rejected()
                    }
                    _ => protocol_error(),
                };
                if let Some(value) = &mut response {
                    value.zeroize();
                }
                reply
            }
            MockRequest::StartSession { cmd, env } if step == Step::Ready => {
                if env.is_empty()
                    && (cmd == ["/usr/bin/baby-dragon-session"] || cmd == ["/bin/bash", "--login"])
                {
                    step = Step::Completed;
                    Response::Success
                } else {
                    protocol_error()
                }
            }
            MockRequest::CancelSession
                if matches!(
                    step,
                    Step::Info | Step::Visible | Step::Secret | Step::Error | Step::Ready
                ) =>
            {
                step = Step::Idle;
                Response::Success
            }
            _ => protocol_error(),
        };
        if write_frame(&mut stream, &reply).is_err() || step == Step::Completed {
            break;
        }
    }
}
