# The parts of the contract on the Windows family

Written 29.12.2026 (AI-written, Claude Sonnet 5.5). Source of the parts: `fs-core-os` (`windows_node.rs` is the null node that answers every part `Away(not-answered)` today). "Plan" is what this family will answer; "stays away" names the reason code the contract already has, so a row can ask the part on Windows and get a stable word. Nothing here needs `unsafe` to DECIDE; the calls that answer a part do (see the card on the `unsafe` rule in `CHECKLIST.md`).

## 1. Parts and their plan on Windows
1. `PeerPart` (facts of a pipe client, same-user rule, process handle): PLAN. Process id of the client from the pipe, user from the token of the client, start time of the process; the same-user rule compares the security identifier. A client whose token cannot be read is refused. Never `Away(no-peer-pid)`: a named pipe names its client process.
2. `ProcessImagePart` (image path of a process, proved by its handle): PLAN, after the peer part (same proof: the start time is read again after the handle was made).
3. `BootClockPart` (boot id and ticks from one look): answered by `fs-os-windows-boot` through the node (section 2); it must NEVER answer `Away(no-suspend-count)` as a pretence and must never feed a grace, deadline or epoch from a clock that does not count suspend.
4. `PrivateFolderPart`, `KeyFilePart`, `TrustedPathPart`, `FileHandlePart`: PLAN. A folder or file of the own user only (the access control list names the owner alone), judged through an open handle, no link followed (reparse points count as links). Stays `Away(not-answered)` until built.
5. `LinkPart` (kind and listen): PLAN, `LinkKind::NamedPipe`; listen takes the pipe name with the first-instance flag and a descriptor for the own user only; remote clients are refused.
6. `OutputFolderPart`, `ModuleFolderPart`, `PlacesPart`, `ProcessesPart`: PLAN, later, each with its own rows.
7. `TrustedProgramPart`: PLAN, later: the program of a name is the file under the system program folder, checked through a handle and its signature (to design); stays `Away(not-answered)`.
8. `PrivilegePart` (the elevation prompt, `argv_for`): stays `Away(not-answered)` today, which is true: Windows HAS a prompt that is not built. It becomes `NoElevation` NEVER (that code says "the family cannot ask"); it becomes real when the plan helper for Windows exists.
9. `PackageSystemPart` (msi): PLAN, later, its own rows; the elevation goes through the same plan id as everywhere.
10. `ScreenPart`: PLAN, later (windows and screens exist on Windows: never `NoScreen`).
11. `SealedStartPart`: stays `Away(no-sealed-start)` until a way to start a program sealed (a restricted token or a job object) is designed and reviewed; this is a real "not yet", and the code says so in a stable word.
12. The random source (secret random bytes): PLAN (the system generator); never `Away(no-random-source)`.

## 2. The boot id (decided 29.12.: the system's own counter, no id is faked)
The boot id is the per-boot COUNTER the system keeps: the `BootId` value (a `REG_DWORD`) under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters`, read by `fs-os-windows-calls` (the one crate with `unsafe`), written `w<counter>` by `fs-os-windows-boot`. It is the same for every look of one boot and higher after every reboot, however close the reboot was in time. The ticks are the interrupt time (`QueryInterruptTime`), which counts the time of suspend.
No id is derived from a clock (a boot time rounded to a bucket would give one id to a reboot inside the bucket and let the id change inside one boot) and none is made by this family. A counter that cannot be read, or is 0, two looks that disagree on the counter, ticks that run backwards: the part answers `Refused(Unlookable)`, never a guessed id. The rows on the Windows runner name the source in the log and check: the counter is above 0 and equal over two looks. If the runner shows that the source does not verify, the part stays `Away(not-answered)` until another source is verified.
