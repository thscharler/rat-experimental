//!
//! vim-cmd parser.
//!

use crate::parser::common::{parse_motion, parse_motion_or_textobject, parse_multiplier};
use crate::parser::core::{ParseVim, ch_next, parse_continue, parse_incomplete};
use crate::parser::{ParseResult, ctrl};
use crate::{BlockCursor, Mark, Motion, Scrolling, VI, Vim, token};

#[inline]
pub fn parse_normal(mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    let Some((tok, _rest)) = ch_next(cmd) else {
        return parse_incomplete();
    };
    if tok == '0' {
        return Vim::Move(1, Motion::StartOfLine).completed();
    }

    let (mul, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    parse_mark(cmd)
        .or_else(|| parse_visual(cmd))
        .or_else(|| parse_motion(mul, cmd, vi))
        .or_else(|| parse_scroll(mul, cmd))
        .or_else(|| parse_replace(mul, cmd))
        .or_else(|| parse_change(mul, cmd, vi))
        .or_else(|| parse_delete(mul, cmd, vi))
        .or_else(|| parse_yank(mul, cmd, vi))
        .or_else(|| parse_clipboard(mul, cmd, vi))
        .or_else(|| parse_other_edits(mul, cmd))
}

#[inline]
fn parse_other_edits(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'p' => Vim::Paste(mul.unwrap_or(1), BlockCursor::AfterChar).completed(),
        'P' => Vim::Paste(mul.unwrap_or(1), BlockCursor::BeforeChar).completed(),
        'D' => Vim::Delete(mul.unwrap_or(1), Motion::EndOfLine).completed(),
        'C' => Vim::Change(mul.unwrap_or(1), Motion::EndOfLine).completed(),
        's' => Vim::Change(mul.unwrap_or(1), Motion::Right).completed(),
        'S' => Vim::Change(mul.unwrap_or(1), Motion::EndOfLine).completed(),
        'i' => Vim::Insert(mul.unwrap_or(1)).completed(),
        'a' => Vim::Append(mul.unwrap_or(1)).completed(),
        'o' => Vim::AppendLine(mul.unwrap_or(1)).completed(),
        'O' => Vim::PrependLine(mul.unwrap_or(1)).completed(),
        'x' => Vim::Delete(mul.unwrap_or(1), Motion::Right).completed(),
        'X' => Vim::Delete(mul.unwrap_or(1), Motion::Left).completed(),
        'J' => Vim::JoinLines(mul.unwrap_or(1)).completed(),
        'u' => Vim::Undo(mul.unwrap_or(1)).completed(),
        ctrl::R => Vim::Redo(mul.unwrap_or(1)).completed(),
        '<' => Vim::Dedent(mul.unwrap_or(1)).completed(),
        '>' => Vim::Indent(mul.unwrap_or(1)).completed(),
        '.' => Vim::Repeat(mul.unwrap_or(1)).completed(),
        _ => parse_continue(),
    }
}

#[inline]
fn parse_clipboard(mul: Option<u32>, mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    token!(cmd, '"');

    match token!(cmd) {
        '*' => match token!(cmd) {
            'y' => {
                let (mul2, rest) = parse_multiplier(cmd, vi);
                cmd = rest;

                match parse_motion_or_textobject(mul2, cmd, vi) {
                    ParseResult::Break(Vim::Move(mul2, motion), c) => {
                        return Vim::CopyClipboard(mul.unwrap_or(1) * mul2, motion)
                            .completed_with(c);
                    }
                    ParseResult::Break(..) => return parse_continue(),
                    ParseResult::Incomplete => return parse_incomplete(),
                    ParseResult::Continue => {}
                }

                token!(cmd, 'y');

                Vim::CopyClipboard(mul.unwrap_or(1), Motion::FullLine).completed()
            }
            'p' => Vim::PasteClipboard(mul.unwrap_or(1), BlockCursor::AfterChar).completed(),
            'P' => Vim::PasteClipboard(mul.unwrap_or(1), BlockCursor::BeforeChar).completed(),
            _ => parse_continue(),
        },
        // todo: other registers
        _ => parse_continue(),
    }
}

#[inline]
fn parse_yank(mul: Option<u32>, mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    token!(cmd, 'y');

    let (mul2, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul2, cmd, vi) {
        ParseResult::Break(Vim::Move(mul2, motion), c) => {
            return Vim::Yank(mul.unwrap_or(1) * mul2, motion).completed_with(c);
        }
        ParseResult::Break(..) => return parse_continue(),
        ParseResult::Incomplete => return parse_incomplete(),
        ParseResult::Continue => {}
    }

    token!(cmd, 'y');

    Vim::Yank(mul.unwrap_or(1), Motion::FullLine).completed()
}

#[inline]
fn parse_replace(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    token!(cmd, 'r');

    let tok = token!(cmd);
    Vim::Replace(mul.unwrap_or(1), tok).completed()
}

#[inline]
fn parse_change(mul: Option<u32>, mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    token!(cmd, 'c');

    let (mul2, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul2, cmd, vi) {
        ParseResult::Break(Vim::Move(mul2, motion), c) => {
            return Vim::Change(mul.unwrap_or(1) * mul2, motion).completed_with(c);
        }
        ParseResult::Break(..) => return parse_continue(),
        ParseResult::Incomplete => return parse_incomplete(),
        ParseResult::Continue => {}
    }

    token!(cmd, 'c');

    Vim::Change(mul.unwrap_or(1), Motion::FullLine).completed()
}

#[inline]
fn parse_delete(mul: Option<u32>, mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    token!(cmd, 'd');

    let (mul2, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul2, cmd, vi) {
        ParseResult::Break(Vim::Move(mul2, motion), c) => {
            return Vim::Delete(mul.unwrap_or(1) * mul2, motion).completed_with(c);
        }
        ParseResult::Break(..) => return parse_continue(),
        ParseResult::Incomplete => return parse_incomplete(),
        ParseResult::Continue => {}
    }

    parse_continue()
}

#[inline]
fn parse_scroll(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'z' => match token!(cmd) {
            'z' => Vim::Scroll(1, Scrolling::MiddleOfScreen).completed(),
            't' => Vim::Scroll(1, Scrolling::TopOfScreen).completed(),
            'b' => Vim::Scroll(1, Scrolling::BottomOfScreen).completed(),
            _ => parse_continue(),
        },
        ctrl::Y => Vim::Scroll(mul.unwrap_or(1), Scrolling::Up).completed(),
        ctrl::E => Vim::Scroll(mul.unwrap_or(1), Scrolling::Down).completed(),
        ctrl::B => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageUp).completed(),
        ctrl::F => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageDown).completed(),
        _ => parse_continue(),
    }
}

#[inline]
fn parse_visual(mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'v' => Vim::Visual(false).completed(),
        ctrl::V => Vim::Visual(true).completed(),
        _ => parse_continue(),
    }
}

#[inline]
fn parse_mark(mut cmd: &str) -> ParseResult<Vim> {
    token!(cmd, 'm');

    match token!(cmd) {
        tok @ 'a'..'z' => Vim::Mark(Mark::Char(tok)).completed(),
        '\'' | '`' => Vim::Mark(Mark::Jump).completed(),
        '[' => Vim::Mark(Mark::ChangeStart).completed(),
        ']' => Vim::Mark(Mark::ChangeEnd).completed(),
        '<' => Vim::Mark(Mark::VisualAnchor).completed(),
        '>' => Vim::Mark(Mark::VisualLead).completed(),
        '^' => Vim::Mark(Mark::Insert).completed(),
        _ => parse_continue(),
    }
}
