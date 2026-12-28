// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! File work handed over by the game's own threads: one background thread
//! runs it, in the order it was given, so no frame waits for the disk.

use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, MutexGuard};
use std::thread::JoinHandle;

type Task = Box<dyn FnOnce() + Send>;

struct Worker {
    line: Option<(Sender<Task>, JoinHandle<()>)>,
    /// The trainer is leaving: what still comes is done on the spot.
    closed: bool,
}

static WORKER: Mutex<Worker> = Mutex::new(Worker { line: None, closed: false });

fn worker() -> MutexGuard<'static, Worker> {
    WORKER.lock().unwrap_or_else(|e| e.into_inner())
}

/// Runs `task` on the background thread, after those given before it; here
/// and now when there is no such thread (the way out, the tests).
pub fn run(task: impl FnOnce() + Send + 'static) {
    let mut task: Task = Box::new(task);
    {
        let mut worker = worker();
        if !worker.closed && !cfg!(test) {
            if worker.line.is_none() {
                let (tx, rx) = channel::<Task>();
                worker.line = std::thread::Builder::new()
                    .name("CptnTrainer files".into())
                    .spawn(move || {
                        while let Ok(task) = rx.recv() {
                            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
                        }
                    })
                    .ok()
                    .map(|thread| (tx, thread));
            }
            if let Some((tx, _)) = &worker.line {
                match tx.send(task) {
                    Ok(()) => return,
                    Err(back) => task = back.0,
                }
            }
        }
    }
    task();
}

/// Finishes what was given and ends the thread: the module may unload next.
pub fn finish() {
    let line = {
        let mut worker = worker();
        worker.closed = true;
        worker.line.take()
    };
    if let Some((tx, thread)) = line {
        drop(tx);
        let _ = thread.join();
    }
}
