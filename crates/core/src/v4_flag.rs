//! The flag "möglicherweise V4" (SEC-06, `okf/architecture/zones.md`).
//!
//! Software cannot classify content reliably, so any user can flag an
//! artifact as possibly V4. From that moment it is hidden for everyone but
//! the review role, which deletes it or lowers its class. Every step yields
//! an [`AuditEvent`]; the caller stores it with the time from the
//! framework's clock, so this module needs no clock.

use crate::class::{InformationClass, Zone};

/// The account that acts.
pub type ActorId = u64;

/// The review state of one artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FlagState {
    /// Not flagged: normal visibility rules apply.
    #[default]
    Clear,
    /// Flagged as possibly V4 by `by`: hidden for all but the review role.
    Flagged {
        /// Who flagged it.
        by: ActorId,
    },
    /// Deleted by the review role: hidden for everyone.
    Deleted,
}

/// Who looks at an artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Viewer {
    /// The account.
    pub id: ActorId,
    /// Whether the account holds the review role for V4 flags.
    pub is_reviewer: bool,
}

/// What happened, for the audit log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AuditEvent {
    /// `by` flagged the artifact as possibly V4.
    Flagged {
        /// Who flagged it.
        by: ActorId,
    },
    /// The reviewer `by` deleted the flagged artifact.
    Deleted {
        /// The reviewer.
        by: ActorId,
    },
    /// The reviewer `by` lowered the artifact to class `to`.
    Lowered {
        /// The reviewer.
        by: ActorId,
        /// The class the artifact has now.
        to: InformationClass,
    },
}

/// Why a step is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FlagError {
    /// The artifact is already flagged or deleted.
    #[error("the artifact is already flagged or deleted")]
    NotClear,
    /// Only a flagged artifact can be reviewed.
    #[error("the artifact is not flagged")]
    NotFlagged,
    /// The account does not hold the review role.
    #[error("only the review role can decide on a V4 flag")]
    NotReviewer,
    /// The target class may not live in this zone.
    #[error("class {0} is not admitted in this zone")]
    ClassRefused(InformationClass),
}

impl FlagState {
    /// Whether `viewer` may see the artifact, as far as the flag decides.
    /// Other rules (class, rights) still apply on top.
    #[must_use]
    pub const fn visible_to(self, viewer: Viewer) -> bool {
        match self {
            Self::Clear => true,
            Self::Flagged { .. } => viewer.is_reviewer,
            Self::Deleted => false,
        }
    }

    /// Any user flags the artifact as possibly V4; it is hidden at once.
    ///
    /// # Errors
    ///
    /// [`FlagError::NotClear`] if it is already flagged or deleted.
    pub const fn flag(self, by: ActorId) -> Result<(Self, AuditEvent), FlagError> {
        match self {
            Self::Clear => Ok((Self::Flagged { by }, AuditEvent::Flagged { by })),
            Self::Flagged { .. } | Self::Deleted => Err(FlagError::NotClear),
        }
    }

    /// The review role deletes the flagged artifact.
    ///
    /// # Errors
    ///
    /// [`FlagError::NotReviewer`] or [`FlagError::NotFlagged`].
    pub const fn delete(self, reviewer: Viewer) -> Result<(Self, AuditEvent), FlagError> {
        match Self::review(self, reviewer) {
            Ok(()) => Ok((Self::Deleted, AuditEvent::Deleted { by: reviewer.id })),
            Err(error) => Err(error),
        }
    }

    /// The review role lowers the flagged artifact to `to` in `zone`; it
    /// becomes visible again under the rules of that class.
    ///
    /// # Errors
    ///
    /// [`FlagError::NotReviewer`], [`FlagError::NotFlagged`], or
    /// [`FlagError::ClassRefused`] if `zone` does not admit `to` (V4
    /// never, V3 only in zone V3).
    pub const fn lower(
        self,
        reviewer: Viewer,
        to: InformationClass,
        zone: Zone,
    ) -> Result<(Self, AuditEvent), FlagError> {
        if let Err(error) = Self::review(self, reviewer) {
            return Err(error);
        }
        if !zone.admits(to) {
            return Err(FlagError::ClassRefused(to));
        }
        Ok((Self::Clear, AuditEvent::Lowered { by: reviewer.id, to }))
    }

    const fn review(self, reviewer: Viewer) -> Result<(), FlagError> {
        if !reviewer.is_reviewer {
            return Err(FlagError::NotReviewer);
        }
        match self {
            Self::Flagged { .. } => Ok(()),
            Self::Clear | Self::Deleted => Err(FlagError::NotFlagged),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AuditEvent, FlagError, FlagState, Viewer};
    use crate::class::{InformationClass, Zone};

    const USER: Viewer = Viewer {
        id: 7,
        is_reviewer: false,
    };
    const OTHER: Viewer = Viewer {
        id: 8,
        is_reviewer: false,
    };
    const REVIEWER: Viewer = Viewer {
        id: 9,
        is_reviewer: true,
    };

    #[test]
    fn a_clear_artifact_is_visible_to_everyone() {
        assert_eq!(FlagState::default(), FlagState::Clear);
        assert!(FlagState::Clear.visible_to(USER) && FlagState::Clear.visible_to(REVIEWER));
    }

    #[test]
    fn any_user_flags_and_the_artifact_is_hidden_at_once_but_for_the_reviewer() {
        let (state, event) = FlagState::Clear.flag(USER.id).expect("a clear artifact can be flagged");
        assert_eq!(state, FlagState::Flagged { by: 7 });
        assert_eq!(event, AuditEvent::Flagged { by: 7 });
        assert!(!state.visible_to(USER), "hidden even for the user who flagged it");
        assert!(!state.visible_to(OTHER));
        assert!(state.visible_to(REVIEWER));
    }

    #[test]
    fn a_flagged_or_deleted_artifact_cannot_be_flagged_again() {
        assert_eq!(FlagState::Flagged { by: 7 }.flag(8), Err(FlagError::NotClear));
        assert_eq!(FlagState::Deleted.flag(8), Err(FlagError::NotClear));
    }

    #[test]
    fn only_the_reviewer_deletes_and_the_artifact_is_gone_for_everyone() {
        let flagged = FlagState::Flagged { by: 7 };
        assert_eq!(flagged.delete(OTHER), Err(FlagError::NotReviewer));
        let (state, event) = flagged.delete(REVIEWER).expect("the reviewer deletes");
        assert_eq!((state, event), (FlagState::Deleted, AuditEvent::Deleted { by: 9 }));
        assert!(!state.visible_to(REVIEWER) && !state.visible_to(USER));
    }

    #[test]
    fn only_the_reviewer_lowers_and_the_artifact_is_visible_again() {
        let flagged = FlagState::Flagged { by: 7 };
        assert_eq!(
            flagged.lower(USER, InformationClass::V2, Zone::Normal),
            Err(FlagError::NotReviewer)
        );
        let (state, event) = flagged
            .lower(REVIEWER, InformationClass::V2, Zone::Normal)
            .expect("the reviewer lowers");
        assert_eq!(state, FlagState::Clear);
        assert_eq!(
            event,
            AuditEvent::Lowered {
                by: 9,
                to: InformationClass::V2
            }
        );
        assert!(state.visible_to(USER));
    }

    #[test]
    fn lowering_respects_the_zone() {
        let flagged = FlagState::Flagged { by: 7 };
        assert_eq!(
            flagged.lower(REVIEWER, InformationClass::V4, Zone::V3),
            Err(FlagError::ClassRefused(InformationClass::V4))
        );
        assert_eq!(
            flagged.lower(REVIEWER, InformationClass::V3, Zone::Normal),
            Err(FlagError::ClassRefused(InformationClass::V3))
        );
        assert!(flagged.lower(REVIEWER, InformationClass::V3, Zone::V3).is_ok());
    }

    #[test]
    fn only_a_flagged_artifact_is_reviewed() {
        for state in [FlagState::Clear, FlagState::Deleted] {
            assert_eq!(state.delete(REVIEWER), Err(FlagError::NotFlagged));
            assert_eq!(
                state.lower(REVIEWER, InformationClass::V2, Zone::Normal),
                Err(FlagError::NotFlagged)
            );
        }
    }
}
