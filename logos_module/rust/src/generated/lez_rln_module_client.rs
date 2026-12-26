// lez_rln_module_client.rs: typed consumer client for module lez_rln_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of lez_rln_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::lez_rln_module_types as t__;
use ::logos_sdk as sdk__;

/// The contract's schema root: a route or a lease is asked for by it.
#[rustfmt::skip]
pub const CONTRACT_ROOT: [u8; 32] = [0x06, 0xb2, 0x80, 0x59, 0x38, 0x3f, 0xcd, 0xde, 0x7c, 0x29, 0x84, 0xb9, 0x45, 0xeb, 0x73, 0xf7, 0x63, 0x9e, 0x7e, 0x2e, 0xfe, 0x6f, 0x7f, 0x70, 0x55, 0xf6, 0xce, 0x0f, 0xe9, 0x73, 0xb8, 0x6c];

/// [SPEC INTERFACE §5.1] The `logos.schema_response` that a route to the contract carries.
#[rustfmt::skip]
pub const SCHEMA_RESPONSE: &[u8] = b"\xa3fschemay\x1a\x13; -- metadata --\n\
    _module = \"lez_rln_module\"\n\
    \n\
    ; lez_rln_module v1: logos-lez-rln-module\'s crate (liblogos_lez_rln_module 5.1.0, unchanged)\n\
    ; as a confined kit module over lcn-rust-shim (plan \xc2\xa73.2, \xc2\xa73.4, \xc2\xa73.8; DECISIONS G539-G543).\n\
    ; It is the RLN registry\'s chain access: registry reads, the Register transaction and the\n\
    ; wallet that pays for it, against one LEZ sequencer. It links LEZ v0.3.1\'s `wallet_ffi`.\n\
    ; The wallet comes up in `_init` from the typed configuration\n\
    ; (lez_rln_module_configuration.cddl); there is no `start` or `stop` method.\n\
    ;\n\
    ; Methods follow the crate\'s contract one for one (liblogos_lez_rln_module.lidl at\n\
    ; logos-rln-modules d9f8b3d5), with the same names and arguments.\n\
    ;\n\
    ; Results (Q3 (a), the owner\'s answer; G540, G541): every response is\n\
    ; `{ value: <text> } / { failure: lez_rln.failure }`. `value` is the crate\'s own JSON text,\n\
    ; unchanged, in the dialect the `.lidl` at d9f8b3d5 documents above each method (the\n\
    ; dialect is pinned to that revision). Four conditions hold:\n\
    ; 1. every `value` has the size bound its method states, and a reply beyond it answers\n\
    ;    `too-large`;\n\
    ; 2. failures are typed, so no caller parses the text to learn of an error;\n\
    ; 3. the crate\'s empty reply (its error answer) is `failed`, and `register_member`\'s\n\
    ;    refusal object `{\"error\":\"<kind>: <reason>\"}` is the failure code of that kind;\n\
    ; 4. a `value` is always one JSON document (an object, or an array for\n\
    ;    `get_merkle_proofs`); a reply that is not answers `failed`.\n\
    ;\n\
    ; The crate logs why it failed to standard error; `detail` carries what the reply says, if\n\
    ; anything. Every method can answer `stopping` (the instance\'s destroy has begun) and\n\
    ; `failed`; each lists the other codes it can give.\n\
    ;\n\
    ; Calls are one Request and its delayed final Response, under `_MODULE_async_api` (G100).\n\
    ; The crate blocks: a chain read waits up to 30 s for the wallet\'s bring-up, then reads the\n\
    ; sequencer; `register_member` submits a transaction and returns without waiting for it to\n\
    ; be confirmed. The module\'s own deadline is the crate\'s; a caller picks its own.\n\
    ;\n\
    ; Readiness: `wallet_status`\'s `state` (\"pending\", \"ready\", \"failed\"). Every chain-facing\n\
    ; method answers `failed` until it is \"ready\".\n\
    \n\
    ; -- common types --\n\
    \n\
    lez_rln.failure = {\n\
    \x20 code: lez_rln.failure_code,\n\
    \x20 ? detail: tstr .size (1..256),\n\
    }\n\
    \n\
    ; `invalid-commitment`, `invalid-rate-limit`, `registry-full`, `tree-full` and\n\
    ; `insufficient-balance` are `register_member`\'s refusals (the crate\'s kinds since 5.1.0).\n\
    lez_rln.failure_code =\n\
    \x20 \"failed\" /\n\
    \x20 \"too-large\" /\n\
    \x20 \"stopping\" /\n\
    \x20 \"invalid-commitment\" /\n\
    \x20 \"invalid-rate-limit\" /\n\
    \x20 \"registry-full\" /\n\
    \x20 \"tree-full\" /\n\
    \x20 \"insufficient-balance\"\n\
    \n\
    ; A 32-byte account id as 64 lowercase hex characters or base58, as the crate takes it.\n\
    lez_rln.account_ref = tstr .size (0..128)\n\
    \n\
    ; -- registry reads --\n\
    \n\
    ; `{\"depth\":N,\"valid_roots\":[\xe2\x80\xa6]}`: the tree\'s depth and its roots (current and history), each\n\
    ; 64 lowercase hex characters.\n\
    lez_rln.get_valid_roots_request = {\n\
    \x20 rln_account_id_hex: lez_rln.account_ref,\n\
    }\n\
    \n\
    lez_rln.get_valid_roots_response =\n\
    \x20 { value: tstr .size (1..65536) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; `leaf_indices_json` is a JSON array of leaf indices. A JSON array of proof objects, each\n\
    ; with its `valid_roots`, from one tree snapshot; `[]` for an empty list.\n\
    lez_rln.get_merkle_proofs_request = {\n\
    \x20 config_account_id: lez_rln.account_ref,\n\
    \x20 leaf_indices_json: tstr .size (2..65536),\n\
    }\n\
    \n\
    lez_rln.get_merkle_proofs_response =\n\
    \x20 { value: tstr .size (1..4194304) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; Live native balance: `{\"account\":hex64,\"balance\":\"<decimal>\"}`. \"\" for `account_id` is the\n\
    ; module\'s own payer. Never a zero for an unreachable sequencer: that is `failed`.\n\
    lez_rln.get_native_balance_request = {\n\
    \x20 account_id: lez_rln.account_ref,\n\
    }\n\
    \n\
    lez_rln.get_native_balance_response =\n\
    \x20 { value: tstr .size (1..4096) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; `{\"registered\":false}`, or the membership and its lifecycle state from the chain\'s clock\n\
    ; (`\"state\":\"active\"|\"grace_period\"|\"expired\"`).\n\
    lez_rln.get_membership_request = {\n\
    \x20 config_account_id: lez_rln.account_ref,\n\
    \x20 id_commitment_hex: tstr .size (0..128),\n\
    }\n\
    \n\
    lez_rln.get_membership_response =\n\
    \x20 { value: tstr .size (1..4096) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; The registry\'s registration bounds and price (`price_per_unit` a decimal string).\n\
    lez_rln.get_registry_bounds_request = {\n\
    \x20 config_account_id: lez_rln.account_ref,\n\
    }\n\
    \n\
    lez_rln.get_registry_bounds_response =\n\
    \x20 { value: tstr .size (1..4096) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; -- registration --\n\
    \n\
    ; Idempotent registration: `{\"already_registered\":true,\"leaf_index\":N}`, or the submitted\n\
    ; transaction `{\"leaf_index\":N,\"pending\":true,\"tx_result\":\xe2\x80\xa6}`, not waited for. \"\" for\n\
    ; `payer_account_id` is the module\'s own payer. Codes: the five refusals.\n\
    ; Registrations are serialized, since every one\'s fee is paid by the module\'s own payer, and\n\
    ; a call may wait up to 150 s for an earlier one (DECISIONS G652-G655).\n\
    lez_rln.register_member_request = {\n\
    \x20 config_account_id: lez_rln.account_ref,\n\
    \x20 payer_account_id: lez_rln.account_ref,\n\
    \x20 id_commitment_hex: tstr .size (0..128),\n\
    \x20 rate_limit: int64,\n\
    }\n\
    \n\
    lez_rln.register_member_response =\n\
    \x20 { value: tstr .size (1..16384) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; -- the wallet and its network --\n\
    \n\
    ; `{\"detail\":s,\"network\":s,\"payer\":hex64,\"ready\":b,\"state\":\"pending\"|\"ready\"|\"failed\"}`.\n\
    ; Never touches the chain.\n\
    lez_rln.wallet_status_request = {}\n\
    \n\
    lez_rln.wallet_status_response =\n\
    \x20 { value: tstr .size (1..8192) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; Binds an unconfigured wallet home to a network of the crate\'s table by the CAIP-2\n\
    ; reference of a `logos` registry id, or checks it against the bound one:\n\
    ; `{\"accepted\":b,\"detail\":s,\"network\":s,\"retry\":b,\"source\":s}`. A refusal is in the value.\n\
    ; Never touches the chain.\n\
    lez_rln.use_network_request = {\n\
    \x20 reference: tstr .size (0..128),\n\
    }\n\
    \n\
    lez_rln.use_network_response =\n\
    \x20 { value: tstr .size (1..8192) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; The sequencer\'s head fee market, its `getFeeState` result passed through. Needs the\n\
    ; network, not the wallet.\n\
    lez_rln.get_fee_state_request = {}\n\
    \n\
    lez_rln.get_fee_state_response =\n\
    \x20 { value: tstr .size (1..16384) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    \n\
    ; Whether a registry is usable here: `{\"status\":s,\xe2\x80\xa6}` with status \"ok\", \"not_deployed\",\n\
    ; \"wrong_generation\", \"unexpected_layout\", \"network_conflict\", \"unreachable\" or \"invalid\".\n\
    ; A registry that is not usable is in the value.\n\
    lez_rln.check_registry_request = {\n\
    \x20 config_account_id: lez_rln.account_ref,\n\
    }\n\
    \n\
    lez_rln.check_registry_response =\n\
    \x20 { value: tstr .size (1..8192) } /\n\
    \x20 { failure: lez_rln.failure }\n\
    qinterface_schemas\x80rsupporting_schemas\x80";

/// [SPEC RUNTIME §9.3.12] The declaration root of method `check_registry`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_CHECK_REGISTRY: [u8; 32] = [0x58, 0x89, 0x56, 0x41, 0x08, 0xe1, 0x9e, 0x61, 0x85, 0xa8, 0x88, 0x92, 0x9d, 0xf4, 0x13, 0xf5, 0x55, 0x37, 0xce, 0xa9, 0xf0, 0xcf, 0x8d, 0x6f, 0xa2, 0xcf, 0xf2, 0x1d, 0xd1, 0xad, 0xa2, 0xb7];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `get_fee_state`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_GET_FEE_STATE: [u8; 32] = [0x5a, 0x5c, 0xdc, 0xc0, 0x1d, 0xbc, 0x85, 0xe0, 0xd5, 0x99, 0xd1, 0x72, 0xda, 0x54, 0xc2, 0x3e, 0xe4, 0x9a, 0xb3, 0x85, 0xb1, 0xa6, 0x4a, 0x2c, 0x09, 0xaf, 0x83, 0xe0, 0x17, 0x31, 0xc5, 0x6a];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `get_membership`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_GET_MEMBERSHIP: [u8; 32] = [0x98, 0x68, 0x72, 0x4f, 0x8d, 0xd2, 0x6d, 0x37, 0xa1, 0xce, 0x37, 0x02, 0x36, 0x4c, 0x11, 0xc0, 0x6e, 0xed, 0xb7, 0x31, 0x25, 0x23, 0x52, 0x0e, 0x8b, 0x97, 0xf2, 0xd2, 0x16, 0xb8, 0xa2, 0x16];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `get_merkle_proofs`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_GET_MERKLE_PROOFS: [u8; 32] = [0x3c, 0x83, 0x61, 0x01, 0x2d, 0x5a, 0x29, 0x81, 0x17, 0xa3, 0x68, 0x46, 0xff, 0x41, 0x51, 0xde, 0xf6, 0x4d, 0x9c, 0xda, 0x26, 0x29, 0xaf, 0x8e, 0xb7, 0x18, 0x7a, 0x55, 0xb6, 0x76, 0x6c, 0x15];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `get_native_balance`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_GET_NATIVE_BALANCE: [u8; 32] = [0x20, 0xf0, 0xa9, 0x24, 0xdc, 0x29, 0xf4, 0x8c, 0x75, 0x5e, 0x95, 0x00, 0x36, 0x80, 0x7c, 0x4d, 0xce, 0x3f, 0xae, 0x79, 0x05, 0x3f, 0xef, 0x89, 0xed, 0xca, 0x91, 0x94, 0x6b, 0x98, 0x29, 0xe9];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `get_registry_bounds`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_GET_REGISTRY_BOUNDS: [u8; 32] = [0x9c, 0xc2, 0x52, 0xde, 0x4a, 0x51, 0xf0, 0xfc, 0xf7, 0xeb, 0x88, 0x73, 0xac, 0xe4, 0x3a, 0xe1, 0xa6, 0x24, 0xef, 0x79, 0x87, 0xe3, 0x4a, 0xe2, 0xee, 0x55, 0x93, 0x17, 0x4a, 0x0e, 0x77, 0x7f];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `get_valid_roots`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_GET_VALID_ROOTS: [u8; 32] = [0xca, 0x13, 0xa7, 0x9d, 0x1b, 0x67, 0xe6, 0x99, 0x53, 0xaa, 0xdf, 0x63, 0xf4, 0x95, 0xd5, 0xe6, 0x5a, 0x4f, 0x06, 0xed, 0x45, 0x27, 0x88, 0x84, 0x11, 0x60, 0x63, 0xb0, 0x64, 0x1d, 0xa4, 0x0c];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `register_member`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_REGISTER_MEMBER: [u8; 32] = [0xd2, 0x27, 0x35, 0x38, 0x6a, 0x04, 0xe1, 0x84, 0xfc, 0xa9, 0xc1, 0x7a, 0xd1, 0xfc, 0x19, 0xfa, 0x2a, 0x27, 0x7f, 0x9a, 0x04, 0x21, 0x55, 0x67, 0xed, 0x04, 0x77, 0x9d, 0xa3, 0xc6, 0x17, 0x20];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `use_network`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_USE_NETWORK: [u8; 32] = [0x9f, 0xf2, 0x3f, 0x99, 0xcd, 0xeb, 0xc4, 0x3b, 0x41, 0x02, 0x9f, 0x36, 0x58, 0x51, 0x4b, 0x94, 0xaf, 0x78, 0x0e, 0x1a, 0xd2, 0x47, 0x5c, 0xa7, 0xb8, 0xd9, 0x2e, 0x2d, 0x73, 0xdf, 0xe1, 0x10];

/// [SPEC RUNTIME §9.3.12] The declaration root of method `wallet_status`, for a list of
/// [`sdk__::runtime_control::logos::runtime_control::RouteAccess`].
#[rustfmt::skip]
pub const METHOD_ROOT_WALLET_STATUS: [u8; 32] = [0x6b, 0x40, 0xf4, 0xe7, 0xcb, 0xf9, 0x24, 0x56, 0x91, 0x8e, 0xcf, 0x0d, 0x3b, 0xb3, 0x88, 0xd2, 0xcf, 0x03, 0xef, 0xee, 0x19, 0xe7, 0xc6, 0x7a, 0x59, 0x21, 0xc6, 0x84, 0xdf, 0x58, 0x3d, 0x28];

/// A request for a route or a lease to the contract, with access to all of it.
pub fn route_request() -> sdk__::lease::RouteRequest {
    sdk__::lease::RouteRequest::new(CONTRACT_ROOT, SCHEMA_RESPONSE)
}

/// Typed consumer client over a materialized [`sdk__::consumer::Route`], or over a
/// [`sdk__::lease::RouteLease`], which keeps the route open and makes a refused call once more.
#[derive(Clone, Debug)]
pub struct Client<T = sdk__::consumer::Route> {
    on: T,
}

impl Client {
    /// Borrows the underlying route handle.
    pub fn route(&self) -> &sdk__::consumer::Route { &self.on }
}

impl Client<sdk__::lease::RouteLease> {
    /// Borrows the underlying lease.
    pub fn lease(&self) -> &sdk__::lease::RouteLease { &self.on }
}

#[rustfmt::skip]
impl<T: sdk__::consumer::Callee> Client<T> {
    /// Over a materialized route, or a lease.
    pub fn new(on: T) -> Self { Self { on } }

    /// Blocking call to `check_registry` (`lez_rln.check_registry`).
    pub fn check_registry(&self, request: &t__::lez_rln::CheckRegistryRequest) -> ::core::result::Result<t__::lez_rln::CheckRegistryResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::CheckRegistryRequest, t__::lez_rln::CheckRegistryResponse>("check_registry", request, false, false)
    }

    /// Asynchronous future call to `check_registry` (`lez_rln.check_registry`).
    pub fn check_registry_async(&self, request: &t__::lez_rln::CheckRegistryRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::CheckRegistryResponse> {
        self.on.call_async_typed::<t__::lez_rln::CheckRegistryRequest, t__::lez_rln::CheckRegistryResponse>("check_registry", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `check_registry` (`lez_rln.check_registry`).
    pub fn prepare_check_registry(&self, request: &t__::lez_rln::CheckRegistryRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::CheckRegistryResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::CheckRegistryRequest, t__::lez_rln::CheckRegistryResponse>("check_registry", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_fee_state` (`lez_rln.get_fee_state`).
    pub fn get_fee_state(&self, request: &t__::lez_rln::GetFeeStateRequest) -> ::core::result::Result<t__::lez_rln::GetFeeStateResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::GetFeeStateRequest, t__::lez_rln::GetFeeStateResponse>("get_fee_state", request, false, false)
    }

    /// Asynchronous future call to `get_fee_state` (`lez_rln.get_fee_state`).
    pub fn get_fee_state_async(&self, request: &t__::lez_rln::GetFeeStateRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetFeeStateResponse> {
        self.on.call_async_typed::<t__::lez_rln::GetFeeStateRequest, t__::lez_rln::GetFeeStateResponse>("get_fee_state", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_fee_state` (`lez_rln.get_fee_state`).
    pub fn prepare_get_fee_state(&self, request: &t__::lez_rln::GetFeeStateRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetFeeStateResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::GetFeeStateRequest, t__::lez_rln::GetFeeStateResponse>("get_fee_state", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_membership` (`lez_rln.get_membership`).
    pub fn get_membership(&self, request: &t__::lez_rln::GetMembershipRequest) -> ::core::result::Result<t__::lez_rln::GetMembershipResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::GetMembershipRequest, t__::lez_rln::GetMembershipResponse>("get_membership", request, false, false)
    }

    /// Asynchronous future call to `get_membership` (`lez_rln.get_membership`).
    pub fn get_membership_async(&self, request: &t__::lez_rln::GetMembershipRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetMembershipResponse> {
        self.on.call_async_typed::<t__::lez_rln::GetMembershipRequest, t__::lez_rln::GetMembershipResponse>("get_membership", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_membership` (`lez_rln.get_membership`).
    pub fn prepare_get_membership(&self, request: &t__::lez_rln::GetMembershipRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetMembershipResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::GetMembershipRequest, t__::lez_rln::GetMembershipResponse>("get_membership", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_merkle_proofs` (`lez_rln.get_merkle_proofs`).
    pub fn get_merkle_proofs(&self, request: &t__::lez_rln::GetMerkleProofsRequest) -> ::core::result::Result<t__::lez_rln::GetMerkleProofsResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::GetMerkleProofsRequest, t__::lez_rln::GetMerkleProofsResponse>("get_merkle_proofs", request, false, false)
    }

    /// Asynchronous future call to `get_merkle_proofs` (`lez_rln.get_merkle_proofs`).
    pub fn get_merkle_proofs_async(&self, request: &t__::lez_rln::GetMerkleProofsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetMerkleProofsResponse> {
        self.on.call_async_typed::<t__::lez_rln::GetMerkleProofsRequest, t__::lez_rln::GetMerkleProofsResponse>("get_merkle_proofs", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_merkle_proofs` (`lez_rln.get_merkle_proofs`).
    pub fn prepare_get_merkle_proofs(&self, request: &t__::lez_rln::GetMerkleProofsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetMerkleProofsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::GetMerkleProofsRequest, t__::lez_rln::GetMerkleProofsResponse>("get_merkle_proofs", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_native_balance` (`lez_rln.get_native_balance`).
    pub fn get_native_balance(&self, request: &t__::lez_rln::GetNativeBalanceRequest) -> ::core::result::Result<t__::lez_rln::GetNativeBalanceResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::GetNativeBalanceRequest, t__::lez_rln::GetNativeBalanceResponse>("get_native_balance", request, false, false)
    }

    /// Asynchronous future call to `get_native_balance` (`lez_rln.get_native_balance`).
    pub fn get_native_balance_async(&self, request: &t__::lez_rln::GetNativeBalanceRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetNativeBalanceResponse> {
        self.on.call_async_typed::<t__::lez_rln::GetNativeBalanceRequest, t__::lez_rln::GetNativeBalanceResponse>("get_native_balance", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_native_balance` (`lez_rln.get_native_balance`).
    pub fn prepare_get_native_balance(&self, request: &t__::lez_rln::GetNativeBalanceRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetNativeBalanceResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::GetNativeBalanceRequest, t__::lez_rln::GetNativeBalanceResponse>("get_native_balance", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_registry_bounds` (`lez_rln.get_registry_bounds`).
    pub fn get_registry_bounds(&self, request: &t__::lez_rln::GetRegistryBoundsRequest) -> ::core::result::Result<t__::lez_rln::GetRegistryBoundsResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::GetRegistryBoundsRequest, t__::lez_rln::GetRegistryBoundsResponse>("get_registry_bounds", request, false, false)
    }

    /// Asynchronous future call to `get_registry_bounds` (`lez_rln.get_registry_bounds`).
    pub fn get_registry_bounds_async(&self, request: &t__::lez_rln::GetRegistryBoundsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetRegistryBoundsResponse> {
        self.on.call_async_typed::<t__::lez_rln::GetRegistryBoundsRequest, t__::lez_rln::GetRegistryBoundsResponse>("get_registry_bounds", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_registry_bounds` (`lez_rln.get_registry_bounds`).
    pub fn prepare_get_registry_bounds(&self, request: &t__::lez_rln::GetRegistryBoundsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetRegistryBoundsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::GetRegistryBoundsRequest, t__::lez_rln::GetRegistryBoundsResponse>("get_registry_bounds", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_valid_roots` (`lez_rln.get_valid_roots`).
    pub fn get_valid_roots(&self, request: &t__::lez_rln::GetValidRootsRequest) -> ::core::result::Result<t__::lez_rln::GetValidRootsResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::GetValidRootsRequest, t__::lez_rln::GetValidRootsResponse>("get_valid_roots", request, false, false)
    }

    /// Asynchronous future call to `get_valid_roots` (`lez_rln.get_valid_roots`).
    pub fn get_valid_roots_async(&self, request: &t__::lez_rln::GetValidRootsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::GetValidRootsResponse> {
        self.on.call_async_typed::<t__::lez_rln::GetValidRootsRequest, t__::lez_rln::GetValidRootsResponse>("get_valid_roots", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_valid_roots` (`lez_rln.get_valid_roots`).
    pub fn prepare_get_valid_roots(&self, request: &t__::lez_rln::GetValidRootsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::GetValidRootsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::GetValidRootsRequest, t__::lez_rln::GetValidRootsResponse>("get_valid_roots", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `register_member` (`lez_rln.register_member`).
    pub fn register_member(&self, request: &t__::lez_rln::RegisterMemberRequest) -> ::core::result::Result<t__::lez_rln::RegisterMemberResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::RegisterMemberRequest, t__::lez_rln::RegisterMemberResponse>("register_member", request, false, false)
    }

    /// Asynchronous future call to `register_member` (`lez_rln.register_member`).
    pub fn register_member_async(&self, request: &t__::lez_rln::RegisterMemberRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::RegisterMemberResponse> {
        self.on.call_async_typed::<t__::lez_rln::RegisterMemberRequest, t__::lez_rln::RegisterMemberResponse>("register_member", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `register_member` (`lez_rln.register_member`).
    pub fn prepare_register_member(&self, request: &t__::lez_rln::RegisterMemberRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::RegisterMemberResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::RegisterMemberRequest, t__::lez_rln::RegisterMemberResponse>("register_member", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `use_network` (`lez_rln.use_network`).
    pub fn use_network(&self, request: &t__::lez_rln::UseNetworkRequest) -> ::core::result::Result<t__::lez_rln::UseNetworkResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::UseNetworkRequest, t__::lez_rln::UseNetworkResponse>("use_network", request, false, false)
    }

    /// Asynchronous future call to `use_network` (`lez_rln.use_network`).
    pub fn use_network_async(&self, request: &t__::lez_rln::UseNetworkRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::UseNetworkResponse> {
        self.on.call_async_typed::<t__::lez_rln::UseNetworkRequest, t__::lez_rln::UseNetworkResponse>("use_network", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `use_network` (`lez_rln.use_network`).
    pub fn prepare_use_network(&self, request: &t__::lez_rln::UseNetworkRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::UseNetworkResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::UseNetworkRequest, t__::lez_rln::UseNetworkResponse>("use_network", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `wallet_status` (`lez_rln.wallet_status`).
    pub fn wallet_status(&self, request: &t__::lez_rln::WalletStatusRequest) -> ::core::result::Result<t__::lez_rln::WalletStatusResponse, sdk__::failure::Failure> {
        self.on.call_typed::<t__::lez_rln::WalletStatusRequest, t__::lez_rln::WalletStatusResponse>("wallet_status", request, false, false)
    }

    /// Asynchronous future call to `wallet_status` (`lez_rln.wallet_status`).
    pub fn wallet_status_async(&self, request: &t__::lez_rln::WalletStatusRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::lez_rln::WalletStatusResponse> {
        self.on.call_async_typed::<t__::lez_rln::WalletStatusRequest, t__::lez_rln::WalletStatusResponse>("wallet_status", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `wallet_status` (`lez_rln.wallet_status`).
    pub fn prepare_wallet_status(&self, request: &t__::lez_rln::WalletStatusRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::lez_rln::WalletStatusResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.on.prepare_typed::<t__::lez_rln::WalletStatusRequest, t__::lez_rln::WalletStatusResponse>("wallet_status", request, timeout_ms, false, false, on_done)
    }

}
