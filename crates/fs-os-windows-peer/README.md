# fs-os-windows-peer

The peer of a named-pipe client on Windows. The user comes from the token the pipe gives (never from a process id), the process id from the pipe, and the same-user rule compares the user with the user of this process. A client whose token cannot be read is refused, never answered as "same user". Safe code only (`forbid(unsafe_code)`); the system calls are in `fs-os-windows-calls`.

Timing: measured on the Windows runner, the system gives the token of a connected client even before its first message (the context is taken at connect); an older system may refuse until the first message. Ask `pipe_peer` after the first read where you can; a refusal is never an answer of "same user".

Process id reuse: the process is opened by the id the pipe names; the part refuses (as gone) when that process is not run by the user of the pipe's token, so the start time in the facts is never a stranger's.

State: the part of the contract (`PeerPart`) is not implemented on this family yet; the contract needs two changes first (see `CHECKLIST.md`).
