# Changelog

Version = tag.

## 0.1.0

- `fs-os-windows-screen` (AI-written, Claude Sonnet 5.5; security class): `WindowsScreen`, the screen part for a whole screen (all monitors): the person's consent is the trusted prompt the host hands over (no prompt: no way, nothing captured), the pixels come from a `Capture` port (real: `GdiCapture`) only after the contract's `grab` spent the proof, capped at `MAX_PIXELS`. `fs-os-windows-calls` gained `capture_virtual_screen` (per-monitor DPI awareness for the call and the old awareness restored, the virtual-screen rectangle, the size checked before any allocation, GDI objects owned and released on every exit, RGBA top row first) and two counters for the leak rows.

- `fs-os-windows-peer` (AI-written, Claude Sonnet 5.5; security class): `pipe_peer` gives the client of a named pipe (process id and user from the token), `is_same_user` compares with the user of this process; safe code only; asked after the first message was read; rows with a real pipe (before the first message, a handle that is no pipe, a closed client).

Working version, only lightly tested, may change.

- First version (AI-written, Claude Sonnet 5.5; security class): `fs-os-windows-calls`, the only crate of the family with `unsafe` code: the process id of the client of a named pipe, the user (security identifier) of a process token, and the ticks since boot that count suspend. Only `windows-sys`, unchanged. A gate test keeps `unsafe` out of every other file. A peer is judged by `pipe_client_user_sid` (the token the pipe gives, the thread back to itself before anything is read, an anonymous token refused), never by a process id. No boot id (there is none to read on Windows) and no part of the contract is answered yet.
