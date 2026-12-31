# Working on bd-greeter

Develop a login screen against a mock greetd. Not a login manager yet.

Follow the [shared rules](../baby-dragon/AGENTS.md). [HANDOFF.md](HANDOFF.md) says what is true now.

**Start in** [docs/architecture.md](docs/architecture.md) and [SECURITY.md](SECURITY.md).

**Rules here**

- Do not connect to the host greetd socket, accept real credentials, invoke PAM, configure a login
  manager, start sessions or touch the physical seat.
- Use an unnamed synthetic Unix socket pair. Validate bounded framing, explicit transitions and sanitized errors.
- Keep IPC, session state, fixture and view independent.
