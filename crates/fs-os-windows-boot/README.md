# fs-os-windows-boot

The boot clock of the Windows family (the part `BootClockPart` of the OS contract).

Windows has no boot id to read, and this family does not make one up. The boot id is the boot TIME, derived as the wall clock minus the system tick count, rounded down to a coarse bucket (`BOOT_BUCKET_SECONDS`). It is stable for one boot as long as the wall clock does not jump across a bucket border, and it differs after a reboot. Because of that it is only good where a plan needs "this boot"; two looks of one boot that disagree (a clock that was set, a bucket border between the looks) answer `Refused`, never a guessed id. The ticks are the interrupt time, which counts the time of suspend.

The rules are pure functions and run on every platform; only the two system reads (through `fs-os-windows-calls`) are Windows only. No `unsafe` here.

Written with AI assistance (Claude Sonnet 5.5). Licence: MIT or Apache-2.0.
