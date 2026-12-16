//! Os painéis de registradores, flags e pilha.

use gpui::{Div, SharedString, div, prelude::*, rgb};

use super::theme::DIM;
use super::{Debugger, panel};

impl Debugger {
    pub(super) fn flags_and_stack(&self) -> Div {
        let flags = self.machine.cpu().flags;
        let [n, z, c, v] = [flags.n, flags.z, flags.c, flags.v].map(u8::from);
        let words = self.machine.stack_words().map(|(address, value)| {
            let value = value.map_or_else(|| "-".to_string(), |value| format!("{value:016x}"));
            SharedString::from(format!("{address:08x}  {value}"))
        });
        panel()
            .flex()
            .flex_col()
            .gap_2()
            .child(format!("N {n}   Z {z}   C {c}   V {v}"))
            .child(div().text_color(rgb(DIM)).child("Stack"))
            .child(div().flex().flex_col().children(words))
    }

    pub(super) fn registers(&self) -> Div {
        let cpu = self.machine.cpu();
        let mut values: Vec<(String, u64)> = (0..31)
            .map(|index| (format!("X{index}"), cpu.x(index)))
            .collect();
        values.push(("SP".to_string(), cpu.sp));
        values.push(("PC".to_string(), cpu.pc));
        // Duas colunas para os 33 registradores caberem na janela sem rolar.
        let (left, right) = values.split_at(17);
        panel()
            .flex()
            .gap_6()
            .child(column(left))
            .child(column(right))
    }
}

fn column(values: &[(String, u64)]) -> Div {
    let lines = values
        .iter()
        .map(|(name, value)| SharedString::from(format!("{name:<3} {value:016x}")));
    div().flex().flex_col().children(lines)
}
