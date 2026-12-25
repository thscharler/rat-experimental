use crate::VI;
use crate::vim_data::Mode;
use rat_widget::statusline_stacked::{SLANT_BL_TR, SLANT_TL_BR, StatusLineStacked};
use rat_widget::textarea::TextAreaState;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Style};
use ratatui_core::text::{Line, Span};
use ratatui_core::widgets::{StatefulWidget, Widget};
use std::mem;

#[derive(Debug)]
pub struct VIStatus<'a> {
    style: Style,
    name: &'a str,
    name_style: Style,
    normal_style: Style,
    insert_style: Style,
    visual_style: Style,
    msg: String,
    pos_style: Style,
}

impl<'a> VIStatus<'a> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            style: Default::default(),
            name: "",
            name_style: Default::default(),
            normal_style: Default::default(),
            insert_style: Default::default(),
            visual_style: Default::default(),
            msg: Default::default(),
            pos_style: Default::default(),
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn msg(mut self, msg: String) -> Self {
        self.msg = msg;
        self
    }

    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    pub fn name_style(mut self, style: Style) -> Self {
        self.name_style = style;
        self
    }

    pub fn normal_style(mut self, style: Style) -> Self {
        self.normal_style = style;
        self
    }

    pub fn insert_style(mut self, style: Style) -> Self {
        self.insert_style = style;
        self
    }

    pub fn visual_style(mut self, style: Style) -> Self {
        self.visual_style = style;
        self
    }

    pub fn pos_style(mut self, style: Style) -> Self {
        self.pos_style = style;
        self
    }
}

impl<'a> StatefulWidget for VIStatus<'a> {
    type State = (&'a mut TextAreaState, &'a mut VI);

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let (state, vim) = state;

        let mode_style = match vim.mode {
            Mode::Normal => self.normal_style,
            Mode::Insert => self.insert_style,
            Mode::Visual => self.visual_style,
        };

        let mut status = StatusLineStacked::new()
            .start(Span::from(self.name).style(self.name_style))
            .start(
                Span::from(SLANT_TL_BR).style(
                    Style::new()
                        .fg(self.name_style.bg.unwrap_or(Color::Reset))
                        .bg(mode_style.bg.unwrap_or(Color::Reset)),
                ),
            );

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

        status = status.start(Span::from(&vim.cmd_str).style(self.style));

        status = status.center(Line::from(self.msg).style(self.style));

        if !vim.finds.list.is_empty() {
            let idx = vim.finds.idx.unwrap_or(0) + 1;
            status = status.end(Span::from("|").style(self.style));
            status = status
                .end(Span::from(format!("🖛 {}/{}", idx, vim.finds.list.len())).style(self.style));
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
