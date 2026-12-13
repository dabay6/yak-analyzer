//! The worker: tool calls one at a time, in the order they arrive, each on a thread of its own with a
//! reading's stack, within its time (MCP server spec SRV-6, SRV-6a, SRV-8, SRV-10).

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rmcp::model::{CallToolResult, ContentBlock};
use tokio::sync::oneshot;

use crate::STACK;
use crate::stop;

/// One tool call, as the worker takes it.
pub struct Job {
    /// The call itself: reads and answers.
    pub call: Box<dyn FnOnce() -> CallToolResult + Send>,
    /// Whether the host has cancelled the call (spec SRV-6).
    pub cancelled: Box<dyn Fn() -> bool + Send>,
    /// The line of the answer when the call runs over its time, saying which arguments narrow it (spec
    /// SRV-6a).
    pub over_time: String,
    /// Where the answer goes.
    pub reply: oneshot::Sender<CallToolResult>,
}

/// Takes the calls from the queue until it closes, or until the server is ending, when a call still
/// waiting is dropped. A call the host cancelled before its turn is dropped too. A call that runs over
/// the limit is answered as over its time and its thread is left to end by itself; when a second call
/// runs over its time while that thread still runs, `overran` is called, which ends the process (spec
/// SRV-6, SRV-6a, SRV-10).
pub fn work(jobs: &Receiver<Job>, limit: Duration, closing: &AtomicBool, overran: fn()) {
    let mut abandoned: Option<JoinHandle<()>> = None;

    while let Ok(job) = jobs.recv() {
        if closing.load(Ordering::SeqCst) || (job.cancelled)() {
            continue;
        }

        if abandoned.as_ref().is_some_and(JoinHandle::is_finished) {
            abandoned = None;
        }

        let (done, answered) = mpsc::channel();
        let call = job.call;
        let started = thread::Builder::new().stack_size(STACK).spawn(move || {
            // The worker may have stopped waiting for it: then the answer is dropped (spec SRV-6a).
            let _ = done.send(call());
        });
        let Ok(running) = started else {
            let _ = job.reply.send(fault("no thread for the call"));
            continue;
        };
        let answer = match answered.recv_timeout(limit) {
            Ok(answer) => answer,
            Err(RecvTimeoutError::Timeout) => {
                if abandoned.as_ref().is_some_and(|thread| !thread.is_finished()) {
                    overran();
                }

                abandoned = Some(running);
                CallToolResult::error(vec![ContentBlock::text(stop::line(&job.over_time))])
            }
            // The thread ended without an answer: it panicked, and the join gives the fault's text.
            Err(RecvTimeoutError::Disconnected) => fault(&running.join().err().map_or_else(String::new, text)),
        };

        // A cancelled call's answer is dropped by the protocol's side; the next call starts either way.
        let _ = job.reply.send(answer);
    }
}

/// The answer to a call the analyzer itself failed in (spec SRV-8).
fn fault(text: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(stop::line(&format!(
        "a fault in the analyzer itself, not in the project: {text}"
    )))])
}

/// The text a panic was raised with, where it was text.
fn text(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(text) => *text,
        Err(payload) => payload
            .downcast_ref::<&str>()
            .map_or_else(String::new, |text| (*text).to_owned()),
    }
}

#[cfg(test)]
mod tests;
