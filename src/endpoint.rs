//! Kernel peer identity validation before accepting fixture IPC.
//! No endpoint path, inherited socket environment or host greetd connection.
use std::{io, os::unix::net::UnixStream};

#[cfg(target_os = "linux")]
fn verify(stream: &UnixStream, expected: rustix::net::UCred) -> io::Result<()> {
    let peer = rustix::net::sockopt::socket_peercred(stream)?;
    if peer != expected {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Untrusted greetd fixture peer",
        ));
    }
    Ok(())
}
#[cfg(target_os = "linux")]
fn own() -> rustix::net::UCred {
    use rustix::process::{getegid, geteuid, getpid};
    rustix::net::UCred {
        pid: getpid(),
        uid: geteuid(),
        gid: getegid(),
    }
}
pub(crate) fn verify_fixture_peer(stream: &UnixStream) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        verify(stream, own())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = stream;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Fixture peer credentials unavailable",
        ))
    }
}
#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    #[test]
    fn real_kernel_peer_identity_requires_exact_match() {
        let (left, right) = UnixStream::pair().unwrap();
        verify_fixture_peer(&left).unwrap();
        verify_fixture_peer(&right).unwrap();
        let mut wrong = own();
        wrong.uid = rustix::process::Uid::from_raw(if wrong.uid.as_raw() == 0 { 1000 } else { 0 });
        assert_eq!(
            verify(&left, wrong).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        let mut wrong = own();
        wrong.pid = rustix::process::Pid::from_raw(if wrong.pid.as_raw_pid() == 1 { 2 } else { 1 })
            .unwrap();
        assert_eq!(
            verify(&left, wrong).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
    }
}
