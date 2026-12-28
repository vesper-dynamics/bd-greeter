# Baby Dragon Greeter

<img src="assets/repo-mark.svg" align="right" width="96" alt="Baby Dragon Greeter mark">

Native Rust / GPUI development preview of the Baby Dragon login experience. Uses the shared [bd-gui](https://github.com/vesper-dynamics/bd-gui) palette and genuine greetd IPC framing over an unnamed private Unix socket pair.

**Development only.** No access to host authentication, PAM, the actual greetd socket, login manager or physical seat. The window never accepts real credentials, never launches a session, and is not a screen lock. Account and session options are synthetic. The mock daemon deliberately exercises informational, visible, secret and error messages before an explicit Start request.

## Try the fixture

From the existing Baby Dragon sibling checkout:

```sh
cargo build --locked
./target/debug/bd-greeter --fixture
```

Select Dragon for a successful mock authentication or Visitor for deliberate rejection. Use the visible Continue / Send fixture code / Send fixture secret buttons; the final Start mock session only sends a literal command array to the in-process mock. Cancel returns to account choice. Reset creates a fresh mock connection. No desktop entry is installed or shipped: this is not yet a login-manager component to enable in the installed system.

```sh
./scripts/check
./scripts/visual-smoke # optional; requires previously built bd-compositor and virtual KWin
```

The visual smoke uses a fresh mount/network namespace, private /tmp and Wayland host, temporary HOME/XDG paths and synthetic fixtures.

## Protocol and next steps

See [architecture](docs/architecture.md), [security](SECURITY.md) and [handoff](HANDOFF.md). Real seat integration is deferred until authenticated interaction, cancellation, process teardown, foreground VT handoff, secret handling and recovery are reviewed and tested in an isolated VM. This repository must not be configured as a real greeter yet.

MIT licensed.
