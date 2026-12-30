//! Why a write is refused.
//!
//! Pattern: Value object (a closed set of refusals with stable codes).

/// The reason a rule refused a write; the code is stable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// The state does not follow on from the current one (states go forward only).
    StateBackward,
    /// The state is later than the next one (a step was skipped).
    StateSkipped,
    /// The release is published or yanked: its fields are fixed.
    ReleaseFixed,
    /// The digest is not `sha256:` and 64 lowercase hex digits.
    DigestForm,
    /// A pin names neither a commit nor a version.
    PinTargetMissing,
    /// A pin names both a commit and a version.
    PinTargetBoth,
    /// A version is not a semantic version (MAJOR.MINOR.PATCH, optional pre-release and build parts).
    VersionForm,
    /// A commit id is not 40 or 64 lowercase hex digits.
    CommitForm,
    /// The crate already has a source repository.
    CrateSourceTaken,
    /// A pinned crate owner does not name its repository.
    OwnerNeedsRepository,
    /// The release asked for does not exist for this principal, or its state is not a state of the line.
    ReleaseMissing,
    /// The tag gate refused to publish the release.
    GateClosed,
    /// A flag is none of `true`, `1`, `false`, `0`.
    FlagForm,
    /// A tag is not `vX.Y.Z` or `<crate>-vX.Y.Z`, or it names another version than the release.
    TagForm,
}

impl Refusal {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::StateBackward => "release-state-backward",
            Self::StateSkipped => "release-state-skipped",
            Self::VersionForm => "version-form",
            Self::ReleaseFixed => "release-fixed",
            Self::DigestForm => "digest-form",
            Self::PinTargetMissing => "pin-target-missing",
            Self::PinTargetBoth => "pin-target-both",
            Self::CommitForm => "commit-form",
            Self::CrateSourceTaken => "crate-source-taken",
            Self::OwnerNeedsRepository => "owner-needs-repository",
            Self::ReleaseMissing => "release-missing",
            Self::GateClosed => "release-gate-closed",
            Self::FlagForm => "flag-form",
            Self::TagForm => "tag-form",
        }
    }
}
