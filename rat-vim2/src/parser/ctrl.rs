#![allow(dead_code)]

pub(crate) fn ctrl(c: char) -> char {
    match c {
        'a' | 'A' => A,
        'b' | 'B' => B,
        'c' | 'C' => C,
        'd' | 'D' => D,
        'e' | 'E' => E,
        'f' | 'F' => F,
        'g' | 'G' => G,
        'h' | 'H' => H,
        'i' | 'I' => I,
        'j' | 'J' => J,
        'k' | 'K' => K,
        'l' | 'L' => L,
        'm' | 'M' => M,
        'n' | 'N' => N,
        'o' | 'O' => O,
        'p' | 'P' => P,
        'q' | 'Q' => Q,
        'r' | 'R' => R,
        's' | 'S' => S,
        't' | 'T' => T,
        'u' | 'U' => U,
        'v' | 'V' => V,
        'w' | 'W' => W,
        'x' | 'X' => X,
        'y' | 'Y' => Y,
        'z' | 'Z' => Z,
        _ => unimplemented!(),
    }
}

pub(crate) const A: char = '\x01';
pub(crate) const B: char = '\x02';
pub(crate) const C: char = '\x03';
pub(crate) const D: char = '\x04';
pub(crate) const E: char = '\x05';
pub(crate) const F: char = '\x06';
pub(crate) const G: char = '\x07';
pub(crate) const H: char = '\x08';
pub(crate) const BS: char = '\x08';
pub(crate) const I: char = '\x09';
pub(crate) const J: char = '\x0A';
pub(crate) const K: char = '\x0B';
pub(crate) const L: char = '\x0C';
pub(crate) const M: char = '\x0D';
pub(crate) const N: char = '\x0E';
pub(crate) const O: char = '\x0F';
pub(crate) const P: char = '\x10';
pub(crate) const Q: char = '\x11';
pub(crate) const R: char = '\x12';
pub(crate) const S: char = '\x13';
pub(crate) const T: char = '\x14';
pub(crate) const U: char = '\x15';
pub(crate) const V: char = '\x16';
pub(crate) const W: char = '\x17';
pub(crate) const X: char = '\x18';
pub(crate) const Y: char = '\x19';
pub(crate) const Z: char = '\x1A';
pub(crate) const DEL: char = '\x7F';
