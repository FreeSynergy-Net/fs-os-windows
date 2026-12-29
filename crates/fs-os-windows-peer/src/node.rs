//! The Windows family node: the parts this family answers, every other part the root's `Away`.
//!
//! Pattern: Composite + Null Object - the node implements every part of the contract; what it does not answer yet keeps the default
//! `Away`. The peer part is the only part answered so far (the pipe client); the elevation prompt says `not-answered` (Windows has one,
//! it is not built), never `no-elevation`.

use std::ffi::OsString;

use fs_core_os::sealed::Sealed;
use fs_core_os::{
    Answer, AwayReason, BootClockPart, ElevatedCommand, FileHandlePart, KeyFilePart, LinkPart,
    ModuleFolderPart, OsNode, OutputFolderPart, PackageFiles, PackageSystemPart, PeerPart,
    PlacesPart, PrivateFolderPart, PrivilegePart, ProcessImagePart, ProcessesPart, Refusal,
    RefusedReason, Running, TrustedPathPart, TrustedProgramPart, away,
};
use fs_os_windows_boot::{BootId, Ticks};

/// The Windows family node.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsPeerNode;

impl Sealed for WindowsPeerNode {}
impl KeyFilePart for WindowsPeerNode {}
impl PrivateFolderPart for WindowsPeerNode {}
impl FileHandlePart for WindowsPeerNode {}
impl ModuleFolderPart for WindowsPeerNode {}
impl TrustedPathPart for WindowsPeerNode {}
impl TrustedProgramPart for WindowsPeerNode {}
impl ProcessImagePart for WindowsPeerNode {}
impl LinkPart for WindowsPeerNode {}
impl PlacesPart for WindowsPeerNode {}
impl PackageSystemPart for WindowsPeerNode {}
impl OutputFolderPart for WindowsPeerNode {}

/// The boot clock: a coarse boot id (the boot time, wall clock minus the system tick count, rounded to ten minutes) and the ticks that
/// count suspend. There is no boot id to read on Windows and none is faked: the id is good only where a plan needs "this boot"; two
/// looks that disagree (a clock that was set, a border between buckets) are `Refused(Unlookable)`, never a guessed id.
impl BootClockPart for WindowsPeerNode {
    fn boot_ticks(&self) -> Answer<(BootId, Ticks)> {
        fs_os_windows_boot::read_now().ok_or(Refusal::Refused(RefusedReason::Unlookable))
    }
}

impl ProcessesPart for WindowsPeerNode {
    fn running(&self, _files: &PackageFiles) -> Running {
        Running::Unknown
    }
}

impl PrivilegePart for WindowsPeerNode {
    fn can_ask(&self) -> Answer<()> {
        away(AwayReason::NotAnswered)
    }
    fn argv_for(&self, _command: &ElevatedCommand) -> Answer<Vec<OsString>> {
        away(AwayReason::NotAnswered)
    }
}

impl OsNode for WindowsPeerNode {
    fn name(&self) -> &'static str {
        "windows"
    }
    fn peer(&self) -> &dyn PeerPart {
        self
    }
    fn trusted_path(&self) -> &dyn TrustedPathPart {
        self
    }
    fn trusted_program(&self) -> &dyn TrustedProgramPart {
        self
    }
    fn process_image(&self) -> &dyn ProcessImagePart {
        self
    }
    fn key_file(&self) -> &dyn KeyFilePart {
        self
    }
    fn private_folder(&self) -> &dyn PrivateFolderPart {
        self
    }
    fn file_handle(&self) -> &dyn FileHandlePart {
        self
    }
    fn module_folder(&self) -> &dyn ModuleFolderPart {
        self
    }
    fn privilege(&self) -> &dyn PrivilegePart {
        self
    }
    fn boot_clock(&self) -> &dyn BootClockPart {
        self
    }
    fn link(&self) -> &dyn LinkPart {
        self
    }
    fn places(&self) -> &dyn PlacesPart {
        self
    }
    fn processes(&self) -> &dyn ProcessesPart {
        self
    }
    fn package_system(&self) -> &dyn PackageSystemPart {
        self
    }
    fn output_folder(&self) -> &dyn OutputFolderPart {
        self
    }
}
