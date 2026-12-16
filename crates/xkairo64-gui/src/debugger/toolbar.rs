//! Os botões de controle e a linha de estado.

use gpui::{ClickEvent, Context, Div, Stateful, div, prelude::*, rgb};
use xkairo64::loader::ImageKind;
use xkairo64::machine::{Machine, Status};

use super::Debugger;
use super::theme::{BUTTON, BUTTON_HOVER, DIM, FAILURE, TEXT};

impl Debugger {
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

    pub(super) fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let ready = *self.machine.status() == Status::Ready;
        let (status, color) = match self.machine.status() {
            Status::Ready => ("ready".to_string(), TEXT),
            Status::Finished { code } => {
                // Um `.bin` não tem código de saída: o resultado está em `X0`.
                let text = match self.machine.kind() {
                    ImageKind::MachO => format!("finished (exit code {code})"),
                    ImageKind::Raw => "finished".to_string(),
                };
                (text, TEXT)
            }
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
}
