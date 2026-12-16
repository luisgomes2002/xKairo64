//! A tela de depuração: junta os painéis e aplica os comandos à máquina.

mod output;
mod program;
mod registers;
mod theme;
mod toolbar;

use gpui::{
    Context, Div, ScrollHandle, ScrollStrategy, UniformListScrollHandle, Window, div, prelude::*,
    px, rgb, uniform_list,
};
use xkairo64::loader::Image;
use xkairo64::machine::Machine;

use theme::{BACKGROUND, PANEL, TEXT};

pub struct Debugger {
    machine: Machine,
    scroll: UniformListScrollHandle,
    output_scroll: ScrollHandle,
}

impl Debugger {
    pub fn new(image: Image) -> Self {
        let debugger = Self {
            machine: Machine::new(image),
            scroll: UniformListScrollHandle::new(),
            output_scroll: ScrollHandle::new(),
        };
        // Num Mach-O a entrada pode não ser a primeira instrução.
        debugger.show_current();
        debugger
    }

    fn show_current(&self) {
        if let Some(index) = self.current_index() {
            self.scroll.scroll_to_item(index, ScrollStrategy::Center);
        }
    }

    /// Aplica um comando à máquina e redesenha, com a instrução atual à vista.
    fn command(&mut self, action: fn(&mut Machine), cx: &mut Context<Self>) {
        action(&mut self.machine);
        self.show_current();
        self.output_scroll.scroll_to_bottom();
        cx.notify();
    }

    fn current_index(&self) -> Option<usize> {
        let offset = self
            .machine
            .cpu()
            .pc
            .checked_sub(self.machine.code_start())?;
        let index = usize::try_from(offset / 4).ok()?;
        (index < self.machine.instruction_count()).then_some(index)
    }
}

fn panel() -> Div {
    div().p_3().rounded_md().bg(rgb(PANEL))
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
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap_3()
                            .child(panel().flex_1().min_h_0().child(program))
                            .child(self.output_panel()),
                    )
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
