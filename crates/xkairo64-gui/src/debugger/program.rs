//! A lista de instruções do programa.

use std::ops::Range;

use gpui::{Context, Div, Window, div, prelude::*, rgb};
use xkairo64::machine::ListingLine;

use super::Debugger;
use super::theme::HIGHLIGHT;

impl Debugger {
    pub(super) fn rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Vec<Div> {
        let pc = self.machine.cpu().pc;
        range
            .filter_map(|index| self.machine.line(index))
            .map(|line| row(line, pc))
            .collect()
    }
}

fn row(line: ListingLine, pc: u64) -> Div {
    let [a, b, c, d] = line.bytes;
    let text = format!(
        "{:08x}   {a:02x} {b:02x} {c:02x} {d:02x}   {}",
        line.address, line.text
    );
    let row = div().px_2().whitespace_nowrap().child(text);
    if line.address == pc {
        return row.bg(rgb(HIGHLIGHT));
    }
    row
}
