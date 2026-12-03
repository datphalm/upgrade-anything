//! Files a package manager writes during install (Yarn's `.yarn/cache`, `unplugged`, install
//! state), which the test-file snapshot must skip.

use std::path::Path;

pub(crate) fn yarn_install_artifact(path: &Path) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == ".yarn")
        && matches!(
            path.file_name().and_then(|name| name.to_str()),
            Some("cache" | "unplugged" | "install-state.gz" | "build-state.yml")
        )
}
