// membership_allocation_module_client.rs: typed consumer client for module membership_allocation_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of membership_allocation_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::membership_allocation_module_types as t__;
use ::logos_sdk as sdk__;

/// Typed consumer client over a materialized [`sdk__::consumer::Route`].
#[derive(Clone, Debug)]
pub struct Client {
    route: sdk__::consumer::Route,
}

#[rustfmt::skip]
impl Client {
    /// Wraps a materialized route.
    pub fn new(route: sdk__::consumer::Route) -> Self { Self { route } }

    /// Borrows the underlying route handle.
    pub fn route(&self) -> &sdk__::consumer::Route { &self.route }

    /// Blocking call to `peer_id` (`membership_allocation.peer_id`).
    pub fn peer_id(&self, request: &t__::membership_allocation::PeerIdRequest) -> ::core::result::Result<t__::membership_allocation::PeerIdResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::membership_allocation::PeerIdRequest, t__::membership_allocation::PeerIdResponse>("peer_id", request, false, false)
    }

    /// Asynchronous future call to `peer_id` (`membership_allocation.peer_id`).
    pub fn peer_id_async(&self, request: &t__::membership_allocation::PeerIdRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::membership_allocation::PeerIdResponse> {
        self.route.call_async_typed::<t__::membership_allocation::PeerIdRequest, t__::membership_allocation::PeerIdResponse>("peer_id", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `peer_id` (`membership_allocation.peer_id`).
    pub fn prepare_peer_id(&self, request: &t__::membership_allocation::PeerIdRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::membership_allocation::PeerIdResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::membership_allocation::PeerIdRequest, t__::membership_allocation::PeerIdResponse>("peer_id", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `serve` (`membership_allocation.serve`).
    pub fn serve(&self, request: &t__::membership_allocation::ServeRequest) -> ::core::result::Result<t__::membership_allocation::ServeResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::membership_allocation::ServeRequest, t__::membership_allocation::ServeResponse>("serve", request, false, false)
    }

    /// Asynchronous future call to `serve` (`membership_allocation.serve`).
    pub fn serve_async(&self, request: &t__::membership_allocation::ServeRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::membership_allocation::ServeResponse> {
        self.route.call_async_typed::<t__::membership_allocation::ServeRequest, t__::membership_allocation::ServeResponse>("serve", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `serve` (`membership_allocation.serve`).
    pub fn prepare_serve(&self, request: &t__::membership_allocation::ServeRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::membership_allocation::ServeResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::membership_allocation::ServeRequest, t__::membership_allocation::ServeResponse>("serve", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `status` (`membership_allocation.status`).
    pub fn status(&self, request: &t__::membership_allocation::StatusRequest) -> ::core::result::Result<t__::membership_allocation::StatusResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::membership_allocation::StatusRequest, t__::membership_allocation::StatusResponse>("status", request, false, false)
    }

    /// Asynchronous future call to `status` (`membership_allocation.status`).
    pub fn status_async(&self, request: &t__::membership_allocation::StatusRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::membership_allocation::StatusResponse> {
        self.route.call_async_typed::<t__::membership_allocation::StatusRequest, t__::membership_allocation::StatusResponse>("status", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `status` (`membership_allocation.status`).
    pub fn prepare_status(&self, request: &t__::membership_allocation::StatusRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::membership_allocation::StatusResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::membership_allocation::StatusRequest, t__::membership_allocation::StatusResponse>("status", request, timeout_ms, false, false, on_done)
    }

}
