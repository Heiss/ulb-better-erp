//! Information classes of the bundle's models (#6).

use ulb_core::{Classified, InformationClass};

use super::models::GitLabGroupLink;

/// Which unit works in which GitLab group: the organisation chart and
/// GitLab's group names, intranet [D].
impl Classified for GitLabGroupLink {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_intranet() {
        assert_eq!(GitLabGroupLink::CLASS, InformationClass::V2);
    }
}
