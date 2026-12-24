use std::mem;
use std::ops::Range;

use rat_widget::text::STYLE_SELECT;
pub(crate) use rat_widget::text::{TextPosition, upos_type};

pub mod error;
mod handle;
mod parser;
pub mod vi_status;

/// Display style for '/' matches.
pub const STYLE_MATCHES: usize = 0x1_0000_0100;
/// Display style for 'f' and 't' matches.
pub const STYLE_FIND: usize = 0x1_0000_0200;
/// Display style for visual selection
pub const STYLE_VISUAL: usize = STYLE_SELECT;

#[derive(Debug)]
pub struct VI {
    /// VI  mode
    pub mode: Mode,

    /// Current command as a string.
    pub cmd_str: String,
    /// Parser result flag.
    pub cmd_state: CommandState,

    /// Last executed command.
    pub exec_cmd: Vim,

    /// Last repeatable command.
    pub repeat_cmd: Vim,
    /// Text inserted with the last cmd.
    pub repeat_insert_text: String,

    /// f and t matches
    pub finds: Finds,
    /// / matches
    pub matches: Matches,
    /// text marks
    pub marks: Marks,
    /// visual selection
    pub visual: Visual,
    /// yank data
    pub yank: Yank,

    /// pagelen for ctrl-d/u
    pub page: (u32, u32),

    /// Vec of temp strings.
    pub tmp: Vec<String>,
}

impl Default for VI {
    fn default() -> Self {
        Self {
            mode: Default::default(),
            cmd_str: Default::default(),
            cmd_state: Default::default(),
            exec_cmd: Default::default(),
            repeat_cmd: Default::default(),
            repeat_insert_text: Default::default(),
            finds: Default::default(),
            matches: Default::default(),
            marks: Default::default(),
            visual: Default::default(),
            yank: Default::default(),
            page: Default::default(),
            tmp: vec![String::default(); 4],
        }
    }
}

impl VI {
    pub(crate) fn put_cmd(&mut self, cmd: String) {
        let tmp_str = mem::replace(&mut self.cmd_str, cmd);
        self.push_tmp(tmp_str);
    }

    pub(crate) fn take_cmd(&mut self) -> String {
        let tmp_str = self.pop_tmp();
        mem::replace(&mut self.cmd_str, tmp_str)
    }

    pub(crate) fn pop_tmp(&mut self) -> String {
        self.tmp.pop().unwrap_or_else(String::new)
    }

    pub(crate) fn push_tmp(&mut self, mut tmp: String) {
        tmp.clear();
        self.tmp.push(tmp);
    }

    pub(crate) fn reclaim_tmp(&mut self, cmd: Vim) {
        match cmd {
            Vim::Change(_, Motion::SearchForward(s) | Motion::SearchBack(s))
            | Vim::CopyClipboard(_, Motion::SearchForward(s) | Motion::SearchBack(s))
            | Vim::Delete(_, Motion::SearchForward(s) | Motion::SearchBack(s))
            | Vim::Move(_, Motion::SearchForward(s) | Motion::SearchBack(s))
            | Vim::Yank(_, Motion::SearchForward(s) | Motion::SearchBack(s)) => {
                self.push_tmp(s);
            }
            _ => {}
        }
    }
}

/// Results of f or t
#[derive(Debug)]
pub struct Finds {
    /// Search term.
    pub term: Option<char>,
    /// Valid for this row.
    pub row: upos_type,
    /// Search direction.
    pub dir: Direction,
    /// t instead of f
    pub till: bool,
    /// Last selected idx.
    pub idx: Option<usize>,
    /// List of matching char-ranges
    pub list: Vec<(Range<usize>, usize)>,
    /// Sync
    pub sync: SyncRanges,
}

impl Default for Finds {
    fn default() -> Self {
        Self {
            term: Default::default(),
            row: Default::default(),
            dir: Default::default(),
            till: Default::default(),
            idx: Default::default(),
            list: Vec::with_capacity(128),
            sync: Default::default(),
        }
    }
}

impl Finds {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.sync = SyncRanges::ToTextArea;
        self.term = Default::default();
        self.row = Default::default();
        self.dir = Default::default();
        self.till = Default::default();
        self.idx = Default::default();
        self.list.clear();
    }
}

/// Search matches
#[derive(Debug)]
pub struct Matches {
    /// Search term
    pub term: Option<String>,
    /// Direction
    pub dir: Direction,
    /// Temporary search. Search occurs with each character input.
    /// Unless confirmed with Enter it is temporary.
    pub tmp: bool,
    /// Last selected idx.
    pub idx: Option<usize>,
    /// List of matching text ranges.
    pub list: Vec<(Range<usize>, usize)>,
    /// Sync
    pub sync: SyncRanges,
}

impl Default for Matches {
    fn default() -> Self {
        Self {
            term: Default::default(),
            dir: Default::default(),
            tmp: Default::default(),
            idx: Default::default(),
            list: Vec::with_capacity(128),
            sync: Default::default(),
        }
    }
}

impl Matches {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.sync = SyncRanges::ToTextArea;
        self.term = Default::default();
        self.dir = Default::default();
        self.tmp = Default::default();
        self.idx = Default::default();
        self.list.clear();
    }
}

/// Visual selection
#[derive(Debug)]
pub struct Visual {
    /// regular or block selection
    pub block: bool,
    /// start position
    pub anchor: TextPosition,
    /// end position
    pub lead: TextPosition,
    /// list of affected ranges
    pub list: Vec<(Range<usize>, usize)>,
    /// sync
    pub sync: SyncRanges,
}

impl Default for Visual {
    fn default() -> Self {
        Self {
            block: Default::default(),
            anchor: Default::default(),
            lead: Default::default(),
            list: Vec::with_capacity(128),
            sync: Default::default(),
        }
    }
}

impl Visual {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.sync = SyncRanges::ToTextArea;
        self.block = Default::default();
        self.anchor = Default::default();
        self.lead = Default::default();
        self.list.clear();
    }
}

/// Yank data
#[derive(Debug)]
pub struct Yank {
    /// Yanked text.
    /// Only contains more than one string if this was a visual block.
    pub list: Vec<String>,
}

impl Default for Yank {
    fn default() -> Self {
        Self {
            list: Vec::with_capacity(128),
        }
    }
}

/// Mark_ data
#[derive(Debug)]
pub struct Marks {
    /// a-z marks
    pub list: [Option<TextPosition>; 26],

    /// last insert position
    pub insert: Option<TextPosition>,
    /// last visual selection
    pub visual_anchor: Option<TextPosition>,
    /// last visual selection
    pub visual_lead: Option<TextPosition>,
    /// last change
    pub change: Vec<(TextPosition, TextPosition)>,
    pub change_idx: usize,
    /// last jump
    pub jump: Vec<TextPosition>,
    pub jump_idx: usize,

    /// sync
    pub sync: SyncRanges,
}

impl Default for Marks {
    fn default() -> Self {
        Self {
            list: Default::default(),
            insert: Default::default(),
            visual_anchor: Default::default(),
            visual_lead: Default::default(),
            change: Vec::with_capacity(128),
            change_idx: Default::default(),
            jump: Vec::with_capacity(128),
            jump_idx: Default::default(),
            sync: Default::default(),
        }
    }
}

/// Vi command.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum Vim {
    #[default]
    NoOp,

    Append(u32),
    AppendLine(u32),
    Change(u32, Motion),
    Char(char),
    CopyClipboard(u32, Motion),
    Dedent(u32),
    Delete(u32, Motion),
    History(u32, History),
    Indent(u32),
    Insert(u32),
    JoinLines(u32),
    Mark(Mark),
    Move(u32, Motion),
    Paste(u32, BlockCursor),
    PasteClipboard(u32, BlockCursor),
    PrependLine(u32),
    Redo(u32),
    Repeat(u32),
    Replace(u32, char),
    Scroll(u32, Scrolling),
    Undo(u32),
    Visual(bool),
    VisualSwapDiagonal,
    VisualSwapLead,
    Yank(u32, Motion),
}

/// Vi scrolling commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scrolling {
    Up,
    Down,
    PageUp,
    PageDown,
    MiddleOfScreen,
    TopOfScreen,
    BottomOfScreen,
}

/// Vi motions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,

    HalfPageUp,
    HalfPageDown,

    ToTopOfScreen,
    ToMiddleOfScreen,
    ToBottomOfScreen,

    ToCol,
    ToLine,
    ToLinePercent,
    ToMatchingBrace,
    ToMark(Mark, bool),

    StartOfFile,
    EndOfFile,

    NextWordStart,
    PrevWordStart,
    NextWordEnd,
    PrevWordEnd,
    NextWORDStart,
    PrevWORDStart,
    NextWORDEnd,
    PrevWORDEnd,
    StartOfLine,
    EndOfLine,
    StartOfLineText,
    EndOfLineText,
    PrevSentence,
    NextSentence,
    PrevParagraph,
    NextParagraph,

    FullLine,

    FindForward(char),
    FindBack(char),
    FindTillForward(char),
    FindTillBack(char),
    FindRepeatNext,
    FindRepeatPrev,

    SearchWordForward,
    SearchWordBackward,
    SearchForward(String),
    SearchBack(String),
    SearchRepeatNext,
    SearchRepeatPrev,

    Word(TxtObj),
    WORD(TxtObj),
    Sentence(TxtObj),
    Paragraph(TxtObj),
    Bracket(TxtObj),
    Parenthesis(TxtObj),
    Angled(TxtObj),
    Tagged(TxtObj),
    Brace(TxtObj),
    Quoted(char, TxtObj),
    Visual,
}

/// Text object modifier
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxtObj {
    A,
    I,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum History {
    PrevJump,
    NextJump,
    PrevChange,
    NextChange,
}

/// Marks
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Mark {
    Char(char),
    Insert,
    VisualAnchor,
    VisualLead,
    ChangeStart,
    ChangeEnd,
    Jump,
}

/// VI mode.
#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    #[default]
    Normal,
    Insert,
    Visual,
}

/// Status of the last parsed command.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum CommandState {
    #[default]
    Execute,
    Incomplete,
    Unknown,
}

/// Block-cursor modality.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum BlockCursor {
    BeforeChar,
    #[default]
    AfterChar,
}

/// Search direction.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Direction {
    #[default]
    Forward,
    Backward,
}

impl Direction {
    /// Multiplies two directions.
    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, d: Direction) -> Direction {
        match (self, d) {
            (Direction::Forward, Direction::Forward) => Direction::Forward,
            (Direction::Forward, Direction::Backward) => Direction::Backward,
            (Direction::Backward, Direction::Forward) => Direction::Backward,
            (Direction::Backward, Direction::Backward) => Direction::Forward,
        }
    }
}

/// Flag to sync any ranges with TextArea styles.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum SyncRanges {
    #[default]
    None,
    ToTextArea,
    FromTextArea,
}
