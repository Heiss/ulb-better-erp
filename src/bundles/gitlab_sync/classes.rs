//! Information classes of the bundle's models (#6).

use ulb_core::{Classified, InformationClass};

use super::models::{GitLabGroupLink, GitLabPullCursor, WorkItem};

/// Which unit works in which GitLab group: the organisation chart and
/// GitLab's group names, intranet [D].
impl Classified for GitLabGroupLink {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Titles and states of the teams' work, as GitLab shows them to the
/// department: intranet [D] (V3 work stays in zone V3's own GitLab).
impl Classified for WorkItem {
    const CLASS: InformationClass = InformationClass::V2;
}

/// A time stamp of GitLab: intranet like the work items it points into.
impl Classified for GitLabPullCursor {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_intranet() {
        assert_eq!(GitLabGroupLink::CLASS, InformationClass::V2);
    }

    #[test]
    fn work_items_and_the_cursor_are_intranet() {
        assert_eq!(WorkItem::CLASS, InformationClass::V2);
        assert_eq!(GitLabPullCursor::CLASS, InformationClass::V2);
    }
}
