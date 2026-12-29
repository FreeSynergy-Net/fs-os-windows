# fs-os-windows-calls

The ONLY crate of the Windows family that holds `unsafe` code. Every other crate of this repo forbids it, and a check (`tests/unsafe_gate.rs`) keeps it so. The crate root denies `unsafe_code`; exactly one module (`calls`) allows it, and every `unsafe` block there carries a `SAFETY` comment.

The safe API is three calls and one value:
1. `pipe_client_pid`: the process id of the client of a named pipe (the server end of the pipe).
2. `process_user_sid` / `own_user_sid`: the security identifier of the user of a process token (`Sid`, a copy of the bytes, compared by bytes, shown as text on request).
3. `boot_ticks`: the ticks since boot in units of 100 ns, counting the time of suspend. It is NOT a boot id: there is none on Windows (see `docs/parts.md` of the repo).

Only `windows-sys` is used, unchanged. On every target but Windows the crate is empty.
