// lez_rln_module_client.rs: typed consumer client for module lez_rln_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of lez_rln_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::lez_rln_module_types as t__;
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

    /// Blocking call to `check_registry` (`lez_rln.check_registry`).
    pub fn check_registry(&self, request: &t__::lez_rln::CheckRegistryRequest) -> ::core::result::Result<t__::lez_rln::CheckRegistryResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::CheckRegistryRequest, t__::lez_rln::CheckRegistryResponse>("check_registry", request, false, false)
    }

    /// Asynchronous future call to `check_registry` (`lez_rln.check_registry`).
    pub fn check_registry_async(&self, request: &t__::lez_rln::CheckRegistryRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::CheckRegistryResponse> {
        self.route.call_async_typed::<t__::lez_rln::CheckRegistryRequest, t__::lez_rln::CheckRegistryResponse>("check_registry", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `check_registry` (`lez_rln.check_registry`).
    pub fn prepare_check_registry(&self, request: &t__::lez_rln::CheckRegistryRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::CheckRegistryResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::CheckRegistryRequest, t__::lez_rln::CheckRegistryResponse>("check_registry", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_fee_state` (`lez_rln.get_fee_state`).
    pub fn get_fee_state(&self, request: &t__::lez_rln::GetFeeStateRequest) -> ::core::result::Result<t__::lez_rln::GetFeeStateResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::GetFeeStateRequest, t__::lez_rln::GetFeeStateResponse>("get_fee_state", request, false, false)
    }

    /// Asynchronous future call to `get_fee_state` (`lez_rln.get_fee_state`).
    pub fn get_fee_state_async(&self, request: &t__::lez_rln::GetFeeStateRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetFeeStateResponse> {
        self.route.call_async_typed::<t__::lez_rln::GetFeeStateRequest, t__::lez_rln::GetFeeStateResponse>("get_fee_state", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_fee_state` (`lez_rln.get_fee_state`).
    pub fn prepare_get_fee_state(&self, request: &t__::lez_rln::GetFeeStateRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetFeeStateResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::GetFeeStateRequest, t__::lez_rln::GetFeeStateResponse>("get_fee_state", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_membership` (`lez_rln.get_membership`).
    pub fn get_membership(&self, request: &t__::lez_rln::GetMembershipRequest) -> ::core::result::Result<t__::lez_rln::GetMembershipResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::GetMembershipRequest, t__::lez_rln::GetMembershipResponse>("get_membership", request, false, false)
    }

    /// Asynchronous future call to `get_membership` (`lez_rln.get_membership`).
    pub fn get_membership_async(&self, request: &t__::lez_rln::GetMembershipRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetMembershipResponse> {
        self.route.call_async_typed::<t__::lez_rln::GetMembershipRequest, t__::lez_rln::GetMembershipResponse>("get_membership", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_membership` (`lez_rln.get_membership`).
    pub fn prepare_get_membership(&self, request: &t__::lez_rln::GetMembershipRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetMembershipResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::GetMembershipRequest, t__::lez_rln::GetMembershipResponse>("get_membership", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_merkle_proofs` (`lez_rln.get_merkle_proofs`).
    pub fn get_merkle_proofs(&self, request: &t__::lez_rln::GetMerkleProofsRequest) -> ::core::result::Result<t__::lez_rln::GetMerkleProofsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::GetMerkleProofsRequest, t__::lez_rln::GetMerkleProofsResponse>("get_merkle_proofs", request, false, false)
    }

    /// Asynchronous future call to `get_merkle_proofs` (`lez_rln.get_merkle_proofs`).
    pub fn get_merkle_proofs_async(&self, request: &t__::lez_rln::GetMerkleProofsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetMerkleProofsResponse> {
        self.route.call_async_typed::<t__::lez_rln::GetMerkleProofsRequest, t__::lez_rln::GetMerkleProofsResponse>("get_merkle_proofs", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_merkle_proofs` (`lez_rln.get_merkle_proofs`).
    pub fn prepare_get_merkle_proofs(&self, request: &t__::lez_rln::GetMerkleProofsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetMerkleProofsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::GetMerkleProofsRequest, t__::lez_rln::GetMerkleProofsResponse>("get_merkle_proofs", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_native_balance` (`lez_rln.get_native_balance`).
    pub fn get_native_balance(&self, request: &t__::lez_rln::GetNativeBalanceRequest) -> ::core::result::Result<t__::lez_rln::GetNativeBalanceResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::GetNativeBalanceRequest, t__::lez_rln::GetNativeBalanceResponse>("get_native_balance", request, false, false)
    }

    /// Asynchronous future call to `get_native_balance` (`lez_rln.get_native_balance`).
    pub fn get_native_balance_async(&self, request: &t__::lez_rln::GetNativeBalanceRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetNativeBalanceResponse> {
        self.route.call_async_typed::<t__::lez_rln::GetNativeBalanceRequest, t__::lez_rln::GetNativeBalanceResponse>("get_native_balance", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_native_balance` (`lez_rln.get_native_balance`).
    pub fn prepare_get_native_balance(&self, request: &t__::lez_rln::GetNativeBalanceRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetNativeBalanceResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::GetNativeBalanceRequest, t__::lez_rln::GetNativeBalanceResponse>("get_native_balance", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_registry_bounds` (`lez_rln.get_registry_bounds`).
    pub fn get_registry_bounds(&self, request: &t__::lez_rln::GetRegistryBoundsRequest) -> ::core::result::Result<t__::lez_rln::GetRegistryBoundsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::GetRegistryBoundsRequest, t__::lez_rln::GetRegistryBoundsResponse>("get_registry_bounds", request, false, false)
    }

    /// Asynchronous future call to `get_registry_bounds` (`lez_rln.get_registry_bounds`).
    pub fn get_registry_bounds_async(&self, request: &t__::lez_rln::GetRegistryBoundsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetRegistryBoundsResponse> {
        self.route.call_async_typed::<t__::lez_rln::GetRegistryBoundsRequest, t__::lez_rln::GetRegistryBoundsResponse>("get_registry_bounds", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_registry_bounds` (`lez_rln.get_registry_bounds`).
    pub fn prepare_get_registry_bounds(&self, request: &t__::lez_rln::GetRegistryBoundsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetRegistryBoundsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::GetRegistryBoundsRequest, t__::lez_rln::GetRegistryBoundsResponse>("get_registry_bounds", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_valid_roots` (`lez_rln.get_valid_roots`).
    pub fn get_valid_roots(&self, request: &t__::lez_rln::GetValidRootsRequest) -> ::core::result::Result<t__::lez_rln::GetValidRootsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::GetValidRootsRequest, t__::lez_rln::GetValidRootsResponse>("get_valid_roots", request, false, false)
    }

    /// Asynchronous future call to `get_valid_roots` (`lez_rln.get_valid_roots`).
    pub fn get_valid_roots_async(&self, request: &t__::lez_rln::GetValidRootsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetValidRootsResponse> {
        self.route.call_async_typed::<t__::lez_rln::GetValidRootsRequest, t__::lez_rln::GetValidRootsResponse>("get_valid_roots", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_valid_roots` (`lez_rln.get_valid_roots`).
    pub fn prepare_get_valid_roots(&self, request: &t__::lez_rln::GetValidRootsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetValidRootsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::GetValidRootsRequest, t__::lez_rln::GetValidRootsResponse>("get_valid_roots", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `register_member` (`lez_rln.register_member`).
    pub fn register_member(&self, request: &t__::lez_rln::RegisterMemberRequest) -> ::core::result::Result<t__::lez_rln::RegisterMemberResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::RegisterMemberRequest, t__::lez_rln::RegisterMemberResponse>("register_member", request, false, false)
    }

    /// Asynchronous future call to `register_member` (`lez_rln.register_member`).
    pub fn register_member_async(&self, request: &t__::lez_rln::RegisterMemberRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::RegisterMemberResponse> {
        self.route.call_async_typed::<t__::lez_rln::RegisterMemberRequest, t__::lez_rln::RegisterMemberResponse>("register_member", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `register_member` (`lez_rln.register_member`).
    pub fn prepare_register_member(&self, request: &t__::lez_rln::RegisterMemberRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::RegisterMemberResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::RegisterMemberRequest, t__::lez_rln::RegisterMemberResponse>("register_member", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `use_network` (`lez_rln.use_network`).
    pub fn use_network(&self, request: &t__::lez_rln::UseNetworkRequest) -> ::core::result::Result<t__::lez_rln::UseNetworkResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::UseNetworkRequest, t__::lez_rln::UseNetworkResponse>("use_network", request, false, false)
    }

    /// Asynchronous future call to `use_network` (`lez_rln.use_network`).
    pub fn use_network_async(&self, request: &t__::lez_rln::UseNetworkRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::UseNetworkResponse> {
        self.route.call_async_typed::<t__::lez_rln::UseNetworkRequest, t__::lez_rln::UseNetworkResponse>("use_network", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `use_network` (`lez_rln.use_network`).
    pub fn prepare_use_network(&self, request: &t__::lez_rln::UseNetworkRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::UseNetworkResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::UseNetworkRequest, t__::lez_rln::UseNetworkResponse>("use_network", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `wallet_status` (`lez_rln.wallet_status`).
    pub fn wallet_status(&self, request: &t__::lez_rln::WalletStatusRequest) -> ::core::result::Result<t__::lez_rln::WalletStatusResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::lez_rln::WalletStatusRequest, t__::lez_rln::WalletStatusResponse>("wallet_status", request, false, false)
    }

    /// Asynchronous future call to `wallet_status` (`lez_rln.wallet_status`).
    pub fn wallet_status_async(&self, request: &t__::lez_rln::WalletStatusRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::WalletStatusResponse> {
        self.route.call_async_typed::<t__::lez_rln::WalletStatusRequest, t__::lez_rln::WalletStatusResponse>("wallet_status", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `wallet_status` (`lez_rln.wallet_status`).
    pub fn prepare_wallet_status(&self, request: &t__::lez_rln::WalletStatusRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::WalletStatusResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::lez_rln::WalletStatusRequest, t__::lez_rln::WalletStatusResponse>("wallet_status", request, timeout_ms, false, false, on_done)
    }

}
