//! Newline-delimited JSON over stdin/stdout, with a size limit on each message.

use std::io::{BufRead, Read, Write};

use anyhow::{Context, Result};

use super::protocol::{Session, error};

const MAX_MESSAGE_BYTES: u64 = 1024 * 1024;

pub(super) fn serve(
    input: &mut impl BufRead,
    output: &mut impl Write,
    session: &mut Session,
) -> Result<()> {
    loop {
        let mut line = Vec::new();
        input
            .by_ref()
            .take(MAX_MESSAGE_BYTES + 1)
            .read_until(b'\n', &mut line)
            .context("reading MCP stdin")?;
        if line.is_empty() {
            return Ok(());
        }
        let response = if line.len() as u64 > MAX_MESSAGE_BYTES {
            if line.last() != Some(&b'\n') {
                input
                    .skip_until(b'\n')
                    .context("discarding oversized MCP message")?;
            }
            Some(error(
                serde_json::Value::Null,
                -32700,
                "MCP message exceeds 1 MiB",
            ))
        } else {
            session.handle(&line)
        };
        if let Some(response) = response {
            serde_json::to_writer(&mut *output, &response).context("encoding MCP response")?;
            output.write_all(b"\n").context("writing MCP response")?;
            output.flush().context("flushing MCP response")?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn oversized_and_invalid_utf8_messages_do_not_break_the_next_request() {
        let mut input = vec![b'x'; MAX_MESSAGE_BYTES as usize + 1];
        input.extend_from_slice(
            b"extra\n\xff\n{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"ping\"}\n",
        );
        let mut output = Vec::new();
        let mut session = Session::new(std::path::PathBuf::from("."));
        serve(&mut Cursor::new(input), &mut output, &mut session).unwrap();
        let responses = String::from_utf8(output).unwrap();
        let responses: Vec<serde_json::Value> = responses
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(responses.len(), 3);
        assert_eq!(responses[0]["error"]["code"], -32700);
        assert_eq!(responses[1]["error"]["code"], -32700);
        assert_eq!(
            responses[2],
            serde_json::json!({"jsonrpc":"2.0","id":7,"result":{}})
        );
    }
}
