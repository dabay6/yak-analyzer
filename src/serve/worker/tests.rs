//! How the worker takes calls: one at a time in their order, a cancelled one dropped, a fault answered,
//! a call over its time answered and left, and a second over its time ending the server (MCP server spec
//! SRV-6, SRV-6a, SRV-8, SRV-10).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rmcp::model::{CallToolResult, ContentBlock};
use tokio::sync::oneshot;

use super::{Job, work};

/// The calls to `overran` the tests made, which ends the process in the server.
static OVERRUNS: AtomicUsize = AtomicUsize::new(0);

/// Counts a second call over its time, where the server would end.
fn counted() {
    OVERRUNS.fetch_add(1, Ordering::SeqCst);
}

/// The one text item of an answer.
fn text(answer: &CallToolResult) -> &str {
    match &answer.content[..] {
        [content] => &content.as_text().expect("the answer's item is text").text,
        _ => panic!("the answer has one item"),
    }
}

/// A job that runs the call given, cancelled when `cancelled` is, and the answer's receiver.
fn job(
    call: impl FnOnce() -> CallToolResult + Send + 'static,
    cancelled: bool,
) -> (Job, oneshot::Receiver<CallToolResult>) {
    let (reply, answer) = oneshot::channel();

    (
        Job {
            call: Box::new(call),
            cancelled: Box::new(move || cancelled),
            over_time: "over its time; narrow it".to_owned(),
            reply,
        },
        answer,
    )
}

/// A worker on its own thread with the limit given, and the queue to send it jobs.
fn worker(limit: Duration) -> (Sender<Job>, thread::JoinHandle<()>) {
    let (sender, jobs) = mpsc::channel();
    let started = thread::spawn(move || work(&jobs, limit, &AtomicBool::new(false), counted));

    (sender, started)
}

#[test]
fn runs_the_calls_one_at_a_time_in_their_order_and_drops_a_cancelled_one() {
    let (sender, started) = worker(Duration::from_secs(30));
    let order = Arc::new(Mutex::new(Vec::new()));
    let mut answers = Vec::new();

    for (index, cancelled) in [(0, false), (1, true), (2, false)] {
        let order = Arc::clone(&order);
        let (queued, answer) = job(
            move || {
                order.lock().expect("no test thread panics holding it").push(index);
                thread::sleep(Duration::from_millis(50));
                CallToolResult::success(vec![ContentBlock::text(format!("call {index}"))])
            },
            cancelled,
        );

        sender.send(queued).expect("the worker takes calls");
        answers.push(answer);
    }

    drop(sender);
    started.join().expect("the worker ends when the queue closes");

    let said: Vec<Option<String>> = answers
        .into_iter()
        .map(|answer| answer.blocking_recv().ok().map(|answer| text(&answer).to_owned()))
        .collect();

    assert_eq!(said, [Some("call 0".to_owned()), None, Some("call 2".to_owned())]);
    assert_eq!(*order.lock().expect("no thread holds it"), [0, 2]);
}

#[test]
fn a_fault_in_a_call_is_its_answer_and_the_next_call_runs() {
    let (sender, started) = worker(Duration::from_secs(30));
    let (faulty, fault) = job(|| panic!("the reading broke"), false);
    let (next, answer) = job(|| CallToolResult::success(vec![ContentBlock::text("next")]), false);

    sender.send(faulty).expect("the worker takes calls");
    sender.send(next).expect("the worker takes calls");
    drop(sender);
    started.join().expect("the worker ends when the queue closes");

    let fault = fault.blocking_recv().expect("the faulty call is answered");

    assert_eq!(fault.is_error, Some(true));
    assert_eq!(
        text(&fault),
        "yak-analyzer: a fault in the analyzer itself, not in the project: the reading broke"
    );
    assert_eq!(
        text(&answer.blocking_recv().expect("the next call is answered")),
        "next"
    );
}

#[test]
fn a_call_over_its_time_is_answered_and_left_and_a_second_while_it_runs_ends_the_server() {
    let before = OVERRUNS.load(Ordering::SeqCst);
    let (sender, started) = worker(Duration::from_millis(100));
    let (slow, over) = job(
        || {
            thread::sleep(Duration::from_secs(2));
            CallToolResult::success(vec![ContentBlock::text("late")])
        },
        false,
    );
    let (quick, answer) = job(|| CallToolResult::success(vec![ContentBlock::text("quick")]), false);
    let (second, second_over) = job(
        || {
            thread::sleep(Duration::from_secs(2));
            CallToolResult::success(vec![ContentBlock::text("late too")])
        },
        false,
    );
    let begun = Instant::now();

    sender.send(slow).expect("the worker takes calls");
    sender.send(quick).expect("the worker takes calls");
    sender.send(second).expect("the worker takes calls");
    drop(sender);
    started.join().expect("the worker ends when the queue closes");

    let over = over.blocking_recv().expect("the slow call is answered");

    assert_eq!(over.is_error, Some(true));
    assert_eq!(text(&over), "yak-analyzer: over its time; narrow it");
    assert_eq!(
        text(&answer.blocking_recv().expect("the quick call is answered")),
        "quick"
    );
    assert_eq!(
        text(&second_over.blocking_recv().expect("the second slow call is answered")),
        "yak-analyzer: over its time; narrow it"
    );
    assert!(begun.elapsed() < Duration::from_secs(2), "{:?}", begun.elapsed());
    assert_eq!(OVERRUNS.load(Ordering::SeqCst), before + 1);
}

#[test]
fn a_call_still_waiting_when_the_server_ends_is_dropped() {
    let (sender, jobs) = mpsc::channel();
    let closing = AtomicBool::new(true);
    let (waiting, answer) = job(|| CallToolResult::success(vec![ContentBlock::text("ran")]), false);

    sender.send(waiting).expect("the queue is open");
    drop(sender);
    work(&jobs, Duration::from_secs(30), &closing, counted);

    assert!(answer.blocking_recv().is_err());
}
