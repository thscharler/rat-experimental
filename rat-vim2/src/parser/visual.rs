use crate::parser::ParseResult;
use crate::parser::common::{parse_motion_or_textobject, parse_multiplier};
use crate::parser::core::{ParseVim, ch_next, parse_continue, parse_incomplete};
use crate::{Motion, VI, Vim, token};

#[inline]
pub fn parse_visual(mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    let Some((tok, _)) = ch_next(cmd) else {
        return parse_incomplete();
    };
    if tok == '0' {
        return Vim::Move(1, Motion::StartOfLine).completed();
    }

    let (mul, rest) = parse_multiplier(cmd, vi);
    cmd = rest;

    match parse_motion_or_textobject(mul, cmd, vi) {
        ParseResult::Break(Vim::Move(mul, motion), c) => {
            return Vim::Move(mul, motion).completed_with(c);
        }
        ParseResult::Break(..) => return parse_continue(),
        ParseResult::Incomplete => return parse_incomplete(),
        ParseResult::Continue => {}
    }

    match token!(cmd) {
        'o' => Vim::VisualSwapLead.completed(),
        'O' => Vim::VisualSwapDiagonal.completed(),
        'd' => Vim::Delete(1, Motion::Visual).completed(),
        'c' => Vim::Change(1, Motion::Visual).completed(),
        'y' => Vim::Yank(1, Motion::Visual).completed(),
        '"' => {
            token!(cmd, '*');
            token!(cmd, 'y');
            parse_continue()
        }
        _ => parse_continue(),
    }
}
