use crate::TextPosition;
use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::query::*;
use crate::handle::visual_op::*;
use crate::{Mark, Mode, Motion, SyncRanges, VI, Vim};
use rat_widget::textarea::TextAreaState;
use std::mem;

pub fn begin_visual(block: bool, state: &mut TextAreaState, vi: &mut VI) {
    vi.mode = Mode::Visual;
    vi.visual.block = block;
    vi.visual.anchor = state.cursor();
    vi.visual.lead = state.cursor();
    vi.visual.sync = SyncRanges::ToTextArea;
}

pub fn begin_prepend_line(state: &mut TextAreaState, vi: &mut VI) {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();

    q_set_mark(Mark::ChangeStart, state.cursor(), vi);

    let c = state.cursor();
    state.set_cursor(TextPosition::new(0, c.y), false);
    state.insert_newline();
    state.set_cursor(TextPosition::new(0, c.y), false);
}

/// Begin a text append on a new line in insert mode.
pub fn begin_append_line(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();

    q_set_mark(Mark::ChangeStart, state.cursor(), vi);

    let c = state.cursor();
    let width = state.line_width(c.y);
    let mut r = state.set_cursor(TextPosition::new(width, c.y), false);
    r |= state.insert_newline();
    r
}

/// Begin a text append in insert mode.
pub fn begin_append(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();

    q_set_mark(Mark::ChangeStart, state.cursor(), vi);

    state.move_right(1, false)
}

/// Begin a text change in insert mode.
pub fn begin_change_text(
    mul: u32,
    motion: &Motion,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<bool, VimError> {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();

    q_set_mark(Mark::ChangeStart, state.cursor(), vi);

    change_text_str(mul, motion, state, vi)
}

/// Start insert mode.
pub fn begin_insert(state: &mut TextAreaState, vi: &mut VI) -> bool {
    vi.mode = Mode::Insert;
    vi.repeat_insert_text.clear();

    q_set_mark(Mark::ChangeStart, state.cursor(), vi);

    false
}

/// End insert mode.
pub fn end_insert(state: &mut TextAreaState, vi: &mut VI) -> Result<bool, VimError> {
    let mut last_cmd = mem::take(&mut vi.repeat_cmd);
    let r = match &last_cmd {
        Vim::Insert(mul) => insert_str(mul.saturating_sub(1), state, vi),
        Vim::Change(_, Motion::Visual) => {
            let r = end_visual_change(state, vi)?;
            // don't allow repeat
            last_cmd = Vim::NoOp;
            r
        }
        Vim::Change(_, _) => false,
        Vim::Append(mul) => append_str(mul.saturating_sub(1), state, vi),
        Vim::AppendLine(mul) => append_line_str(mul.saturating_sub(1), state, vi),
        Vim::PrependLine(mul) => prepend_line_str(mul.saturating_sub(1), state, vi),
        _ => return Err(VimError::InvalidCommand),
    };

    q_set_mark(Mark::Insert, state.cursor(), vi);
    q_set_mark(Mark::ChangeEnd, state.cursor(), vi);

    vi.repeat_cmd = last_cmd;

    Ok(r)
}
