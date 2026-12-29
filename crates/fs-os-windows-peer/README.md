# fs-os-windows-peer

The peer of a named-pipe client on Windows. The user comes from the token the pipe gives (never from a process id), the process id from the pipe, and the same-user rule compares the user with the user of this process. A client whose token cannot be read is refused, never answered as "same user". Safe code only (`forbid(unsafe_code)`); the system calls are in `fs-os-windows-calls`.

The pipe gives a token only after the client has WRITTEN and the server has READ at least one message: ask `pipe_peer` after the first read, never before; a refusal before that is the system's answer, not a bug.

State: the part of the contract (`PeerPart`) is not implemented on this family yet; the contract needs two changes first (see `CHECKLIST.md`).
