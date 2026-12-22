# fs-os-windows checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] first landing: the branch `unreviewed/first-landing` is reviewed and landed
- [ ] 23.12. S3 (rpc 0.15.0 #7): crate `fs-os-windows-way`: `WindowsWay` (named pipe: reject remote clients, first-instance flag, own-SID DACL), the pipe wrapper that holds the accept moment and calls `fs_kernel_way::caller_of_client` / `caller_of_server`; moved from `fs-rpc` `transport/windows.rs` and `windows/{way,served,name,place,pipe}.rs` with their tests. Waits for rpc step b.
- [ ] 23.12. S3 rows: the Windows job green at the exact head, a smoke start that opens and connects the pipe way, a row "unreadable client token = refused" (Advisor2), security rows from Advisor2 and Advisor3.
- [ ] 23.12. #8 (Instances): `end_server_holding`, the pipe-based takeover and the process handle checks (Advisor3 W3) land here after the way.
