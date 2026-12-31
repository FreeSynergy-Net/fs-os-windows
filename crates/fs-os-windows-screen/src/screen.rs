//! `WindowsScreen`: the screen part over a trusted prompt and a capture.
//!
//! Pattern: Template Method (the contract's `grab`) - this type writes only `ways`, `now`, `trusted_prompt` and `pixels_of`. With a prompt
//! `ask_consent` asks it and makes the proof of kind `OurPrompt`, so `consent_of` stays the default (`Away`). Without a prompt there is no
//! way (`Away(no-screen)`): nothing is ever captured without the person's yes.

use fs_core_os::sealed::Sealed;
use fs_core_os::{
    Answer, AwayReason, MAX_PIXELS, Pixels, PromptCall, Refusal, RefusedReason, ScreenId,
    ScreenPart, ScreenTarget, ScreenWays, Spent, TrustedPrompt, away,
};
use fs_core_time::{BootId, Ticks};

use crate::capture::Capture;

/// The boot clock of the node, asked at every look (the proof's expiry and the age of the prompt's answer are read against it).
pub type Clock = Box<dyn Fn() -> Answer<(BootId, Ticks)> + Send + Sync>;

/// The prompt as the composition root hands it over.
type Prompt = Box<dyn TrustedPrompt + Send + Sync>;

/// The only screen id this part answers: it means the whole virtual screen, all monitors in one picture.
pub const WHOLE_VIRTUAL_SCREEN: ScreenId = ScreenId(0);

/// The screen part of the Windows family: the whole virtual screen only (all monitors), no single monitor yet.
pub struct WindowsScreen {
    prompt: Option<Prompt>,
    clock: Clock,
    capture: Box<dyn Capture>,
}

impl WindowsScreen {
    /// The part over the prompt the composition root gives (`None`: no way, nothing is ever taken), the node's boot clock and a capture.
    #[must_use]
    pub fn new(prompt: Option<Prompt>, clock: Clock, capture: Box<dyn Capture>) -> Self {
        Self {
            prompt,
            clock,
            capture,
        }
    }
}

impl std::fmt::Debug for WindowsScreen {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "WindowsScreen")
    }
}

impl Sealed for WindowsScreen {}

impl ScreenPart for WindowsScreen {
    fn ways(&self) -> Answer<ScreenWays> {
        if self.prompt.is_some() {
            Ok(ScreenWays::new(false, true))
        } else {
            away(AwayReason::NoScreen)
        }
    }

    fn now(&self) -> Answer<(BootId, Ticks)> {
        (self.clock)()
    }

    fn trusted_prompt(&self, _call: &PromptCall) -> Option<&dyn TrustedPrompt> {
        self.prompt
            .as_deref()
            .map(|prompt| prompt as &dyn TrustedPrompt)
    }

    fn can_take(&self, target: ScreenTarget) -> bool {
        target == ScreenTarget::Screen(WHOLE_VIRTUAL_SCREEN)
    }

    fn pixels_of(&self, spent: &Spent) -> Answer<Pixels> {
        // The one id that means the whole virtual screen (all monitors). The yes was given to exactly this target, so every other id is refused
        // until a single-monitor take exists (card), and the prompt must say that all screens are taken.
        if spent.target() != ScreenTarget::Screen(WHOLE_VIRTUAL_SCREEN) {
            return away(AwayReason::NoScreen);
        }
        let (width, height, rgba) = self
            .capture
            .virtual_screen(MAX_PIXELS)
            .map_err(|_| Refusal::Refused(RefusedReason::Unlookable))?;
        Pixels::new(width, height, rgba).map_err(Refusal::Refused)
    }
}
