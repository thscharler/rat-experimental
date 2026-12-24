use crate::parser::core::{ParseVim, ch_next, unknown};
use crate::parser::{ParseResult, ctrl};
use crate::{History, Mark, Motion, TxtObj, VI, Vim, token, token_or_break};

#[inline]
pub(super) fn parse_multiplier<'a>(mut cmd: &'a str, vi: &mut VI) -> (Option<u32>, &'a str) {
    let mut mul = vi.pop_tmp();
    loop {
        let Some((tok, rest)) = ch_next(cmd) else {
            break;
        };
        if tok.is_ascii_digit() {
            cmd = rest;
            mul.push(tok);
        } else {
            break;
        }
    }

    let mul_u32 = mul.parse::<u32>().ok();

    vi.push_tmp(mul);

    (mul_u32, cmd)
}

#[inline]
pub(super) fn parse_motion_or_textobject(
    mul: Option<u32>,
    cmd: &str,
    vi: &mut VI,
) -> ParseResult<Vim> {
    parse_motion(mul, cmd, vi) //
        .or_else(|| parse_object(mul, cmd))
}

#[inline]
pub(super) fn parse_object(mul: Option<u32>, mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'a' => parse_exact_object(mul, TxtObj::A, cmd),
        'i' => parse_exact_object(mul, TxtObj::I, cmd),
        _ => unknown(),
    }
}

#[inline]
pub(super) fn parse_motion(mul: Option<u32>, mut cmd: &str, vi: &mut VI) -> ParseResult<Vim> {
    match token!(cmd) {
        'h' => Vim::Move(mul.unwrap_or(1), Motion::Left).complete(),
        'l' => Vim::Move(mul.unwrap_or(1), Motion::Right).complete(),
        '-' | 'k' => Vim::Move(mul.unwrap_or(1), Motion::Up).complete(),
        '+' | 'j' | '\n' => Vim::Move(mul.unwrap_or(1), Motion::Down).complete(),
        '_' => Vim::Move(mul.unwrap_or(1).saturating_sub(1), Motion::Down).complete(),
        ctrl::U => Vim::Move(mul.unwrap_or(0), Motion::HalfPageUp).complete(),
        ctrl::D => Vim::Move(mul.unwrap_or(0), Motion::HalfPageDown).complete(),
        'H' => Vim::Move(mul.unwrap_or(0), Motion::ToTopOfScreen).complete(),
        'M' => Vim::Move(mul.unwrap_or(0), Motion::ToMiddleOfScreen).complete(),
        'L' => Vim::Move(mul.unwrap_or(0), Motion::ToBottomOfScreen).complete(),
        '|' => Vim::Move(mul.unwrap_or(0), Motion::ToCol).complete(),
        'w' => Vim::Move(mul.unwrap_or(1), Motion::NextWordStart).complete(),
        'b' => Vim::Move(mul.unwrap_or(1), Motion::PrevWORDStart).complete(),
        'e' => Vim::Move(mul.unwrap_or(1), Motion::NextWORDEnd).complete(),
        'G' => {
            if let Some(mul) = mul {
                Vim::Move(mul, Motion::ToLine).complete()
            } else {
                Vim::Move(1, Motion::EndOfFile).complete()
            }
        }
        '^' => Vim::Move(1, Motion::StartOfLineText).complete(),
        '$' => Vim::Move(mul.unwrap_or(1), Motion::EndOfLine).complete(),
        '%' => {
            if let Some(mul) = mul {
                Vim::Move(mul, Motion::ToLinePercent).complete()
            } else {
                Vim::Move(1, Motion::ToMatchingBrace).complete()
            }
        }

        'f' => {
            let tok = token!(cmd);
            Vim::Move(mul.unwrap_or(1), Motion::FindForward(tok)).complete()
        }
        'F' => {
            let tok = token!(cmd);
            Vim::Move(mul.unwrap_or(1), Motion::FindBack(tok)).complete()
        }
        't' => {
            let tok = token!(cmd);
            Vim::Move(mul.unwrap_or(1), Motion::FindTillForward(tok)).complete()
        }
        'T' => {
            let tok = token!(cmd);
            Vim::Move(mul.unwrap_or(1), Motion::FindTillBack(tok)).complete()
        }
        ';' => Vim::Move(mul.unwrap_or(1), Motion::FindRepeatNext).complete(),
        ',' => Vim::Move(mul.unwrap_or(1), Motion::FindRepeatPrev).complete(),
        '*' => Vim::Move(mul.unwrap_or(1), Motion::SearchWordForward).complete(),
        '#' => Vim::Move(mul.unwrap_or(1), Motion::SearchWordBackward).complete(),
        'n' => Vim::Move(mul.unwrap_or(1), Motion::SearchRepeatNext).complete(),
        'N' => Vim::Move(mul.unwrap_or(1), Motion::SearchRepeatPrev).complete(),

        '\'' => match token!(cmd) {
            tok @ 'a'..='z' => Vim::Move(1, Motion::ToMark(Mark::Char(tok), true)).complete(),
            '\'' | '`' => Vim::Move(1, Motion::ToMark(Mark::Jump, true)).complete(),
            '[' => Vim::Move(1, Motion::ToMark(Mark::ChangeStart, true)).complete(),
            ']' => Vim::Move(1, Motion::ToMark(Mark::ChangeEnd, true)).complete(),
            '<' => Vim::Move(1, Motion::ToMark(Mark::VisualAnchor, true)).complete(),
            '>' => Vim::Move(1, Motion::ToMark(Mark::VisualLead, true)).complete(),
            '^' => Vim::Move(1, Motion::ToMark(Mark::Insert, true)).complete(),
            _ => unknown(),
        },
        '`' => match token!(cmd) {
            tok @ 'a'..='z' => Vim::Move(1, Motion::ToMark(Mark::Char(tok), false)).complete(),
            '\'' | '`' => Vim::Move(1, Motion::ToMark(Mark::Jump, false)).complete(),
            '[' => Vim::Move(1, Motion::ToMark(Mark::ChangeStart, false)).complete(),
            ']' => Vim::Move(1, Motion::ToMark(Mark::ChangeEnd, false)).complete(),
            '<' => Vim::Move(1, Motion::ToMark(Mark::VisualAnchor, false)).complete(),
            '>' => Vim::Move(1, Motion::ToMark(Mark::VisualLead, false)).complete(),
            '^' => Vim::Move(1, Motion::ToMark(Mark::Insert, false)).complete(),
            _ => unknown(),
        },
        ctrl::O => Vim::History(mul.unwrap_or(1), History::PrevJump).complete(),
        ctrl::I => Vim::History(mul.unwrap_or(1), History::NextJump).complete(),

        '/' => 'f: {
            let mut buf = vi.pop_tmp();
            loop {
                let tok = token_or_break!(cmd);
                if tok == '\n' {
                    break 'f Vim::Move(mul.unwrap_or(1), Motion::SearchForward(buf)).complete();
                } else {
                    buf.push(tok);
                }
            }
            Vim::Move(mul.unwrap_or(1), Motion::SearchForward(buf)).preliminary()
        }
        '?' => 'f: {
            let mut buf = vi.pop_tmp();
            loop {
                let tok = token_or_break!(cmd);
                if tok == '\n' {
                    break 'f Vim::Move(mul.unwrap_or(1), Motion::SearchBack(buf)).complete();
                } else {
                    buf.push(tok);
                }
            }
            Vim::Move(mul.unwrap_or(1), Motion::SearchBack(buf)).preliminary()
        }
        _ => unknown(),
    }
}

#[inline]
fn parse_exact_object(mul: Option<u32>, txo: TxtObj, mut cmd: &str) -> ParseResult<Vim> {
    match token!(cmd) {
        'w' => Vim::Move(mul.unwrap_or(1), Motion::Word(txo)).complete(),
        'W' => Vim::Move(mul.unwrap_or(1), Motion::WORD(txo)).complete(),
        's' => Vim::Move(mul.unwrap_or(1), Motion::Sentence(txo)).complete(),
        'p' => Vim::Move(mul.unwrap_or(1), Motion::Paragraph(txo)).complete(),
        't' => Vim::Move(mul.unwrap_or(1), Motion::Tagged(txo)).complete(),
        ']' | '[' => Vim::Move(mul.unwrap_or(1), Motion::Bracket(txo)).complete(),
        ')' | '(' | 'b' => Vim::Move(mul.unwrap_or(1), Motion::Parenthesis(txo)).complete(),
        '}' | '{' | 'B' => Vim::Move(mul.unwrap_or(1), Motion::Brace(txo)).complete(),
        tok @ ('\'' | '"' | '`') => {
            Vim::Move(mul.unwrap_or(1), Motion::Quoted(tok, txo)).complete()
        }
        '>' | '<' => Vim::Move(mul.unwrap_or(1), Motion::Angled(txo)).complete(),
        _ => unknown(),
    }
}
