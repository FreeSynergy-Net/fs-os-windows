# fs-os-windows-screen

The screen part of the Windows family (`fs_core_os::ScreenPart`): a whole screen, all monitors, taken by GDI. The person's consent is our own trusted prompt, which the composition root of the host hands to `WindowsScreen::new`; `ask_consent` asks it and makes the proof (`ConsentKind::OurPrompt`). Without a prompt the part offers no way. Nothing is captured before the contract's `grab` has spent the proof; a capture that fails or exceeds the pixel cap is refused.

Windows of other programs are not taken here. The system calls live in `fs-os-windows-calls`; this crate is safe code only. Windows only (an empty crate elsewhere).

This repository is built with AI assistance (Claude), reviewed by the FreeSynergy sessions.
