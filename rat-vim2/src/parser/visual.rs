use crate::parser::ParseResult;
use crate::parser::common::{parse_motion_or_textobject, parse_multiplier};
use crate::parser::core::{ParseVim, incomplete, unknown};
use crate::{Motion, Vim, expect_token, peek_token, token};

pub fn parse_visual(mut cmd: &str) -> ParseResult<Vim> {
    match peek_token!(cmd) {
        '0' => return Vim::Move(1, Motion::StartOfLine).complete(),
        _ => {}
    }

    let (mul, rest) = parse_multiplier(cmd);
    cmd = rest;

    match parse_motion_or_textobject(mul, cmd) {
        ParseResult::Parsed(Vim::Move(mul, motion), c) => return Vim::Move(mul, motion).parsed(c),
        ParseResult::Parsed(..) => return unknown(),
        ParseResult::Incomplete => return incomplete(),
        ParseResult::Unknown => {}
    }

    match token!(cmd) {
        'o' => Vim::VisualSwapLead.complete(),
        'O' => Vim::VisualSwapDiagonal.complete(),
        'd' => Vim::Delete(1, Motion::Visual).complete(),
        'c' => Vim::Change(1, Motion::Visual).complete(),
        'y' => Vim::Yank(1, Motion::Visual).complete(),
        '"' => {
            expect_token!('*', cmd);
            expect_token!('y', cmd);
            unknown()
        }
        _ => unknown(),
    }
}
