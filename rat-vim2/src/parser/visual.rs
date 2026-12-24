use crate::parser::ParseResult;
use crate::parser::common::{parse_motion_or_textobject, parse_multiplier};
use crate::parser::core::{ParseVim, ch_next, incomplete, unknown};
use crate::{Motion, VI, Vim, expect_token, token};

#[inline]
pub fn parse_visual(mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    let Some((tok, _)) = ch_next(cmd) else {
        return incomplete();
    };
    if tok == '0' {
        return Vim::Move(1, Motion::StartOfLine).complete();
    }

    let (mul, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul, cmd, vi) {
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
