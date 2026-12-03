//! Reads a child's stdout and stderr on background threads so a full pipe never blocks it.

use std::io::{self, Read, Write};
use std::process::{Child, ExitStatus, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

use anyhow::{Context, Result};

pub(super) struct Pipes {
    stdout: JoinHandle<io::Result<Vec<u8>>>,
    stderr: JoinHandle<io::Result<Vec<u8>>>,
    stdin: Option<JoinHandle<io::Result<()>>>,
    exceeded: Arc<AtomicBool>,
}

impl Pipes {
    pub(super) fn start(child: &mut Child, input: Option<&[u8]>) -> Result<Self> {
        let exceeded = Arc::new(AtomicBool::new(false));
        let stdout = reader(
            child.stdout.take().context("opening process stdout")?,
            Arc::clone(&exceeded),
        );
        let stderr = reader(
            child.stderr.take().context("opening process stderr")?,
            Arc::clone(&exceeded),
        );
        let stdin = input.map(|bytes| {
            let bytes = bytes.to_vec();
            let stdin = child.stdin.take();
            thread::spawn(move || stdin.map_or(Ok(()), |mut stdin| stdin.write_all(&bytes)))
        });
        Ok(Self {
            stdout,
            stderr,
            stdin,
            exceeded,
        })
    }

    pub(super) fn finished(&self) -> bool {
        self.stdout.is_finished()
            && self.stderr.is_finished()
            && self.stdin.as_ref().is_none_or(JoinHandle::is_finished)
    }

    pub(super) fn exceeded(&self) -> bool {
        self.exceeded.load(Ordering::SeqCst)
    }

    pub(super) fn finish(self, status: ExitStatus) -> Result<Output> {
        let stdout = join(self.stdout, "reading process stdout")?;
        let stderr = join(self.stderr, "reading process stderr")?;
        if let Some(stdin) = self.stdin {
            join(stdin, "sending input to process")?;
        }
        Ok(Output {
            status,
            stdout,
            stderr,
        })
    }
}

fn reader<R: Read + Send + 'static>(
    mut pipe: R,
    exceeded: Arc<AtomicBool>,
) -> JoinHandle<io::Result<Vec<u8>>> {
    thread::spawn(move || {
        const MAX_OUTPUT_BYTES: u64 = 16 * 1024 * 1024;
        let mut bytes = Vec::new();
        pipe.by_ref()
            .take(MAX_OUTPUT_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_OUTPUT_BYTES {
            exceeded.store(true, Ordering::SeqCst);
            io::copy(&mut pipe, &mut io::sink())?;
            return Err(io::Error::other(
                "process output exceeded the 16 MiB capture limit",
            ));
        }
        Ok(bytes)
    })
}

fn join<T>(thread: JoinHandle<io::Result<T>>, stage: &str) -> Result<T> {
    thread
        .join()
        .map_err(|_| anyhow::anyhow!("{stage} worker panicked"))?
        .with_context(|| stage.to_owned())
}
