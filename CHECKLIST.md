# fs-os-windows checklist

What is left to complete this repo (English; public, no internal notes). The contract is `fs-core-os`; the Unix family `fs-os-unix-peer` is the model of the layout (one node type per family, parts written once, the rest `Away`).

## First (the contract needs these before anything else on Windows)
- [ ] first landing: the branch `unreviewed/first-landing` is reviewed and landed.
- [ ] `fs-os-windows-peer`: the part `PeerPart` for a named-pipe client: the facts of the client (the process id from the pipe, the user from the token of the client, the start time of the process) as `PeerFacts`; `is_same_user` by the token user (security identifier) of this process; a client whose token cannot be read is refused, never answered as "same user". Rows: unreadable token refused, a client of another user is not the same user, a remote client is refused.
- [ ] The boot clock (`BootClockPart`): done in code (crate `fs-os-windows-boot`, the node answers it; docs/parts.md section 2): the boot id is the boot time (wall clock minus `GetTickCount64`, ten-minute bucket), ticks = interrupt time. Open: the rows on the Windows runner (a real look twice in one run: the same id, the ticks grow), the security rows, and the contract docs of fs-core-os say the id is coarse and good only where a plan needs "this boot" (card for the contract owner).
- [ ] The unsafe crate `fs-os-windows-calls` is written (calls, safe API, gate with mutant row); open: security-class rows, the rows on the Windows runner, then the first part (`PeerPart` on the pipe client) uses it. The rule (ruling 29.12.): ONE small own crate in this repo is the only place with `unsafe`. Conditions: `windows-sys` only, unchanged; no workspace lint override: `deny(unsafe_code)` everywhere and one `allow` in one module of that crate; a `SAFETY` comment on every block (owned handle with `Drop`, lengths and return values checked); a tiny safe API (the pid of a pipe client, the token user as a security identifier, the boot ticks); a grep gate in the checks with a mutant row proving that no other crate has `unsafe`; a security-class review and rows on the Windows runner. No faked boot id: the boot-id card below stays open.
- [ ] Workspace lint `unsafe_code = "forbid"` for every crate of this repo but `fs-os-windows-calls` (`forbid` cannot be lowered in a crate, so it needs a lint table per crate and the calls crate outside it): later, with the second crate.
- [ ] The peer part is implemented on the contract shape of fs-core-os dd827b82 (`WindowsPeerNode`, `peer_of` from the pipe: user from the token as `UserId`, process creation time as `ProcessStart`; `is_same_user`; `peer_process` proves the process by its start): open until the contract is landed and indexed (the crate patches `fs-core-os` by sha); the elevation prompt, the boot clock and every other part stay away.

## Then
- [ ] `fs-os-windows-way`: the named-pipe link (`LinkPart::kind` = `NamedPipe`, `listen`): reject remote clients, first-instance flag, a security descriptor for the own user only, the pipe wrapper that holds the accept moment and asks the peer part; moved from the old rpc transport (`transport/windows.rs`), not rebuilt.
- [ ] `ProcessImagePart`: the image path of a process read through its handle, proved to be the same process (start time read again), as on Unix.
- [ ] `PrivateFolderPart`, `KeyFilePart`, `TrustedPathPart`, `FileHandlePart`: folders and files of the user only (access control list of the owner alone), a path judged through an open handle, no link followed.
- [ ] `PrivilegePart` (the elevation prompt, `argv_for`): stays `Away` until the install-plan helper exists for Windows.
- [ ] `PackageSystemPart` (msi), `ScreenPart`, `ProcessesPart`, `OutputFolderPart`, `SealedStartPart`: later, each with its own rows.
- [ ] Instances: the takeover by pipe and the process-handle checks (never a bare process id) land after the way.
- [ ] Rows for everything above run in the Windows job (`windows` workflow) at the exact head; the fakes of the contract are the rustc cfg `fs_os_fake`.
- [ ] Card (for the Link part): a server that holds no live instance passes `first = true` again; an instance with `first = false` joins whatever pipe holds the name.
- [ ] Card (pid reuse): the pid reuse after `pipe_server_pid`: cross-check the OWNER SID of the pipe (the server's user) against the process the pid names.
- [ ] Card (no end of its own): `pipe_read` and `pipe_write` have no end of their own (a limit parameter and a cancel), so a stuck peer blocks the caller; the part above bounds it.
