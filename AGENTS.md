# Working on bd-greeter

Read [architecture](docs/architecture.md), [security](SECURITY.md) and [handoff](HANDOFF.md). Do not connect to the host greetd socket, accept real credentials, invoke PAM, configure a login manager, start sessions, or touch the physical seat. Use an unnamed synthetic Unix socket pair and validate bounded framing, explicit transitions and sanitized errors. Keep IPC, session state, fixture and view independent. Run `./scripts/check` and the private visual smoke if available. Commit with Agent and Requested-by trailers.
