use super::*;

pub(super) fn environment_selection_error_message(err: CoderErr) -> String {
    match err {
        CoderErr::InvalidRequest(message) => message,
        err => err.to_string(),
    }
}
