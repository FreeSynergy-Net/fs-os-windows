//! Rows of the Windows screen part: the prompt decides, nothing is captured without a yes, the cap holds. The last row uses the real GDI.

#![cfg(windows)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use fs_core_os::{
    Answer, AwayReason, ConsentKind, ConsentRequest, MAX_PIXELS, PromptAnswer, Refusal,
    RefusedReason, ScreenId, ScreenTarget, TakeId, TrustedPrompt, WindowId, ask_consent, grab,
};
use fs_core_time::{BootId, Ticks};
use fs_os_windows_screen::{Capture, Failure, GdiCapture, WindowsScreen};

const BOOT: &str = "0123456789abcdef0123456789abcdef";

fn now() -> (BootId, Ticks) {
    (
        BootId::parse(BOOT).expect("boot id"),
        Ticks::since_boot(Duration::from_secs(10)),
    )
}

/// A prompt that always answers the one thing it was told, and counts its questions.
struct Scripted {
    agreed: bool,
    asked: Arc<AtomicUsize>,
}

impl TrustedPrompt for Scripted {
    fn ask(&self, what: &ConsentRequest) -> Answer<PromptAnswer> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        Ok(PromptAnswer::new(self.agreed, what, now()))
    }
}

/// A capture of a scripted size that counts its calls and the cap it was given.
struct ScriptedCapture {
    size: (u32, u32),
    calls: Arc<AtomicUsize>,
    fails: bool,
}

impl Capture for ScriptedCapture {
    fn virtual_screen(&self, max_pixels: u64) -> Result<(u32, u32, Vec<u8>), Failure> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let (width, height) = self.size;
        if self.fails || u64::from(width) * u64::from(height) > max_pixels {
            return Err(Failure);
        }
        Ok((width, height, vec![9; width as usize * height as usize * 4]))
    }
}

fn request() -> ConsentRequest {
    ConsentRequest {
        target: ScreenTarget::Screen(ScreenId(0)),
        take: TakeId([7; 16]),
    }
}

struct Rig {
    screen: WindowsScreen,
    asked: Arc<AtomicUsize>,
    captures: Arc<AtomicUsize>,
}

fn rig(prompt: Option<bool>, size: (u32, u32), fails: bool) -> Rig {
    let asked = Arc::new(AtomicUsize::new(0));
    let captures = Arc::new(AtomicUsize::new(0));
    let prompt = prompt.map(|agreed| {
        Box::new(Scripted {
            agreed,
            asked: Arc::clone(&asked),
        }) as Box<dyn TrustedPrompt + Send + Sync>
    });
    let capture = ScriptedCapture {
        size,
        calls: Arc::clone(&captures),
        fails,
    };
    let screen = WindowsScreen::new(prompt, Box::new(|| Ok(now())), Box::new(capture));
    Rig {
        screen,
        asked,
        captures,
    }
}

fn take(screen: &WindowsScreen) -> Answer<fs_core_os::ScreenPicture> {
    let request = request();
    let proof = ask_consent(screen, &request)?;
    grab(screen, proof, &request.take)
}

#[test]
fn a_yes_gives_the_pixels_of_the_scripted_size() {
    let rig = rig(Some(true), (4, 3), false);
    let picture = take(&rig.screen).expect("picture");
    assert_eq!(
        (picture.pixels().width(), picture.pixels().height()),
        (4, 3)
    );
    assert_eq!(picture.pixels().rgba().len(), 4 * 3 * 4);
    assert_eq!(picture.consent(), ConsentKind::OurPrompt);
    assert_eq!(rig.asked.load(Ordering::SeqCst), 1);
    assert_eq!(rig.captures.load(Ordering::SeqCst), 1);
}

#[test]
fn a_no_is_refused_and_nothing_is_captured() {
    let rig = rig(Some(false), (4, 3), false);
    assert!(matches!(
        take(&rig.screen),
        Err(Refusal::Refused(RefusedReason::NotTrusted))
    ));
    assert_eq!(rig.asked.load(Ordering::SeqCst), 1);
    assert_eq!(rig.captures.load(Ordering::SeqCst), 0);
}

#[test]
fn without_a_prompt_there_is_no_way_and_nothing_is_captured() {
    let rig = rig(None, (4, 3), false);
    assert!(matches!(
        take(&rig.screen),
        Err(Refusal::Away(AwayReason::NoScreen))
    ));
    assert_eq!(rig.captures.load(Ordering::SeqCst), 0);
}

#[test]
fn the_asking_alone_captures_nothing() {
    let rig = rig(Some(true), (4, 3), false);
    let _proof = ask_consent(&rig.screen, &request()).expect("proof");
    assert_eq!(rig.captures.load(Ordering::SeqCst), 0);
}

#[test]
fn a_picture_over_the_cap_is_refused() {
    // One pixel more than the cap of the contract.
    let rig = rig(
        Some(true),
        (u32::try_from(MAX_PIXELS).unwrap() + 1, 1),
        false,
    );
    assert!(take(&rig.screen).is_err());
}

#[test]
fn a_failing_capture_is_refused_as_unlookable() {
    let rig = rig(Some(true), (4, 3), true);
    assert!(matches!(
        take(&rig.screen),
        Err(Refusal::Refused(RefusedReason::Unlookable))
    ));
}

#[test]
fn a_window_is_not_offered() {
    let rig = rig(Some(true), (4, 3), false);
    let request = ConsentRequest {
        target: ScreenTarget::Window(WindowId(1)),
        take: TakeId([1; 16]),
    };
    assert!(matches!(
        ask_consent(&rig.screen, &request),
        Err(Refusal::Away(AwayReason::NoScreen))
    ));
    assert_eq!(rig.captures.load(Ordering::SeqCst), 0);
}

#[test]
fn the_real_gdi_capture_gives_a_picture_with_a_size() {
    let (width, height, rgba) = GdiCapture
        .virtual_screen(MAX_PIXELS)
        .expect("a desktop to look at");
    assert!(width > 0 && height > 0);
    assert_eq!(rgba.len() as u64, u64::from(width) * u64::from(height) * 4);
}

#[test]
fn the_real_gdi_capture_refuses_a_cap_of_one_pixel() {
    assert_eq!(GdiCapture.virtual_screen(1), Err(Failure));
}

#[test]
fn another_screen_id_is_refused_before_the_person_is_asked() {
    let rig = rig(Some(true), (4, 3), false);
    let request = ConsentRequest {
        target: ScreenTarget::Screen(ScreenId(1)),
        take: TakeId([7; 16]),
    };
    assert!(matches!(
        ask_consent(&rig.screen, &request),
        Err(Refusal::Away(AwayReason::NoScreen))
    ));
    assert_eq!(rig.asked.load(Ordering::SeqCst), 0);
    assert_eq!(rig.captures.load(Ordering::SeqCst), 0);
}
