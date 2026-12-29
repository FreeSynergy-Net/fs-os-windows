# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version (AI-written, Claude Sonnet 5.5; security class): `fs-os-windows-calls`, the only crate of the family with `unsafe` code: the process id of the client of a named pipe, the user (security identifier) of a process token, and the ticks since boot that count suspend. Only `windows-sys`, unchanged. A gate test keeps `unsafe` out of every other file. A peer is judged by `pipe_client_user_sid` (the token the pipe gives, the thread back to itself before anything is read, an anonymous token refused), never by a process id. No boot id (there is none to read on Windows) and no part of the contract is answered yet.
