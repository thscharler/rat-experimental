//!
//! Widget for a VIM like status line.
//!

use crate::VI;
use crate::vim_data::Mode;
use rat_widget::statusline_stacked::{SLANT_BL_TR, SLANT_TL_BR, StatusLineStacked};
use rat_widget::textarea::TextAreaState;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Style};
use ratatui_core::text::Span;
use ratatui_core::widgets::{StatefulWidget, Widget};
use std::marker::PhantomData;
use std::mem;

///
/// Render data from a VI struct.
///
#[derive(Debug, Default)]
pub struct VIStatus<'a> {
    style: Style,
    normal_style: Style,
    insert_style: Style,
    visual_style: Style,
    pos_style: Style,
    _phantom: PhantomData<&'a ()>,
}

impl<'a> VIStatus<'a> {
    pub fn new() -> Self {
        Self {
            style: Default::default(),
            normal_style: Default::default(),
            insert_style: Default::default(),
            visual_style: Default::default(),
            pos_style: Default::default(),
            _phantom: Default::default(),
        }
    }

    /// Base style.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Style for normal mode
    pub fn normal_style(mut self, style: Style) -> Self {
        self.normal_style = style;
        self
    }

    /// Style for insert mode.
    pub fn insert_style(mut self, style: Style) -> Self {
        self.insert_style = style;
        self
    }

    /// Style for visual mode.
    pub fn visual_style(mut self, style: Style) -> Self {
        self.visual_style = style;
        self
    }

    /// Style for the text position.
    pub fn pos_style(mut self, style: Style) -> Self {
        self.pos_style = style;
        self
    }
}

impl<'a> StatefulWidget for VIStatus<'a> {
    type State = (&'a mut TextAreaState, &'a mut VI);

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let (state, vim) = state;

        let mut status = StatusLineStacked::new();
        match vim.mode {
            Mode::Normal => {
                status = status
                    .start(Span::from(" Normal ").style(self.normal_style))
                    .start(
                        Span::from(SLANT_TL_BR).style(
                            Style::new()
                                .fg(self.normal_style.bg.unwrap_or(Color::Reset))
                                .bg(self.style.bg.unwrap_or(Color::Reset)),
                        ),
                    );
            }
            Mode::Insert => {
                status = status
                    .start(Span::from(" Insert ").style(self.insert_style))
                    .start(
                        Span::from(SLANT_TL_BR).style(
                            Style::new()
                                .fg(self.insert_style.bg.unwrap_or(Color::Reset))
                                .bg(self.style.bg.unwrap_or(Color::Reset)),
                        ),
                    );
            }
            Mode::Visual => {
                status = status
                    .start(Span::from(" Visual ").style(self.visual_style))
                    .start(
                        Span::from(SLANT_TL_BR).style(
                            Style::new()
                                .fg(self.visual_style.bg.unwrap_or(Color::Reset))
                                .bg(self.style.bg.unwrap_or(Color::Reset)),
                        ),
                    );
            }
        }

        if vim.cmd_str.starts_with(":") {
            status = status.start(Span::from(&vim.cmd_str).style(self.style));
        } else {
            status = status.end(Span::from(&vim.cmd_str).style(self.style));
        }

        if !vim.finds.list.is_empty() {
            let idx = vim.finds.idx.unwrap_or(0) + 1;
            status = status.end(Span::from("|").style(self.style));
            status = status
                .end(Span::from(format!("{}/{}", idx, vim.finds.list.len())).style(self.style));
        }
        if !vim.matches.list.is_empty() {
            let idx = vim.matches.idx.unwrap_or(0) + 1;
            status = status.end(Span::from("|").style(self.style));
            status = status
                .end(Span::from(format!("{}/{}", idx, vim.matches.list.len())).style(self.style));
        }
        status = status.end(
            Span::from(SLANT_BL_TR).style(
                Style::new()
                    .fg(self.pos_style.bg.unwrap_or(Color::Black))
                    .bg(self.style.bg.unwrap_or(Color::Black)),
            ),
        );
        status = status.end(
            Span::from(format!(" {}:{} ", state.cursor().x, state.cursor().y))
                .style(self.pos_style),
        );

        // if vim.cmd_str.starts_with(":") {
        //     let cmd_area = status.layout(area)[1];
        //     vim.scr_cursor = Some((cmd_area.right(), cmd_area.y));
        // } else {
        //     vim.scr_cursor = None;
        // }
        if !vim.cmd_str.is_empty() {
            let cmd_area = status.layout(area)[1];
            vim.scr_cursor = Some((cmd_area.right(), cmd_area.y));
        } else {
            vim.scr_cursor = None;
        }

        status.render(area, buf);
    }
}

pub fn revert_style(mut style: Style) -> Style {
    if style.fg.is_some() || style.bg.is_some() {
        mem::swap(&mut style.fg, &mut style.bg);
        style
    } else {
        style.black().on_white()
    }
}
