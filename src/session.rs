//! Pure explicit login flow around the bounded greetd transport.
use crate::wire::{ErrorKind, MessageKind, Peer, Request, Response};
use std::os::unix::net::UnixStream;

/// Mock-only session choices are literal argv, not a shell command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionChoice {
    Desktop,
    Console,
}
impl SessionChoice {
    pub fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Baby Dragon Desktop",
            Self::Console => "Recovery Console",
        }
    }
    pub(crate) fn argv(self) -> &'static [&'static str] {
        match self {
            Self::Desktop => &["/usr/bin/baby-dragon-session"],
            Self::Console => &["/bin/bash", "--login"],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Account {
    Dragon,
    Visitor,
}
impl Account {
    pub fn label(self) -> &'static str {
        match self {
            Self::Dragon => "Dragon",
            Self::Visitor => "Visitor",
        }
    }
    pub(crate) fn username(self) -> &'static str {
        match self {
            Self::Dragon => "dragon",
            Self::Visitor => "visitor",
        }
    }
}

pub enum Phase {
    Idle,
    Challenge { kind: MessageKind, prompt: String },
    Ready,
    Started,
    Rejected,
    Failed,
}

/// Failed protocol or I/O is terminal. Acquire a fresh fixture to try again.
pub struct Session {
    peer: Peer,
    phase: Phase,
    selected: Option<SessionChoice>,
}
impl Session {
    pub(crate) fn new(stream: UnixStream) -> Result<Self, crate::wire::WireError> {
        Ok(Self {
            peer: Peer::new(stream)?,
            phase: Phase::Idle,
            selected: None,
        })
    }
    pub fn phase(&self) -> &Phase {
        &self.phase
    }
    pub fn selected(&self) -> Option<SessionChoice> {
        self.selected
    }
    pub fn begin(&mut self, user: Account, choice: SessionChoice) -> bool {
        if !matches!(self.phase, Phase::Idle) {
            return false;
        }
        self.selected = Some(choice);
        self.advance(&Request::CreateSession {
            username: user.username(),
        });
        true
    }
    /// Informational prompts require None; visible or secret prompts require Some.
    /// The caller's borrowed answer is never retained in Session.
    pub fn answer(&mut self, answer: Option<&str>) -> bool {
        let Phase::Challenge { kind, .. } = self.phase else {
            return false;
        };
        let needs_answer = matches!(kind, MessageKind::Visible | MessageKind::Secret);
        if needs_answer != answer.is_some() || answer.is_some_and(|v| v.len() > 4096) {
            return false;
        }
        self.advance(&Request::PostAuthMessageResponse { response: answer });
        true
    }
    pub fn start(&mut self) -> bool {
        if !matches!(self.phase, Phase::Ready) {
            return false;
        }
        let Some(choice) = self.selected else {
            return false;
        };
        self.phase = match self.peer.exchange(&Request::StartSession {
            cmd: choice.argv(),
            env: &[],
        }) {
            Ok(Response::Success) => Phase::Started,
            _ => Phase::Failed,
        };
        true
    }
    pub fn cancel(&mut self) -> bool {
        if !matches!(self.phase, Phase::Challenge { .. } | Phase::Ready) {
            return false;
        }
        self.phase = match self.peer.exchange(&Request::CancelSession) {
            Ok(Response::Success) => Phase::Idle,
            _ => Phase::Failed,
        };
        self.selected = None;
        true
    }
    fn advance(&mut self, request: &Request<'_>) {
        self.phase = match self.peer.exchange(request) {
            Ok(Response::Success) => Phase::Ready,
            Ok(Response::AuthMessage {
                auth_message_type,
                auth_message,
            }) => Phase::Challenge {
                kind: auth_message_type,
                prompt: auth_message
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(256)
                    .collect(),
            },
            Ok(Response::Error {
                error_type: ErrorKind::AuthError,
                ..
            }) => Phase::Rejected,
            _ => Phase::Failed,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{read_frame, write_frame};
    use serde_json::Value;

    #[test]
    fn disconnected_peer_fails_closed() {
        let (client, server) = UnixStream::pair().unwrap();
        drop(server);
        let mut session = Session::new(client).unwrap();
        assert!(session.begin(Account::Dragon, SessionChoice::Desktop));
        assert!(matches!(session.phase(), Phase::Failed));
        assert!(!session.start());
        assert!(!session.begin(Account::Dragon, SessionChoice::Desktop));
    }

    #[test]
    fn unexpected_auth_challenge_after_start_is_terminal() {
        let (client, mut server) = UnixStream::pair().unwrap();
        let mock = std::thread::spawn(move || {
            assert_eq!(
                read_frame::<Value>(&mut server).unwrap()["type"],
                "create_session"
            );
            write_frame(&mut server, &Response::Success).unwrap();
            let command = read_frame::<Value>(&mut server).unwrap();
            assert_eq!(
                command,
                serde_json::json!({"type":"start_session","cmd":["/bin/bash","--login"],"env":[]})
            );
            write_frame(
                &mut server,
                &Response::AuthMessage {
                    auth_message_type: MessageKind::Secret,
                    auth_message: "unexpected after start".into(),
                },
            )
            .unwrap();
        });
        let mut session = Session::new(client).unwrap();
        assert!(session.begin(Account::Dragon, SessionChoice::Console));
        assert!(matches!(session.phase(), Phase::Ready));
        assert!(session.start());
        assert!(matches!(session.phase(), Phase::Failed));
        assert!(!session.answer(Some("fixture")));
        assert!(!session.start());
        mock.join().unwrap();
    }
}
