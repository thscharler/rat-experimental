//!
//! vim-cmd parser.
//!

use crate::parser::common::{parse_motion, parse_motion_or_textobject, parse_multiplier};
use crate::parser::core::{ParseVim, unknown};
use crate::parser::{ParseResult, ctrl};
use crate::{BlockCursor, Mark, Motion, Scrolling, Vim, expect_token, flow, peek_token, token};

pub fn parse_normal(mut cmd: &str) -> ParseResult<Vim> {
    let tok = peek_token!(cmd);
    if tok == '0' {
        return Vim::Move(1, Motion::StartOfLine).complete();
    }

    let (mul, rest) = parse_multiplier(cmd);
    cmd = rest;

    parse_mark(cmd)
        .or_else(|| parse_visual(cmd))
        .or_else(|| parse_motion(mul, cmd))
        .or_else(|| parse_scroll(mul, cmd))
        .or_else(|| parse_replace(mul, cmd))
        .or_else(|| parse_change(mul, cmd))
        .or_else(|| parse_delete(mul, cmd))
        .or_else(|| parse_yank(mul, cmd))
        .or_else(|| parse_clipboard(mul, cmd))
        .or_else(|| parse_other_edits(mul, cmd))
}

fn parse_other_edits(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'p' => Vim::Paste(mul.unwrap_or(1), BlockCursor::AfterChar).complete(),
        'P' => Vim::Paste(mul.unwrap_or(1), BlockCursor::BeforeChar).complete(),
        'D' => Vim::Delete(mul.unwrap_or(1), Motion::EndOfLine).complete(),
        'C' => Vim::Change(mul.unwrap_or(1), Motion::EndOfLine).complete(),
        's' => Vim::Change(mul.unwrap_or(1), Motion::Right).complete(),
        'S' => Vim::Change(mul.unwrap_or(1), Motion::EndOfLine).complete(),
        'i' => Vim::Insert(mul.unwrap_or(1)).complete(),
        'a' => Vim::Append(mul.unwrap_or(1)).complete(),
        'o' => Vim::AppendLine(mul.unwrap_or(1)).complete(),
        'O' => Vim::PrependLine(mul.unwrap_or(1)).complete(),
        'x' => Vim::Delete(mul.unwrap_or(1), Motion::Right).complete(),
        'X' => Vim::Delete(mul.unwrap_or(1), Motion::Left).complete(),
        'J' => Vim::JoinLines(mul.unwrap_or(1)).complete(),
        'u' => Vim::Undo(mul.unwrap_or(1)).complete(),
        ctrl::R => Vim::Redo(mul.unwrap_or(1)).complete(),
        '<' => Vim::Dedent(mul.unwrap_or(1)).complete(),
        '>' => Vim::Indent(mul.unwrap_or(1)).complete(),
        '.' => Vim::Repeat(mul.unwrap_or(1)).complete(),
        _ => unknown(),
    }
}

fn parse_clipboard(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    expect_token!('"', cmd);

    match token!(cmd) {
        '*' => match token!(cmd) {
            'y' => {
                let (mul2, rest) = parse_multiplier(cmd);
                cmd = rest;

                flow!(match parse_motion_or_textobject(mul2, cmd) {
                    ParseResult::Parsed(Vim::Move(mul2, motion), c) => {
                        let mul = mul.unwrap_or(1);
                        Vim::CopyClipboard(mul * mul2, motion).parsed(c)
                    }
                    ParseResult::Parsed(..) => unknown(),
                    r => r,
                });

                expect_token!('y', cmd);

                Vim::CopyClipboard(mul.unwrap_or(1), Motion::FullLine).complete()
            }
            'p' => Vim::PasteClipboard(mul.unwrap_or(1), BlockCursor::AfterChar).complete(),
            'P' => Vim::PasteClipboard(mul.unwrap_or(1), BlockCursor::BeforeChar).complete(),
            _ => unknown(),
        },
        // todo: other registers
        _ => unknown(),
    }
}

fn parse_yank(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    expect_token!('y', cmd);

    let (mul2, rest) = parse_multiplier(cmd);
    cmd = rest;

    flow!(match parse_motion_or_textobject(mul2, cmd) {
        ParseResult::Parsed(Vim::Move(mul2, motion), c) => {
            let mul = mul.unwrap_or(1);
            Vim::Yank(mul * mul2, motion).parsed(c)
        }
        ParseResult::Parsed(..) => unknown(),
        r => r,
    });

    expect_token!('y', cmd);

    Vim::Yank(mul.unwrap_or(1), Motion::FullLine).complete()
}

fn parse_replace(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    expect_token!('r', cmd);

    let tok = token!(cmd);
    Vim::Replace(mul.unwrap_or(1), tok).complete()
}

fn parse_change(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    expect_token!('c', cmd);

    let (mul2, rest) = parse_multiplier(cmd);
    cmd = rest;

    flow!(match parse_motion_or_textobject(mul2, cmd) {
        ParseResult::Parsed(v, c) => match v {
            Vim::Move(mul2, motion) => {
                let mul = mul.unwrap_or(1);
                Vim::Change(mul * mul2, motion).parsed(c)
            }
            _ => unknown(),
        },
        r => r,
    });

    expect_token!('c', cmd);

    Vim::Change(mul.unwrap_or(1), Motion::FullLine).complete()
}

fn parse_delete(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    expect_token!('d', cmd);

    let (mul2, rest) = parse_multiplier(cmd);
    cmd = rest;

    match parse_motion_or_textobject(mul2, cmd) {
        ParseResult::Parsed(v, c) => match v {
            Vim::Move(mul2, motion) => {
                let mul = mul.unwrap_or(1);
                Vim::Delete(mul * mul2, motion).parsed(c)
            }
            _ => unknown(),
        },
        r => r,
    }
}

fn parse_scroll(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'z' => match token!(cmd) {
            'z' => Vim::Scroll(1, Scrolling::MiddleOfScreen).complete(),
            't' => Vim::Scroll(1, Scrolling::TopOfScreen).complete(),
            'b' => Vim::Scroll(1, Scrolling::BottomOfScreen).complete(),
            _ => unknown(),
        },
        ctrl::Y => Vim::Scroll(mul.unwrap_or(1), Scrolling::Up).complete(),
        ctrl::E => Vim::Scroll(mul.unwrap_or(1), Scrolling::Down).complete(),
        ctrl::B => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageUp).complete(),
        ctrl::F => Vim::Scroll(mul.unwrap_or(1), Scrolling::PageDown).complete(),
        _ => unknown(),
    }
}

fn parse_visual(mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'v' => Vim::Visual(false).complete(),
        ctrl::V => Vim::Visual(true).complete(),
        _ => unknown(),
    }
}

fn parse_mark(mut cmd: &str) -> ParseResult<Vim> {
    expect_token!('m', cmd);

    match token!(cmd) {
        tok @ 'a'..'z' => Vim::Mark(Mark::Char(tok)).complete(),
        '\'' | '`' => Vim::Mark(Mark::Jump).complete(),
        '[' => Vim::Mark(Mark::ChangeStart).complete(),
        ']' => Vim::Mark(Mark::ChangeEnd).complete(),
        '<' => Vim::Mark(Mark::VisualAnchor).complete(),
        '>' => Vim::Mark(Mark::VisualLead).complete(),
        '^' => Vim::Mark(Mark::Insert).complete(),
        _ => unknown(),
    }
}
