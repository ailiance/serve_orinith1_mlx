pub(crate) use coder_skills::install_system_skills;
pub(crate) use coder_skills::system_cache_root_dir;

use coder_utils_absolute_path::AbsolutePathBuf;

pub(crate) fn uninstall_system_skills(coder_home: &AbsolutePathBuf) {
    let _ = std::fs::remove_dir_all(system_cache_root_dir(coder_home));
}
