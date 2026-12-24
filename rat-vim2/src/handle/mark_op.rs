use crate::handle::query::*;
use crate::{Mark, VI};
use rat_widget::textarea::TextAreaState;

pub fn set_mark(mark: Mark, state: &mut TextAreaState, vi: &mut VI) {
    q_set_mark(mark, state.cursor(), vi);
}
