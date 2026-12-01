// SPDX-License-Identifier: GPL-3.0-or-later

//! The process-wide Tokio runtime.

use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::{Builder, Handle, Runtime as TokioRuntime};
use tokio::task::JoinHandle;

/// Number of worker threads.
const WORKER_THREADS: usize = 2;

/// Name of the worker threads.
const THREAD_NAME: &str = "telegraph-tokio";

static GLOBAL: OnceLock<Runtime> = OnceLock::new();

/// Tokio multi-thread runtime for all `TDLib` work.
#[derive(Debug)]
pub struct Runtime {
    inner: TokioRuntime,
}

impl Runtime {
    /// Returns the runtime of the process. The first call creates it.
    ///
    /// # Panics
    ///
    /// Panics if the operating system cannot create the worker threads.
    #[must_use]
    pub fn global() -> &'static Self {
        GLOBAL.get_or_init(|| {
            let inner = Builder::new_multi_thread()
                .worker_threads(WORKER_THREADS)
                .thread_name(THREAD_NAME)
                .enable_time()
                .build()
                .expect("internal error: cannot start the Tokio runtime");
            Self { inner }
        })
    }

    /// Runs the future on the runtime. Await the result from any executor.
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.inner.spawn(future)
    }

    /// Returns a handle to the runtime.
    #[must_use]
    pub fn handle(&self) -> &Handle {
        self.inner.handle()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_returns_the_same_runtime() {
        assert!(std::ptr::eq(Runtime::global(), Runtime::global()));
    }

    #[test]
    fn spawn_runs_future_on_named_thread() {
        let name = Runtime::global().handle().block_on(async {
            Runtime::global()
                .spawn(async { std::thread::current().name().map(str::to_owned) })
                .await
                .unwrap()
        });
        assert_eq!(name.as_deref(), Some(THREAD_NAME));
    }
}
