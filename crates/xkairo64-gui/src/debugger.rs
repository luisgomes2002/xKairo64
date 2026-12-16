//! A tela de depuração: programa, registradores e os botões de controle.

use std::ops::Range;

use gpui::{
    ClickEvent, Context, Div, ScrollStrategy, SharedString, Stateful, UniformListScrollHandle,
    Window, div, prelude::*, px, rgb, uniform_list,
};
use xkairo64::machine::{LOAD_ADDRESS, ListingLine, Machine, Status};

const BACKGROUND: u32 = 0x1e1e1e;
const PANEL: u32 = 0x262626;
const TEXT: u32 = 0xe0e0e0;
const DIM: u32 = 0x7a7a7a;
const HIGHLIGHT: u32 = 0x264f78;
const BUTTON: u32 = 0x3a3a3a;
const BUTTON_HOVER: u32 = 0x4a4a4a;
const FAILURE: u32 = 0xf48771;

pub struct Debugger {
    machine: Machine,
    scroll: UniformListScrollHandle,
}

impl Debugger {
    pub fn new(program: Vec<u8>) -> Self {
        Self {
            machine: Machine::new(program),
            scroll: UniformListScrollHandle::new(),
        }
    }

    /// Aplica um comando à máquina e redesenha, com a instrução atual à vista.
    fn command(&mut self, action: fn(&mut Machine), cx: &mut Context<Self>) {
        action(&mut self.machine);
        if let Some(index) = self.current_index() {
            self.scroll.scroll_to_item(index, ScrollStrategy::Center);
        }
        cx.notify();
    }

    fn current_index(&self) -> Option<usize> {
        let offset = self.machine.cpu().pc.checked_sub(LOAD_ADDRESS)?;
        let index = usize::try_from(offset / 4).ok()?;
        (index < self.machine.instruction_count()).then_some(index)
    }

    fn button(
        &self,
        label: &'static str,
        enabled: bool,
        action: fn(&mut Machine),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let button = div().id(label).px_4().py_1().rounded_md().bg(rgb(BUTTON));
        let button = button.child(label);
        if !enabled {
            return button.text_color(rgb(DIM));
        }
        button
            .cursor_pointer()
            .hover(|style| style.bg(rgb(BUTTON_HOVER)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.command(action, cx)))
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let ready = *self.machine.status() == Status::Ready;
        let (status, color) = match self.machine.status() {
            Status::Ready => ("ready".to_string(), TEXT),
            Status::Finished => ("finished".to_string(), TEXT),
            Status::Failed(error) => (error.to_string(), FAILURE),
        };
        div()
            .flex()
            .gap_2()
            .items_center()
            .child(self.button(
                "Step",
                ready,
                |machine| {
                    machine.step();
                },
                cx,
            ))
            .child(self.button(
                "Run",
                ready,
                |machine| {
                    machine.run();
                },
                cx,
            ))
            .child(self.button("Reset", true, Machine::reset, cx))
            .child(div().pl_4().text_color(rgb(color)).child(status))
    }

    fn rows(&mut self, range: Range<usize>, _: &mut Window, _: &mut Context<Self>) -> Vec<Div> {
        let pc = self.machine.cpu().pc;
        range
            .filter_map(|index| self.machine.line(index))
            .map(|line| row(line, pc))
            .collect()
    }

    fn flags_and_stack(&self) -> Div {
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

    fn registers(&self) -> Div {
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

fn panel() -> Div {
    div().p_3().rounded_md().bg(rgb(PANEL))
}

fn column(values: &[(String, u64)]) -> Div {
    let lines = values
        .iter()
        .map(|(name, value)| SharedString::from(format!("{name:<3} {value:016x}")));
    div().flex().flex_col().children(lines)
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

impl Render for Debugger {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.machine.instruction_count();
        let program = uniform_list("program", count, cx.processor(Self::rows))
            .track_scroll(&self.scroll)
            .size_full();
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_3()
            .gap_3()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .text_size(px(14.))
            .font_family("Consolas")
            .child(self.toolbar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .child(panel().flex_1().min_w_0().child(program))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(self.registers())
                            .child(self.flags_and_stack()),
                    ),
            )
    }
}
