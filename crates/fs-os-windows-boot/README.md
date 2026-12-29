# fs-os-windows-boot

The boot clock of the Windows family (the part `BootClockPart` of the OS contract).

The boot id is the per-boot COUNTER the system keeps (`BootId` under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters`, read through `fs-os-windows-calls`), written `w<counter>`: the same for every look of one boot, higher after every reboot. No id is derived from a clock and none is guessed: a counter that cannot be read, or is 0, gives no boot id and the part refuses (`Refused(Unlookable)`). The ticks are the interrupt time, which counts the time of suspend. Two looks that disagree on the counter, or whose ticks run backwards, answer nothing.

The rules are pure functions and run on every platform; only the two system reads are Windows only, and the rows that read the real system run in the Windows job and name the source in the log. No `unsafe` here.

Written with AI assistance (Claude Sonnet 5.5). Licence: MIT or Apache-2.0.
