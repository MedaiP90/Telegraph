// SPDX-License-Identifier: GPL-3.0-or-later

//! Receive loop: reads `TDLib` updates and sends each one to its client.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::thread;

use async_channel::{Receiver, Sender};
use tdlib_rs::enums::{AuthorizationState, Update};

/// Name of the thread that calls `tdlib_rs::receive()`.
const RECEIVE_THREAD_NAME: &str = "telegraph-tdlib-receive";

static GLOBAL: OnceLock<Router> = OnceLock::new();

/// Maps `TDLib` client IDs to update channels.
///
/// The receive thread runs while at least one client is registered.
/// A client leaves the router when it reaches `authorizationStateClosed`.
#[derive(Debug, Default)]
pub(crate) struct Router {
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    routes: HashMap<i32, Sender<Update>>,
    receiving: bool,
}

impl Router {
    /// Returns the router of the process.
    pub(crate) fn global() -> &'static Self {
        GLOBAL.get_or_init(Self::default)
    }

    /// Adds a client and starts the receive thread if it is not running.
    ///
    /// Call it before the first request of the client, so no update is lost.
    pub(crate) fn register(&'static self, client_id: i32) -> Receiver<Update> {
        let (receiver, must_start) = {
            let mut state = self.lock();
            let receiver = state.add_route(client_id);
            let must_start = !state.receiving;
            state.receiving = true;
            (receiver, must_start)
        };
        if must_start {
            self.start_receive_thread();
        }
        receiver
    }

    /// Sends the update to the client. Unknown clients are logged and skipped.
    fn route(&self, client_id: i32, update: Update) {
        let closed = is_closed(&update);
        let mut state = self.lock();
        let Some(sender) = state.routes.get(&client_id) else {
            tracing::debug!(client_id, "dropped update of unknown client");
            return;
        };
        if sender.try_send(update).is_err() {
            tracing::debug!(client_id, "update receiver is gone: removing the client");
            state.routes.remove(&client_id);
        } else if closed {
            tracing::debug!(client_id, "client closed: removing it from the router");
            state.routes.remove(&client_id);
        }
    }

    fn start_receive_thread(&'static self) {
        thread::Builder::new()
            .name(RECEIVE_THREAD_NAME.to_owned())
            .spawn(move || self.receive_loop())
            .expect("internal error: cannot start the TDLib receive thread");
    }

    /// Blocks on `TDLib` until no client is left.
    fn receive_loop(&self) {
        while self.keep_receiving() {
            // `receive` returns `None` on timeout and after it handles a response.
            if let Some((update, client_id)) = tdlib_rs::receive() {
                self.route(client_id, update);
            }
        }
    }

    /// Tells if the loop must go on. Marks the loop as stopped when it must not.
    fn keep_receiving(&self) -> bool {
        let mut state = self.lock();
        if state.routes.is_empty() {
            state.receiving = false;
        }
        state.receiving
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .expect("internal error: router lock is poisoned")
    }
}

impl State {
    /// Creates the channel of a client. Updates never block the receive thread.
    fn add_route(&mut self, client_id: i32) -> Receiver<Update> {
        let (sender, receiver) = async_channel::unbounded();
        self.routes.insert(client_id, sender);
        receiver
    }
}

fn is_closed(update: &Update) -> bool {
    matches!(
        update,
        Update::AuthorizationState(change)
            if matches!(change.authorization_state, AuthorizationState::Closed)
    )
}

#[cfg(test)]
mod tests {
    use tdlib_rs::types::UpdateAuthorizationState;

    use super::*;

    fn authorization_update(authorization_state: AuthorizationState) -> Update {
        Update::AuthorizationState(UpdateAuthorizationState {
            authorization_state,
        })
    }

    fn router_with_client(client_id: i32) -> (Router, Receiver<Update>) {
        let router = Router::default();
        let receiver = router.lock().add_route(client_id);
        (router, receiver)
    }

    #[test]
    fn route_delivers_update_to_matching_client() {
        let (router, receiver) = router_with_client(7);
        router.route(
            7,
            authorization_update(AuthorizationState::WaitTdlibParameters),
        );
        let update = receiver.try_recv().unwrap();
        assert!(matches!(
            update,
            Update::AuthorizationState(change)
                if matches!(change.authorization_state, AuthorizationState::WaitTdlibParameters)
        ));
    }

    #[test]
    fn route_drops_update_of_unknown_client() {
        let (router, receiver) = router_with_client(7);
        router.route(
            8,
            authorization_update(AuthorizationState::WaitTdlibParameters),
        );
        assert!(receiver.try_recv().is_err());
        assert_eq!(router.lock().routes.len(), 1);
    }

    #[test]
    fn route_removes_client_after_closed_update() {
        let (router, receiver) = router_with_client(7);
        router.route(7, authorization_update(AuthorizationState::Closed));
        assert!(receiver.try_recv().is_ok());
        assert!(router.lock().routes.is_empty());
        assert!(receiver.is_closed());
    }

    #[test]
    fn route_removes_client_whose_receiver_is_dropped() {
        let (router, receiver) = router_with_client(7);
        drop(receiver);
        router.route(
            7,
            authorization_update(AuthorizationState::WaitTdlibParameters),
        );
        assert!(router.lock().routes.is_empty());
    }

    #[test]
    fn keep_receiving_stops_when_no_client_is_left() {
        let (router, _receiver) = router_with_client(7);
        router.lock().receiving = true;
        assert!(router.keep_receiving());
        router.lock().routes.clear();
        assert!(!router.keep_receiving());
        assert!(!router.lock().receiving);
    }
}
