use crate::error::VimError;
use crate::handle::change_op::*;
use crate::handle::display::*;
use crate::handle::mark_op::*;
use crate::handle::modes_op::*;
use crate::handle::move_op::*;
use crate::handle::partial_op::*;
use crate::handle::scroll_op::*;
use crate::handle::visual_op::*;
use crate::parser::{Completeness::*, ParseResult, ctrl, parse_normal, parse_visual};
use crate::{History, Mode, Motion, Scrolling, SyncRanges, VI, Vim};
use log::debug;
use rat_widget::event::{HandleEvent, TextOutcome, ct_event, event_flow};
use rat_widget::textarea::TextAreaState;
use ratatui_crossterm::crossterm::event::Event;
use std::mem;

mod change_op;
mod display;
mod mark_op;
mod modes_op;
mod motion_op;
mod move_op;
mod partial_op;
mod query;
mod scroll_op;
mod visual_op;

impl HandleEvent<Event, &mut VI, Result<TextOutcome, VimError>> for TextAreaState {
    fn handle(&mut self, event: &Event, vi: &mut VI) -> Result<TextOutcome, VimError> {
        if self.focus.gained() && matches!(event, ct_event!(keycode press Tab)) {
            return Ok(TextOutcome::Unchanged);
        }

        match vi.mode {
            Mode::Normal => handle_normal(self, event, vi),
            Mode::Insert => handle_insert(self, event, vi),
            Mode::Visual => handle_visual(self, event, vi),
        }
    }
}

fn handle_visual(
    state: &mut TextAreaState,
    event: &Event,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => {
            vi.mode = Mode::Normal;
            vi.cmd_str.clear();
            vi.visual.clear();
            // todo: more?
            sync_styles(state, vi);
            state.scroll_cursor_to_visible();
            Ok(TextOutcome::Changed)
        }

        ct_event!(key press c)
        | ct_event!(key press SHIFT-c)
        | ct_event!(key press CONTROL_ALT-c) => {
            vi.cmd_str.push(*c);
            eval_visual(state, vi)
        }
        ct_event!(keycode press Enter) => {
            vi.cmd_str.push('\n');
            eval_visual(state, vi)
        }
        ct_event!(keycode press Backspace) => {
            vi.cmd_str.pop();
            eval_visual(state, vi)
        }
        ct_event!(key press CONTROL-cc) => {
            vi.cmd_str.push(ctrl::ctrl(*cc));
            eval_visual(state, vi)
        }

        _ => Ok(TextOutcome::Continue),
    }
}

fn eval_visual(state: &mut TextAreaState, vi: &mut VI) -> Result<TextOutcome, VimError> {
    let (cmd, complete) = match parse_visual(&vi.cmd_str) {
        ParseResult::Unknown => {
            vi.cmd_str.clear();
            vi.cmd_unknown = true;
            return Ok(TextOutcome::Changed);
        }
        ParseResult::Incomplete => {
            vi.cmd_incomplete = true;
            return Ok(TextOutcome::Changed);
        }
        ParseResult::Parsed(vim, Completed) => {
            vi.cmd_unknown = false;
            vi.cmd_incomplete = false;
            vi.cmd_str.clear();
            (vim, Completed)
        }
        ParseResult::Parsed(vim, Preliminary) => (vim, Preliminary),
    };

    if complete == Completed {
        debug!("VIM V|> {:?} <- {:?}", cmd, vi.cmd_str);
        match execute_visual(&cmd, state, vi) {
            Ok(v) => {
                if is_visual_memo(&cmd) {
                    vi.last_cmd = cmd;
                }
                Ok(v)
            }
            Err(e) => Err(e),
        }
    } else {
        debug!("VIM |> preview {:?} <- {:?}", cmd, vi.cmd_str);
        execute_preliminary_visual(&cmd, state, vi)
    }
}

fn execute_visual(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let mut r = TextOutcome::Changed;

    match vim {
        Vim::NoOp => r = TextOutcome::Unchanged,

        Vim::Move(mul, m) => visual_move(*mul, m, state, vi)?,
        Vim::VisualSwapDiagonal => visual_swap_diagonal(state, vi),
        Vim::VisualSwapLead => visual_swap_lead(state, vi),
        Vim::Delete(_, _) => visual_delete(state, vi),
        Vim::Change(_, _) => visual_change(state, vi),
        Vim::Yank(_, _) => visual_yank(state, vi),
        Vim::CopyClipboard(_, _) => visual_copy_clipboard(state, vi),

        r => unimplemented!("{:?}", r),
    }

    sync_styles(state, vi);

    Ok(r)
}

fn execute_preliminary_visual(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let mut r = TextOutcome::Changed;

    match vim {
        Vim::NoOp => r = TextOutcome::Unchanged,

        Vim::Move(mul, Motion::SearchForward(s))
        | Vim::Change(mul, Motion::SearchForward(s))
        | Vim::Yank(mul, Motion::SearchForward(s))
        | Vim::CopyClipboard(mul, Motion::SearchForward(s))
        | Vim::Delete(mul, Motion::SearchForward(s)) => {
            search_fwd(*mul, s, true, state, vi)?;
            scroll_to_search_idx(state, vi);
        }
        Vim::Move(mul, Motion::SearchBack(s))
        | Vim::Change(mul, Motion::SearchBack(s))
        | Vim::Yank(mul, Motion::SearchBack(s))
        | Vim::CopyClipboard(mul, Motion::SearchBack(s))
        | Vim::Delete(mul, Motion::SearchBack(s)) => {
            search_back(*mul, s, true, state, vi)?;
            scroll_to_search_idx(state, vi);
        }

        r => unimplemented!("{:?}", r),
    }

    sync_styles(state, vi);

    Ok(r)
}

fn handle_insert(
    state: &mut TextAreaState,
    event: &Event,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => {
            end_insert(state, vi);

            vi.mode = Mode::Normal;
            vi.matches.sync = SyncRanges::FromTextArea;
            vi.finds.sync = SyncRanges::FromTextArea;
            // todo: more?
            sync_styles(state, vi);
            state.scroll_cursor_to_visible();

            Ok(TextOutcome::TextChanged)
        }

        ct_event!(key press c)
        | ct_event!(key press SHIFT-c)
        | ct_event!(key press CONTROL_ALT-c) => eval_insert(*c, state, vi),
        ct_event!(keycode press Tab) => eval_insert('\t', state, vi),
        ct_event!(keycode press Enter) => eval_insert('\n', state, vi),
        ct_event!(keycode press Backspace) => eval_insert(ctrl::BS, state, vi),
        ct_event!(keycode press Delete) => eval_insert(ctrl::DEL, state, vi),
        _ => Ok(TextOutcome::Continue),
    }
}

fn eval_insert(cc: char, state: &mut TextAreaState, vi: &mut VI) -> Result<TextOutcome, VimError> {
    insert_char(cc, state, vi);
    sync_styles(state, vi);
    Ok(TextOutcome::TextChanged)
}

fn handle_normal(
    state: &mut TextAreaState,
    event: &Event,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    match event {
        ct_event!(keycode press Esc) | ct_event!(key press CONTROL-'c') => event_flow!({
            vi.mode = Mode::Normal;
            vi.cmd_str.clear();
            vi.matches.clear();
            vi.finds.clear();
            // todo: more?
            sync_styles(state, vi);
            state.scroll_cursor_to_visible();
            TextOutcome::Changed
        }),

        ct_event!(key press c)
        | ct_event!(key press SHIFT-c)
        | ct_event!(key press CONTROL_ALT-c) => {
            vi.cmd_str.push(*c);
            eval_normal(state, vi)?;
        }
        ct_event!(keycode press Enter) => {
            vi.cmd_str.push('\n');
            eval_normal(state, vi)?;
        }
        ct_event!(keycode press Backspace) => {
            vi.cmd_str.pop();
            eval_normal(state, vi)?;
        }
        ct_event!(key press CONTROL-cc) => {
            vi.cmd_str.push(ctrl::ctrl(*cc));
            eval_normal(state, vi)?;
        }
        _ => event_flow!(TextOutcome::Continue),
    }

    Ok(TextOutcome::Continue)
}

fn eval_normal(state: &mut TextAreaState, vi: &mut VI) -> Result<TextOutcome, VimError> {
    let (cmd, complete) = match parse_normal(&vi.cmd_str) {
        ParseResult::Unknown => {
            vi.cmd_unknown = true;
            vi.cmd_str.clear();
            return Ok(TextOutcome::Changed);
        }
        ParseResult::Incomplete => {
            vi.cmd_incomplete = true;
            return Ok(TextOutcome::Changed);
        }
        ParseResult::Parsed(vim, Completed) => {
            vi.cmd_unknown = false;
            vi.cmd_incomplete = false;
            vi.cmd_str.clear();
            (vim, Completed)
        }
        ParseResult::Parsed(vim, Preliminary) => (vim, Preliminary),
    };

    if let Vim::Repeat(mut mul) = cmd {
        debug!("VIM |> {} * {:?} <- {:?}", mul, cmd, vi.cmd_str);
        let last_cmd = mem::take(&mut vi.last_cmd);
        let mut last_result = Ok(TextOutcome::Changed);
        loop {
            if mul == 0 {
                vi.last_cmd = last_cmd;
                break;
            }

            match execute_normal(&cmd, true, state, vi) {
                Ok(v) => last_result = Ok(v),
                Err(e) => {
                    vi.last_cmd = last_cmd;
                    last_result = Err(e);
                    break;
                }
            }

            mul -= 1;
        }

        last_result
    } else {
        if complete == Completed {
            debug!("VIM |> {:?} <- {:?}", cmd, vi.cmd_str);
            match execute_normal(&cmd, true, state, vi) {
                Ok(v) => {
                    if is_normal_memo(&cmd) {
                        vi.last_cmd = cmd;
                    }
                    Ok(v)
                }
                Err(e) => Err(e),
            }
        } else {
            debug!("VIM |> preview {:?} <- {:?}", cmd, vi.cmd_str);
            match execute_preliminary_normal(&cmd, state, vi) {
                Ok(v) => Ok(v),
                Err(e) => Err(e),
            }
        }
    }
}

fn execute_preliminary_normal(
    vim: &Vim,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let mut r = TextOutcome::Changed;

    match vim {
        Vim::NoOp => r = TextOutcome::Unchanged,
        Vim::Repeat(_) => unreachable!("repeat"),

        Vim::Move(mul, Motion::SearchForward(s))
        | Vim::Change(mul, Motion::SearchForward(s))
        | Vim::Yank(mul, Motion::SearchForward(s))
        | Vim::CopyClipboard(mul, Motion::SearchForward(s))
        | Vim::Delete(mul, Motion::SearchForward(s)) => {
            search_fwd(*mul, s, true, state, vi)?;
            scroll_to_search_idx(state, vi);
        }
        Vim::Move(mul, Motion::SearchBack(s))
        | Vim::Change(mul, Motion::SearchBack(s))
        | Vim::Yank(mul, Motion::SearchBack(s))
        | Vim::CopyClipboard(mul, Motion::SearchBack(s))
        | Vim::Delete(mul, Motion::SearchBack(s)) => {
            search_back(*mul, s, true, state, vi)?;
            scroll_to_search_idx(state, vi);
        }

        cmd => unimplemented!("{:?}", cmd),
    }

    sync_styles(state, vi);

    Ok(r)
}

fn execute_normal(
    vim: &Vim,
    repeat: bool,
    state: &mut TextAreaState,
    vi: &mut VI,
) -> Result<TextOutcome, VimError> {
    let mut r = TextOutcome::Changed;

    match vim {
        Vim::NoOp => r = TextOutcome::Unchanged,
        Vim::Repeat(_) => unreachable!("unkown repeat"),

        Vim::Move(mul, m) => move_cursor(*mul, m, state, vi)?,

        Vim::Scroll(mul, Scrolling::PageUp) => scroll_page_up(*mul, state, vi),
        Vim::Scroll(mul, Scrolling::PageDown) => scroll_page_down(*mul, state, vi),
        Vim::Scroll(mul, Scrolling::Up) => scroll_up(*mul, state),
        Vim::Scroll(mul, Scrolling::Down) => scroll_down(*mul, state),
        Vim::Scroll(_, Scrolling::MiddleOfScreen) => scroll_cursor_to_middle(state),
        Vim::Scroll(_, Scrolling::TopOfScreen) => scroll_cursor_to_top(state),
        Vim::Scroll(_, Scrolling::BottomOfScreen) => scroll_cursor_to_bottom(state),

        Vim::Mark(mark) => set_mark(*mark, state, vi),
        Vim::History(mul, History::NextJump) => jump_history(*mul as i32, state, vi),
        Vim::History(mul, History::PrevJump) => jump_history(-(*mul as i32), state, vi),
        Vim::History(mul, History::NextChange) => jump_change(*mul as i32, state, vi),
        Vim::History(mul, History::PrevChange) => jump_change(-(*mul as i32), state, vi),

        Vim::Visual(block) => begin_visual(*block, state, vi),
        Vim::VisualSwapLead => unreachable!("visual_swap_lead"),
        Vim::VisualSwapDiagonal => unreachable!("visual_swap_diagonal"),
        Vim::Undo(mul) => {
            undo(*mul, state, vi);
            r = TextOutcome::TextChanged;
        }
        Vim::Redo(mul) => {
            redo(*mul, state, vi);
            r = TextOutcome::TextChanged;
        }
        Vim::JoinLines(mul) => {
            join_line(*mul, state, vi);
            r = TextOutcome::TextChanged;
        }
        Vim::Insert(mul) => {
            if repeat {
                insert_str(*mul, state, vi);
                r = TextOutcome::TextChanged;
            } else {
                begin_insert(state, vi);
            }
        }
        Vim::Append(mul) => {
            if repeat {
                append_str(*mul, state, vi);
                r = TextOutcome::TextChanged;
            } else {
                begin_append(state, vi);
            }
        }
        Vim::AppendLine(mul) => {
            if repeat {
                append_line_str(*mul, state, vi);
                r = TextOutcome::TextChanged;
            } else {
                begin_append_line(state, vi);
                r = TextOutcome::TextChanged;
            }
        }
        Vim::PrependLine(mul) => {
            if repeat {
                prepend_line_str(*mul, state, vi);
                r = TextOutcome::TextChanged;
            } else {
                begin_prepend_line(state, vi);
                r = TextOutcome::TextChanged;
            }
        }
        Vim::Change(mul, m) => {
            if repeat {
                change_text_str(*mul, m, state, vi)?;
                insert_str(1, state, vi);
                r = TextOutcome::TextChanged;
            } else {
                begin_change_text(*mul, m, state, vi)?;
                r = TextOutcome::TextChanged;
            }
        }
        Vim::Yank(mul, m) => yank_text(*mul, m, state, vi)?,
        Vim::CopyClipboard(mul, m) => copy_clipboard_text(*mul, m, state, vi)?,
        Vim::Paste(mul, cur) => paste_text(*mul, *cur, state, vi),
        Vim::PasteClipboard(mul, cur) => paste_clipboard_text(*mul, *cur, state, vi),
        Vim::Delete(mul, m) => {
            delete_text(*mul, m, state, vi)?;
            r = TextOutcome::TextChanged;
        }
        Vim::Replace(mul, c) => {
            replace_text(*mul, *c, state, vi)?;
            r = TextOutcome::TextChanged;
        }
        Vim::Dedent(_mul) => {
            todo!()
        }
        Vim::Indent(_mul) => {
            todo!()
        }
    }

    sync_styles(state, vi);

    Ok(r)
}

fn is_visual_memo(vim: &Vim) -> bool {
    match vim {
        Vim::Change(_, Motion::Visual) => true,
        _ => false,
    }
}

fn is_normal_memo(vim: &Vim) -> bool {
    match vim {
        Vim::NoOp => false,

        Vim::Append(..) => true,
        Vim::AppendLine(..) => true,
        Vim::Change(..) => true,
        Vim::CopyClipboard(..) => false,
        Vim::Dedent(..) => true,
        Vim::Delete(..) => true,
        Vim::History(..) => false,
        Vim::Indent(..) => true,
        Vim::Insert(..) => true,
        Vim::JoinLines(..) => true,
        Vim::Mark(..) => false,
        Vim::Move(..) => false,
        Vim::Paste(..) => true,
        Vim::PasteClipboard(..) => true,
        Vim::PrependLine(..) => true,
        Vim::Redo(..) => false,
        Vim::Repeat(..) => false,
        Vim::Replace(..) => true,
        Vim::Scroll(..) => false,
        Vim::Undo(..) => false,
        Vim::Visual(..) => false,
        Vim::VisualSwapDiagonal => false,
        Vim::VisualSwapLead => false,
        Vim::Yank(..) => false,
    }
}
