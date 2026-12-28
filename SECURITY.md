# Security

Development-only preview, not a trusted authentication surface or screen lock. Never enter real credentials. There is no arbitrary credential input or executable/command field. The binary refuses implicit execution and ignores GREETD_SOCK. The fixture uses an unnamed socket pair and no external transport; no authentication, process launch, shutdown or system settings occur. Report protocol handling and accidental external side effects as bugs.

The wire codec enforces a 64 KiB payload cap before allocating, native-endian fixed 4 byte framing, read/write timeouts, bounded response length, and generic errors without bodies. Serialized/read byte buffers are zeroized on drop; the fixed synthetic answer strings are intentionally not secret. No promise is made that future GPUI/PAM password entry is memory-safe from process dumps or input interception.

A production greeter must have independent security review, trusted socket/peer verification, strong secret handling, secure compositor/seat environment, fail-closed session ownership, cleanup and recovery semantics, and end-to-end login testing in a disposable VM.
