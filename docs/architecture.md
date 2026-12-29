# Architecture

- `wire`: greetd IPC request/response definitions and bounded length-prefixed UTF-8 JSON per [greetd-ipc(7)](https://man.archlinux.org/man/greetd-ipc.7).
- `session`: explicit state machine. Idle → CreateSession → one or more authentication challenges → Ready → explicit StartSession → Started. Info/error require acknowledgement without an answer; visible/secret require a bounded answer. Cancellation discards selected session and returns to Idle. Unexpected replies, I/O or decode failures are terminal; retry opens a fresh fixture.
- `fixture`: mock daemon is a thread sharing an unnamed Unix socket with the client; challenge/account/session values are synthetic. Only fixed literal argv is accepted, with no environment modifications. It never starts a process.
- `view`: GPUI renders account and session selection, mock challenges and explicit review/start. It uses shared bd-gui controls, palette, native frame resizing and drag.
- `main`: refuses no-mode invocation. Only --fixture or --headless-check allowed. Host environment variables cannot select a socket endpoint.

These are tested development components. The protocol semantics have not been validated against actual greetd or PAM. In a real production greeter, the session starts when the greeter exits after StartSession success; that teardown must be independently reviewed and verified, alongside physical seat handoff. The development fixture intentionally doesn't model real credential collection or process teardown. No desktop registration or native session launcher configuration is supplied here.

## Trusted endpoint boundary

Every accepted fixture Unix socket pair is now checked against Linux's
kernel-supplied SO_PEERCRED PID/UID/GID for its creating process. Mismatched
peer identity fails before any wire exchange; the test uses actual socket
credentials, not a value supplied by a protocol message. No arbitrary socket
path or `GREETD_SOCK` is ever opened. This is a fixture-specific gate, not a
production daemon identity proof: real greetd identity must be established
from its trusted foreground session supervisor and a root-owned private
socket (no untrusted environment fallback), with peer credentials, lifetime
and session identity verified.

Production acceptance requires a disposable VM with a synthetic greeter
account and login users, explicit trusted greetd process/seat/VT ownership,
real PAM cancellation/identity and session handoff checks. Test correct and
wrong passwords, unknown account, cancellation during every challenge,
hang/disconnect, no command on failed auth, stale challenge refusal,
unprivileged greeter, exact configured session argv and clean return to
greeter when a session ends. Keep responses borrowed/zeroized and opaque
errors; do not add real secret fields until secure input and transport are
reviewed. Never confer trust from a path/environment name alone or launch the
greeter on the installed host. No real startup config is shipped.
