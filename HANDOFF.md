# Handoff

Native developer fixture. Source modules cover actual greetd wire format with a private mock transport, challenge state machine, and native GPUI UI. Do not configure or install as a login manager. Real greeter authentication, secret input, trusted socket ownership, session start/exit, actual seat handoff and screen lock remain separate validation milestones.

Verified: seven unit/integration tests (real private socket exchange, progressive challenges,
explicit start, auth rejection, cancellation, malformed/oversize/truncated framing,
disconnection, unexpected reply rejection). Strict Clippy, formatting, docs and
headless fixture passed. Explicit invocation guard rejected no-mode startup.
Private virtual KWin + nested Baby Dragon compositor mapped the actual GPUI fixture;
synthetic screenshot inspected. No host authentication, configuration or display accessed.
Actual human keyboard/pointer interaction and real login/session handoff unverified.

Kernel peer verification: actual SO_PEERCRED for the private socketpair
must match the creating process PID/UID/GID before protocol traffic. Tests
refuse wrong UID and PID, alongside the existing disconnect, challenge and
cancel tests (eight total). Strict fmt, Clippy, docs and headless GUI passed.
The real daemon, real secrets and foreground session remain untested; a
production greeter cannot be enabled until trusted daemon/process and seat
handoff are tested in a disposable VM. No host greetd/PAM changes.
