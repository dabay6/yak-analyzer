//! The `serve` command: an MCP server over standard input and output whose tools answer what the
//! commands print, about any of the repository's checkouts (MCP server spec SRV-1 to SRV-10).

mod checkout;
mod cut;
mod tools;
mod worker;

use std::future::{self, Future};
use std::path::{Path, PathBuf};
use std::process::{self, ExitCode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, ListToolsResult,
    PaginatedRequestParams, ProtocolVersion, ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::transport::stdio;
use rmcp::{ErrorData, RoleServer, ServerHandler, serve_server};
use tokio::sync::oneshot;

use crate::stop;
use worker::Job;

/// How long a call may run before it is answered as over its time (spec SRV-6a).
const LIMIT: Duration = Duration::from_secs(120);

/// Serves until standard input closes, and returns the exit code: 0 then, and 1 after a second call
/// over its time, which ends the process from the worker (spec SRV-6a, SRV-10).
pub fn run(hand_off: Option<PathBuf>) -> ExitCode {
    let (sender, jobs) = mpsc::channel();
    let closing = Arc::new(AtomicBool::new(false));
    let worker = {
        let closing = Arc::clone(&closing);

        thread::Builder::new()
            .name("calls".to_owned())
            .spawn(move || worker::work(&jobs, LIMIT, &closing, overran))
    };
    let Ok(worker) = worker else {
        eprintln!(
            "{}",
            stop::line("a fault in the analyzer itself, not in the project: no thread for the calls")
        );

        return ExitCode::from(stop::FAULT);
    };
    let handler = Server {
        hand_off: hand_off.map(Arc::from),
        jobs: Arc::new(Mutex::new(Some(sender))),
    };
    let jobs = Arc::clone(&handler.jobs);
    let ended = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .map(|runtime| {
            let ended = runtime.block_on(async {
                match serve_server(handler, stdio()).await {
                    Ok(running) => running.waiting().await.is_ok(),
                    // Standard input ended, or broke, before the handshake: nothing is left to answer.
                    Err(_) => true,
                }
            });

            // The read of standard input that tokio runs on a thread of its own cannot be stopped; it is not
            // waited for.
            runtime.shutdown_background();
            ended
        });

    // Waiting calls are dropped, and the call running ends or reaches its time (spec SRV-10).
    closing.store(true, Ordering::SeqCst);
    jobs.lock().unwrap_or_else(PoisonError::into_inner).take();

    let joined = worker.join().is_ok();

    if matches!(ended, Ok(true)) && joined {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(stop::FAULT)
    }
}

/// Ends the server after a second call over its time while the first's thread still runs, with one
/// line on standard error (spec SRV-6a).
fn overran() {
    eprintln!(
        "{}",
        stop::line(
            "two calls ran over their time, and the first is still running; the server ends so that a host sees \
             it has stopped, and starts it again"
        )
    );
    process::exit(i32::from(stop::STOPPED));
}

/// The server: the hand-off file it was started with, and the queue of calls (spec SRV-6).
#[derive(Clone)]
struct Server {
    /// The hand-off file, where the server was started with one; read afresh at each call (spec SRV-7).
    hand_off: Option<Arc<Path>>,
    /// The queue the worker takes calls from, until the server ends and takes it away.
    jobs: Arc<Mutex<Option<Sender<Job>>>>,
}

impl ServerHandler for Server {
    /// The tools capability alone, with the binary's name and version, and the newest protocol version
    /// the server serves stated outright (spec SRV-2, SRV-3).
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("yak-analyzer", env!("CARGO_PKG_VERSION")))
            .with_protocol_version(ProtocolVersion::V_2026_07_28)
    }

    /// Every tool, answered at once, without reading anything (spec SRV-5).
    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
        future::ready(Ok(ListToolsResult::with_all_items(tools::listed())))
    }

    /// Queues the call for the worker and waits for its answer. A tool the server does not offer is
    /// refused as invalid params (spec ANS-4).
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let Some(tool) = tools::named(&request.name) else {
            return Err(ErrorData::invalid_params(
                format!("there is no tool `{}`; the tools are {}", request.name, tools::names()),
                None,
            ));
        };
        let hand_off = self.hand_off.clone();
        let arguments = request.arguments.unwrap_or_default();
        let cancelled = context.ct.clone();
        let (reply, answer) = oneshot::channel();
        let job = Job {
            call: Box::new(move || tools::answer(tool, hand_off.as_deref(), &arguments)),
            cancelled: Box::new(move || cancelled.is_cancelled()),
            over_time: tools::over_time(tool),
            reply,
        };
        let queued = self
            .jobs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|jobs| jobs.send(job).is_ok());

        if !queued {
            return Ok(refusal("the server is ending; start it again").into());
        }

        // A call skipped as cancelled, or dropped as the server ends, has no answer to send.
        Ok(answer
            .await
            .unwrap_or_else(|_| refusal("the call was cancelled, or the server is ending"))
            .into())
    }
}

/// A tool result that is an error, with the one line given (spec ANS-4).
fn refusal(text: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(stop::line(text))])
}
