//! O painel com o que o programa escreveu.

use gpui::{Div, SharedString, Stateful, div, prelude::*, px, rgb};
use xkairo64::syscall::{Chunk, Stream};

use super::theme::{DIM, FAILURE, TEXT};
use super::{Debugger, panel};

/// Quantas linhas o painel guarda.
const MAX_LINES: usize = 200;

/// As linhas mais novas da saída, cada uma com o fluxo de onde veio.
fn last_lines(chunks: &[Chunk]) -> Vec<(Stream, String)> {
    let mut lines = Vec::new();
    // De trás para a frente, para parar assim que houver linhas bastantes.
    'chunks: for chunk in chunks.iter().rev() {
        for line in String::from_utf8_lossy(&chunk.bytes).lines().rev() {
            if lines.len() == MAX_LINES {
                break 'chunks;
            }
            lines.push((chunk.stream, line.to_string()));
        }
    }
    lines.reverse();
    lines
}

impl Debugger {
    pub(super) fn output_panel(&self) -> Div {
        let lines = last_lines(self.machine.output().chunks())
            .into_iter()
            .map(|(stream, line)| {
                // A saída de erro em outra cor.
                let color = match stream {
                    Stream::Out => TEXT,
                    Stream::Err => FAILURE,
                };
                div().text_color(rgb(color)).child(SharedString::from(line))
            });
        let text: Stateful<Div> = div()
            .id("output")
            .flex()
            .flex_col()
            .h(px(130.))
            .overflow_y_scroll()
            .track_scroll(&self.output_scroll)
            .children(lines);
        panel()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_color(rgb(DIM)).child("Output"))
            .child(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(stream: Stream, text: &str) -> Chunk {
        Chunk {
            stream,
            bytes: text.as_bytes().to_vec(),
        }
    }

    #[test]
    fn splits_chunks_into_lines() {
        let chunks = [chunk(Stream::Out, "a\nb\n"), chunk(Stream::Err, "c")];
        let expected = [
            (Stream::Out, "a".to_string()),
            (Stream::Out, "b".to_string()),
            (Stream::Err, "c".to_string()),
        ];
        assert_eq!(last_lines(&chunks), expected);
    }

    #[test]
    fn keeps_only_the_newest_lines() {
        let text: String = (0..250).map(|n| format!("{n}\n")).collect();
        let lines = last_lines(&[chunk(Stream::Out, &text)]);
        assert_eq!(lines.len(), MAX_LINES);
        assert_eq!(lines[0].1, "50");
        assert_eq!(lines[MAX_LINES - 1].1, "249");
    }
}
