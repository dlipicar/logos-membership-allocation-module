// lez_rln_module_types.rs: the Rust types, codec and schema of the lez_rln_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "513c8faaeac02b35eb091ba41b5ee12f9cb6262e", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0x10, 0x58, 0xe9, 0xbc, 0x16, 0x4d, 0xcc, 0xb4, 0xad, 0xa7, 0x98, 0xbe, 0xd8, 0x93, 0xd9, 0xf7, 0xf0, 0xdb, 0x70, 0xed, 0x4c, 0x76, 0xfb, 0xa6, 0x09, 0xb9, 0x55, 0x89, 0xa7, 0x2f, 0x0d, 0x8f], c_mapping_revision: 7 };

/// The primary contract's schema root (COMMITMENT §9.1).
#[rustfmt::skip]
pub const PRIMARY_ROOT: [u8; 32] = [0x06, 0xb2, 0x80, 0x59, 0x38, 0x3f, 0xcd, 0xde, 0x7c, 0x29, 0x84, 0xb9, 0x45, 0xeb, 0x73, 0xf7, 0x63, 0x9e, 0x7e, 0x2e, 0xfe, 0x6f, 0x7f, 0x70, 0x55, 0xf6, 0xce, 0x0f, 0xe9, 0x73, 0xb8, 0x6c];

/// The module lez_rln_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_lez_rln_module_MODULE_name"), ("init", "logos_lez_rln_module_MODULE_init"), ("destroy", "logos_lez_rln_module_MODULE_destroy"), ("call_surface", "logos_lez_rln_module_MODULE_call_surface"), ("free", "logos_lez_rln_module_MODULE_free"), ("dispatch", "logos_lez_rln_module_MODULE_dispatch"), ("call", "logos_lez_rln_module_CALL_lez_rln_Check_registry"), ("call", "logos_lez_rln_module_CALL_lez_rln_Get_fee_state"), ("call", "logos_lez_rln_module_CALL_lez_rln_Get_membership"), ("call", "logos_lez_rln_module_CALL_lez_rln_Get_merkle_proofs"), ("call", "logos_lez_rln_module_CALL_lez_rln_Get_native_balance"), ("call", "logos_lez_rln_module_CALL_lez_rln_Get_registry_bounds"), ("call", "logos_lez_rln_module_CALL_lez_rln_Get_valid_roots"), ("call", "logos_lez_rln_module_CALL_lez_rln_Register_member"), ("call", "logos_lez_rln_module_CALL_lez_rln_Use_network"), ("call", "logos_lez_rln_module_CALL_lez_rln_Wallet_status")];

#[rustfmt::skip]
pub mod lez_rln {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountRef(pub sdk__::typed::BoundedText<0, 128>);
impl sdk__::typed::Encode for AccountRef { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for AccountRef { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<0, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for AccountRef { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for AccountRef { fn schema() -> &'static sdk__::schema::Node { &S__AccountRef } }
pub static S__AccountRef: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckRegistryRequest {
    pub config_account_id: AccountRef,
}
impl sdk__::typed::Encode for CheckRegistryRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "config_account_id"); sdk__::typed::Encode::encode(&self.config_account_id, s__);  } }
impl sdk__::typed::FromValid for CheckRegistryRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { config_account_id: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("config_account_id")?)?, }) } }
impl sdk__::wipe::Wipe for CheckRegistryRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.config_account_id); } }
impl sdk__::typed::Typed for CheckRegistryRequest { fn schema() -> &'static sdk__::schema::Node { &S__CheckRegistryRequest } }
pub static S__CheckRegistryRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckRegistryResponse {
    MapValue(CheckRegistryResponse_MapValue),
    MapFailure(CheckRegistryResponse_MapFailure),
}
impl sdk__::typed::Encode for CheckRegistryResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for CheckRegistryResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CheckRegistryResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<CheckRegistryResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<CheckRegistryResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CheckRegistryResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for CheckRegistryResponse { fn schema() -> &'static sdk__::schema::Node { &S__CheckRegistryResponse } }
pub static S__CheckRegistryResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__2, &P__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckRegistryResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 8192>,
}
impl sdk__::typed::Encode for CheckRegistryResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for CheckRegistryResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 8192>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for CheckRegistryResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for CheckRegistryResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__CheckRegistryResponse_MapValue } }
static S__CheckRegistryResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__8);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckRegistryResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for CheckRegistryResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for CheckRegistryResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for CheckRegistryResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for CheckRegistryResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__CheckRegistryResponse_MapFailure } }
static S__CheckRegistryResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__9);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub code: FailureCode,
    pub detail: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
}
impl sdk__::typed::Encode for Failure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.detail.is_some())); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); if let ::core::option::Option::Some(x1__) = &self.detail { sdk__::cbor::write_text(s__, "detail"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Failure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <FailureCode as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, detail: match v__.get("detail") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Failure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); if let ::core::option::Option::Some(x1__) = &mut self.detail { sdk__::wipe::Wipe::wipe(x1__); } self.detail = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Failure { fn schema() -> &'static sdk__::schema::Node { &S__Failure } }
pub static S__Failure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__11);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailureCode {
    Failed,
    Stopping,
    TooLarge,
    TreeFull,
    RegistryFull,
    InvalidCommitment,
    InvalidRateLimit,
    InsufficientBalance,
}
impl sdk__::typed::Encode for FailureCode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed => { sdk__::cbor::write_text(s__, "failed"); } Self::Stopping => { sdk__::cbor::write_text(s__, "stopping"); } Self::TooLarge => { sdk__::cbor::write_text(s__, "too-large"); } Self::TreeFull => { sdk__::cbor::write_text(s__, "tree-full"); } Self::RegistryFull => { sdk__::cbor::write_text(s__, "registry-full"); } Self::InvalidCommitment => { sdk__::cbor::write_text(s__, "invalid-commitment"); } Self::InvalidRateLimit => { sdk__::cbor::write_text(s__, "invalid-rate-limit"); } Self::InsufficientBalance => { sdk__::cbor::write_text(s__, "insufficient-balance"); } } } }
impl sdk__::typed::FromValid for FailureCode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__FailureCode, v__)? { 0 => ::core::option::Option::Some(Self::Failed), 1 => ::core::option::Option::Some(Self::Stopping), 2 => ::core::option::Option::Some(Self::TooLarge), 3 => ::core::option::Option::Some(Self::TreeFull), 4 => ::core::option::Option::Some(Self::RegistryFull), 5 => ::core::option::Option::Some(Self::InvalidCommitment), 6 => ::core::option::Option::Some(Self::InvalidRateLimit), 7 => ::core::option::Option::Some(Self::InsufficientBalance), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for FailureCode { fn wipe(&mut self) { match self { Self::Failed => {} Self::Stopping => {} Self::TooLarge => {} Self::TreeFull => {} Self::RegistryFull => {} Self::InvalidCommitment => {} Self::InvalidRateLimit => {} Self::InsufficientBalance => {} }} }
impl sdk__::typed::Typed for FailureCode { fn schema() -> &'static sdk__::schema::Node { &S__FailureCode } }
pub static S__FailureCode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__20, &P__30);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetFeeStateRequest {
}
impl sdk__::typed::Encode for GetFeeStateRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for GetFeeStateRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for GetFeeStateRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for GetFeeStateRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetFeeStateRequest } }
pub static S__GetFeeStateRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__31);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetFeeStateResponse {
    MapValue(GetFeeStateResponse_MapValue),
    MapFailure(GetFeeStateResponse_MapFailure),
}
impl sdk__::typed::Encode for GetFeeStateResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetFeeStateResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetFeeStateResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetFeeStateResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetFeeStateResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetFeeStateResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetFeeStateResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetFeeStateResponse } }
pub static S__GetFeeStateResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__32, &P__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetFeeStateResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 16384>,
}
impl sdk__::typed::Encode for GetFeeStateResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetFeeStateResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 16384>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetFeeStateResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetFeeStateResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetFeeStateResponse_MapValue } }
static S__GetFeeStateResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__38);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetFeeStateResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetFeeStateResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetFeeStateResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetFeeStateResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetFeeStateResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetFeeStateResponse_MapFailure } }
static S__GetFeeStateResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__39);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipRequest {
    pub config_account_id: AccountRef,
    pub id_commitment_hex: sdk__::typed::BoundedText<0, 128>,
}
impl sdk__::typed::Encode for GetMembershipRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "config_account_id"); sdk__::typed::Encode::encode(&self.config_account_id, s__); sdk__::cbor::write_text(s__, "id_commitment_hex"); sdk__::cbor::write_text(s__, (&self.id_commitment_hex).as_str());  } }
impl sdk__::typed::FromValid for GetMembershipRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { config_account_id: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("config_account_id")?)?, id_commitment_hex: <sdk__::typed::BoundedText<0, 128>>::new((v__.get("id_commitment_hex")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetMembershipRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.config_account_id); sdk__::wipe::Wipe::wipe(&mut self.id_commitment_hex); } }
impl sdk__::typed::Typed for GetMembershipRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipRequest } }
pub static S__GetMembershipRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__41);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetMembershipResponse {
    MapValue(GetMembershipResponse_MapValue),
    MapFailure(GetMembershipResponse_MapFailure),
}
impl sdk__::typed::Encode for GetMembershipResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetMembershipResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetMembershipResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetMembershipResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetMembershipResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetMembershipResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetMembershipResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipResponse } }
pub static S__GetMembershipResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__42, &P__46);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for GetMembershipResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetMembershipResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetMembershipResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetMembershipResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipResponse_MapValue } }
static S__GetMembershipResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__48);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMembershipResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetMembershipResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetMembershipResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetMembershipResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetMembershipResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetMembershipResponse_MapFailure } }
static S__GetMembershipResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__49);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMerkleProofsRequest {
    pub config_account_id: AccountRef,
    pub leaf_indices_json: sdk__::typed::BoundedText<2, 65536>,
}
impl sdk__::typed::Encode for GetMerkleProofsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "config_account_id"); sdk__::typed::Encode::encode(&self.config_account_id, s__); sdk__::cbor::write_text(s__, "leaf_indices_json"); sdk__::cbor::write_text(s__, (&self.leaf_indices_json).as_str());  } }
impl sdk__::typed::FromValid for GetMerkleProofsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { config_account_id: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("config_account_id")?)?, leaf_indices_json: <sdk__::typed::BoundedText<2, 65536>>::new((v__.get("leaf_indices_json")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetMerkleProofsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.config_account_id); sdk__::wipe::Wipe::wipe(&mut self.leaf_indices_json); } }
impl sdk__::typed::Typed for GetMerkleProofsRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetMerkleProofsRequest } }
pub static S__GetMerkleProofsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__51);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetMerkleProofsResponse {
    MapValue(GetMerkleProofsResponse_MapValue),
    MapFailure(GetMerkleProofsResponse_MapFailure),
}
impl sdk__::typed::Encode for GetMerkleProofsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetMerkleProofsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetMerkleProofsResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetMerkleProofsResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetMerkleProofsResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetMerkleProofsResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetMerkleProofsResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetMerkleProofsResponse } }
pub static S__GetMerkleProofsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__52, &P__56);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMerkleProofsResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4194304>,
}
impl sdk__::typed::Encode for GetMerkleProofsResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetMerkleProofsResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4194304>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetMerkleProofsResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetMerkleProofsResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetMerkleProofsResponse_MapValue } }
static S__GetMerkleProofsResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__58);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMerkleProofsResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetMerkleProofsResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetMerkleProofsResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetMerkleProofsResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetMerkleProofsResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetMerkleProofsResponse_MapFailure } }
static S__GetMerkleProofsResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__59);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetNativeBalanceRequest {
    pub account_id: AccountRef,
}
impl sdk__::typed::Encode for GetNativeBalanceRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "account_id"); sdk__::typed::Encode::encode(&self.account_id, s__);  } }
impl sdk__::typed::FromValid for GetNativeBalanceRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { account_id: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("account_id")?)?, }) } }
impl sdk__::wipe::Wipe for GetNativeBalanceRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.account_id); } }
impl sdk__::typed::Typed for GetNativeBalanceRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetNativeBalanceRequest } }
pub static S__GetNativeBalanceRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__60);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetNativeBalanceResponse {
    MapValue(GetNativeBalanceResponse_MapValue),
    MapFailure(GetNativeBalanceResponse_MapFailure),
}
impl sdk__::typed::Encode for GetNativeBalanceResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetNativeBalanceResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetNativeBalanceResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetNativeBalanceResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetNativeBalanceResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetNativeBalanceResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetNativeBalanceResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetNativeBalanceResponse } }
pub static S__GetNativeBalanceResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__61, &P__65);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetNativeBalanceResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for GetNativeBalanceResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetNativeBalanceResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetNativeBalanceResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetNativeBalanceResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetNativeBalanceResponse_MapValue } }
static S__GetNativeBalanceResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__67);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetNativeBalanceResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetNativeBalanceResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetNativeBalanceResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetNativeBalanceResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetNativeBalanceResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetNativeBalanceResponse_MapFailure } }
static S__GetNativeBalanceResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__68);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetRegistryBoundsRequest {
    pub config_account_id: AccountRef,
}
impl sdk__::typed::Encode for GetRegistryBoundsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "config_account_id"); sdk__::typed::Encode::encode(&self.config_account_id, s__);  } }
impl sdk__::typed::FromValid for GetRegistryBoundsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { config_account_id: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("config_account_id")?)?, }) } }
impl sdk__::wipe::Wipe for GetRegistryBoundsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.config_account_id); } }
impl sdk__::typed::Typed for GetRegistryBoundsRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetRegistryBoundsRequest } }
pub static S__GetRegistryBoundsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__69);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetRegistryBoundsResponse {
    MapValue(GetRegistryBoundsResponse_MapValue),
    MapFailure(GetRegistryBoundsResponse_MapFailure),
}
impl sdk__::typed::Encode for GetRegistryBoundsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetRegistryBoundsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetRegistryBoundsResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetRegistryBoundsResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetRegistryBoundsResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetRegistryBoundsResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetRegistryBoundsResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetRegistryBoundsResponse } }
pub static S__GetRegistryBoundsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__70, &P__74);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetRegistryBoundsResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 4096>,
}
impl sdk__::typed::Encode for GetRegistryBoundsResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetRegistryBoundsResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 4096>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetRegistryBoundsResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetRegistryBoundsResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetRegistryBoundsResponse_MapValue } }
static S__GetRegistryBoundsResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__76);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetRegistryBoundsResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetRegistryBoundsResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetRegistryBoundsResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetRegistryBoundsResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetRegistryBoundsResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetRegistryBoundsResponse_MapFailure } }
static S__GetRegistryBoundsResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__77);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetValidRootsRequest {
    pub rln_account_id_hex: AccountRef,
}
impl sdk__::typed::Encode for GetValidRootsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "rln_account_id_hex"); sdk__::typed::Encode::encode(&self.rln_account_id_hex, s__);  } }
impl sdk__::typed::FromValid for GetValidRootsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { rln_account_id_hex: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("rln_account_id_hex")?)?, }) } }
impl sdk__::wipe::Wipe for GetValidRootsRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.rln_account_id_hex); } }
impl sdk__::typed::Typed for GetValidRootsRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetValidRootsRequest } }
pub static S__GetValidRootsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__78);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetValidRootsResponse {
    MapValue(GetValidRootsResponse_MapValue),
    MapFailure(GetValidRootsResponse_MapFailure),
}
impl sdk__::typed::Encode for GetValidRootsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetValidRootsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetValidRootsResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<GetValidRootsResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetValidRootsResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetValidRootsResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetValidRootsResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetValidRootsResponse } }
pub static S__GetValidRootsResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__79, &P__83);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetValidRootsResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 65536>,
}
impl sdk__::typed::Encode for GetValidRootsResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for GetValidRootsResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 65536>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetValidRootsResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for GetValidRootsResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__GetValidRootsResponse_MapValue } }
static S__GetValidRootsResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__85);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetValidRootsResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetValidRootsResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetValidRootsResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetValidRootsResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetValidRootsResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetValidRootsResponse_MapFailure } }
static S__GetValidRootsResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__86);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterMemberRequest {
    pub config_account_id: AccountRef,
    pub id_commitment_hex: sdk__::typed::BoundedText<0, 128>,
    pub payer_account_id: AccountRef,
    pub rate_limit: i64,
}
impl sdk__::typed::Encode for RegisterMemberRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "rate_limit"); sdk__::cbor::write_int(s__, *(&self.rate_limit)); sdk__::cbor::write_text(s__, "payer_account_id"); sdk__::typed::Encode::encode(&self.payer_account_id, s__); sdk__::cbor::write_text(s__, "config_account_id"); sdk__::typed::Encode::encode(&self.config_account_id, s__); sdk__::cbor::write_text(s__, "id_commitment_hex"); sdk__::cbor::write_text(s__, (&self.id_commitment_hex).as_str());  } }
impl sdk__::typed::FromValid for RegisterMemberRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { config_account_id: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("config_account_id")?)?, id_commitment_hex: <sdk__::typed::BoundedText<0, 128>>::new((v__.get("id_commitment_hex")?).as_str()?).ok()?, payer_account_id: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("payer_account_id")?)?, rate_limit: (v__.get("rate_limit")?).as_i64()?, }) } }
impl sdk__::wipe::Wipe for RegisterMemberRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.config_account_id); sdk__::wipe::Wipe::wipe(&mut self.id_commitment_hex); sdk__::wipe::Wipe::wipe(&mut self.payer_account_id); sdk__::wipe::Wipe::wipe(&mut self.rate_limit); } }
impl sdk__::typed::Typed for RegisterMemberRequest { fn schema() -> &'static sdk__::schema::Node { &S__RegisterMemberRequest } }
pub static S__RegisterMemberRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__88);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterMemberResponse {
    MapValue(RegisterMemberResponse_MapValue),
    MapFailure(RegisterMemberResponse_MapFailure),
}
impl sdk__::typed::Encode for RegisterMemberResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RegisterMemberResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RegisterMemberResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<RegisterMemberResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<RegisterMemberResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RegisterMemberResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RegisterMemberResponse { fn schema() -> &'static sdk__::schema::Node { &S__RegisterMemberResponse } }
pub static S__RegisterMemberResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__89, &P__93);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterMemberResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 16384>,
}
impl sdk__::typed::Encode for RegisterMemberResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for RegisterMemberResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 16384>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for RegisterMemberResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for RegisterMemberResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__RegisterMemberResponse_MapValue } }
static S__RegisterMemberResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__95);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterMemberResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for RegisterMemberResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for RegisterMemberResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for RegisterMemberResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for RegisterMemberResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__RegisterMemberResponse_MapFailure } }
static S__RegisterMemberResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__96);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseNetworkRequest {
    pub reference: sdk__::typed::BoundedText<0, 128>,
}
impl sdk__::typed::Encode for UseNetworkRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "reference"); sdk__::cbor::write_text(s__, (&self.reference).as_str());  } }
impl sdk__::typed::FromValid for UseNetworkRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { reference: <sdk__::typed::BoundedText<0, 128>>::new((v__.get("reference")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for UseNetworkRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.reference); } }
impl sdk__::typed::Typed for UseNetworkRequest { fn schema() -> &'static sdk__::schema::Node { &S__UseNetworkRequest } }
pub static S__UseNetworkRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__98);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UseNetworkResponse {
    MapValue(UseNetworkResponse_MapValue),
    MapFailure(UseNetworkResponse_MapFailure),
}
impl sdk__::typed::Encode for UseNetworkResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for UseNetworkResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__UseNetworkResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<UseNetworkResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<UseNetworkResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for UseNetworkResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for UseNetworkResponse { fn schema() -> &'static sdk__::schema::Node { &S__UseNetworkResponse } }
pub static S__UseNetworkResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__99, &P__103);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseNetworkResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 8192>,
}
impl sdk__::typed::Encode for UseNetworkResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for UseNetworkResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 8192>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for UseNetworkResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for UseNetworkResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__UseNetworkResponse_MapValue } }
static S__UseNetworkResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__105);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseNetworkResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for UseNetworkResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for UseNetworkResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for UseNetworkResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for UseNetworkResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__UseNetworkResponse_MapFailure } }
static S__UseNetworkResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__106);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletStatusRequest {
}
impl sdk__::typed::Encode for WalletStatusRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for WalletStatusRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for WalletStatusRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for WalletStatusRequest { fn schema() -> &'static sdk__::schema::Node { &S__WalletStatusRequest } }
pub static S__WalletStatusRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__107);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalletStatusResponse {
    MapValue(WalletStatusResponse_MapValue),
    MapFailure(WalletStatusResponse_MapFailure),
}
impl sdk__::typed::Encode for WalletStatusResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapValue(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for WalletStatusResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__WalletStatusResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapValue(<WalletStatusResponse_MapValue as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<WalletStatusResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for WalletStatusResponse { fn wipe(&mut self) { match self { Self::MapValue(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for WalletStatusResponse { fn schema() -> &'static sdk__::schema::Node { &S__WalletStatusResponse } }
pub static S__WalletStatusResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__108, &P__112);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletStatusResponse_MapValue {
    pub value: sdk__::typed::BoundedText<1, 8192>,
}
impl sdk__::typed::Encode for WalletStatusResponse_MapValue { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "value"); sdk__::cbor::write_text(s__, (&self.value).as_str());  } }
impl sdk__::typed::FromValid for WalletStatusResponse_MapValue { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { value: <sdk__::typed::BoundedText<1, 8192>>::new((v__.get("value")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for WalletStatusResponse_MapValue { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.value); } }
impl sdk__::typed::Typed for WalletStatusResponse_MapValue { fn schema() -> &'static sdk__::schema::Node { &S__WalletStatusResponse_MapValue } }
static S__WalletStatusResponse_MapValue: sdk__::schema::Node = sdk__::schema::Node::Map(&F__114);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletStatusResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for WalletStatusResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for WalletStatusResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for WalletStatusResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for WalletStatusResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__WalletStatusResponse_MapFailure } }
static S__WalletStatusResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__115);
static F__1: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "config_account_id", optional: false, node: &S__AccountRef }];
static I__2: [&sdk__::schema::Node; 2] = [&S__CheckRegistryResponse_MapValue, &S__CheckRegistryResponse_MapFailure];
static P__3: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__4: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__5: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__3) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__4) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__6: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__5);
static N__7: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 8192 });
static F__8: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__7 }];
static F__9: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__10: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__11: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "code", optional: false, node: &S__FailureCode }, sdk__::schema::Field { name: "detail", optional: true, node: &N__10 }];
static N__12: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static N__13: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("stopping"));
static N__14: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("too-large"));
static N__15: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("tree-full"));
static N__16: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("registry-full"));
static N__17: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("invalid-commitment"));
static N__18: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("invalid-rate-limit"));
static N__19: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("insufficient-balance"));
static I__20: [&sdk__::schema::Node; 8] = [&N__12, &N__13, &N__14, &N__15, &N__16, &N__17, &N__18, &N__19];
static P__21: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__22: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__23: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__24: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__25: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__26: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__27: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static P__28: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(7);
static B__29: [sdk__::schema::Branch; 10] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("failed")), next: ::core::option::Option::Some(&P__21) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("stopping")), next: ::core::option::Option::Some(&P__22) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("too-large")), next: ::core::option::Option::Some(&P__23) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("tree-full")), next: ::core::option::Option::Some(&P__24) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("registry-full")), next: ::core::option::Option::Some(&P__25) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("invalid-commitment")), next: ::core::option::Option::Some(&P__26) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("invalid-rate-limit")), next: ::core::option::Option::Some(&P__27) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("insufficient-balance")), next: ::core::option::Option::Some(&P__28) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__30: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__29);
static F__31: [sdk__::schema::Field; 0] = [];
static I__32: [&sdk__::schema::Node; 2] = [&S__GetFeeStateResponse_MapValue, &S__GetFeeStateResponse_MapFailure];
static P__33: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__34: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__35: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__33) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__34) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__36: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__35);
static N__37: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 16384 });
static F__38: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__37 }];
static F__39: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__40: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
static F__41: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "config_account_id", optional: false, node: &S__AccountRef }, sdk__::schema::Field { name: "id_commitment_hex", optional: false, node: &N__40 }];
static I__42: [&sdk__::schema::Node; 2] = [&S__GetMembershipResponse_MapValue, &S__GetMembershipResponse_MapFailure];
static P__43: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__44: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__45: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__43) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__44) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__46: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__45);
static N__47: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__48: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__47 }];
static F__49: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__50: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 2, max: 65536 });
static F__51: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "config_account_id", optional: false, node: &S__AccountRef }, sdk__::schema::Field { name: "leaf_indices_json", optional: false, node: &N__50 }];
static I__52: [&sdk__::schema::Node; 2] = [&S__GetMerkleProofsResponse_MapValue, &S__GetMerkleProofsResponse_MapFailure];
static P__53: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__54: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__55: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__53) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__54) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__56: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__55);
static N__57: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4194304 });
static F__58: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__57 }];
static F__59: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__60: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "account_id", optional: false, node: &S__AccountRef }];
static I__61: [&sdk__::schema::Node; 2] = [&S__GetNativeBalanceResponse_MapValue, &S__GetNativeBalanceResponse_MapFailure];
static P__62: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__63: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__64: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__62) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__63) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__65: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__64);
static N__66: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__67: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__66 }];
static F__68: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__69: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "config_account_id", optional: false, node: &S__AccountRef }];
static I__70: [&sdk__::schema::Node; 2] = [&S__GetRegistryBoundsResponse_MapValue, &S__GetRegistryBoundsResponse_MapFailure];
static P__71: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__72: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__73: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__71) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__72) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__74: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__73);
static N__75: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static F__76: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__75 }];
static F__77: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__78: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "rln_account_id_hex", optional: false, node: &S__AccountRef }];
static I__79: [&sdk__::schema::Node; 2] = [&S__GetValidRootsResponse_MapValue, &S__GetValidRootsResponse_MapFailure];
static P__80: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__81: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__82: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__80) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__81) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__83: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__82);
static N__84: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 65536 });
static F__85: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__84 }];
static F__86: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__87: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
static F__88: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "config_account_id", optional: false, node: &S__AccountRef }, sdk__::schema::Field { name: "id_commitment_hex", optional: false, node: &N__87 }, sdk__::schema::Field { name: "payer_account_id", optional: false, node: &S__AccountRef }, sdk__::schema::Field { name: "rate_limit", optional: false, node: &sdk__::schema::INT64 }];
static I__89: [&sdk__::schema::Node; 2] = [&S__RegisterMemberResponse_MapValue, &S__RegisterMemberResponse_MapFailure];
static P__90: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__91: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__92: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__90) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__91) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__93: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__92);
static N__94: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 16384 });
static F__95: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__94 }];
static F__96: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__97: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
static F__98: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "reference", optional: false, node: &N__97 }];
static I__99: [&sdk__::schema::Node; 2] = [&S__UseNetworkResponse_MapValue, &S__UseNetworkResponse_MapFailure];
static P__100: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__101: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__102: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__100) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__101) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__103: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__102);
static N__104: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 8192 });
static F__105: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__104 }];
static F__106: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__107: [sdk__::schema::Field; 0] = [];
static I__108: [&sdk__::schema::Node; 2] = [&S__WalletStatusResponse_MapValue, &S__WalletStatusResponse_MapFailure];
static P__109: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__110: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__111: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__109) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__110) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__112: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__111);
static N__113: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 8192 });
static F__114: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "value", optional: false, node: &N__113 }];
static F__115: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
}
/// The C mirror of lez_rln_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_0_128_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_16384_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_4096_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_4194304_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_65536_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_8192_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_2_65536_t = *const ::std::ffi::c_char;
pub type logos_lez_rln_Account_ref_t = logos_tstr_size_0_128_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Check_registry_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_8192_t,
}
pub type logos_lez_rln_Failure_code_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Failure_code_CASE_Failed: logos_lez_rln_Failure_code_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Failure_code_CASE_Insufficient_balance: logos_lez_rln_Failure_code_KIND_t = 1;
pub const LOGOS_ARM_lez_rln_Failure_code_CASE_Invalid_commitment: logos_lez_rln_Failure_code_KIND_t = 2;
pub const LOGOS_ARM_lez_rln_Failure_code_CASE_Invalid_rate_limit: logos_lez_rln_Failure_code_KIND_t = 3;
pub const LOGOS_ARM_lez_rln_Failure_code_CASE_Registry_full: logos_lez_rln_Failure_code_KIND_t = 4;
pub const LOGOS_ARM_lez_rln_Failure_code_CASE_Stopping: logos_lez_rln_Failure_code_KIND_t = 5;
pub const LOGOS_ARM_lez_rln_Failure_code_CASE_Too_large: logos_lez_rln_Failure_code_KIND_t = 6;
pub const LOGOS_ARM_lez_rln_Failure_code_CASE_Tree_full: logos_lez_rln_Failure_code_KIND_t = 7;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Failure_code_t {
    pub kind: logos_lez_rln_Failure_code_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_fee_state_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_16384_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_membership_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_merkle_proofs_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4194304_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_native_balance_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_registry_bounds_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_4096_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_valid_roots_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_65536_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Register_member_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_16384_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Use_network_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_8192_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Wallet_status_response_AR_Map_value_t {
    pub value: logos_tstr_size_1_8192_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Failure_t {
    pub code: logos_lez_rln_Failure_code_t,
    pub has_detail: bool,
    pub detail: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Check_registry_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_fee_state_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_membership_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_merkle_proofs_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_native_balance_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_registry_bounds_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_valid_roots_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Register_member_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Use_network_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Wallet_status_response_AR_Map_failure_t {
    pub failure: logos_lez_rln_Failure_t,
}
pub type logos_lez_rln_Check_registry_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Check_registry_response_CASE_Map_failure: logos_lez_rln_Check_registry_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Check_registry_response_CASE_Map_value: logos_lez_rln_Check_registry_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Check_registry_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Check_registry_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Check_registry_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Check_registry_response_t {
    pub kind: logos_lez_rln_Check_registry_response_KIND_t,
    pub value: logos_lez_rln_Check_registry_response_t_value,
}
pub type logos_lez_rln_Get_fee_state_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Get_fee_state_response_CASE_Map_failure: logos_lez_rln_Get_fee_state_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Get_fee_state_response_CASE_Map_value: logos_lez_rln_Get_fee_state_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Get_fee_state_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Get_fee_state_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Get_fee_state_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_fee_state_response_t {
    pub kind: logos_lez_rln_Get_fee_state_response_KIND_t,
    pub value: logos_lez_rln_Get_fee_state_response_t_value,
}
pub type logos_lez_rln_Get_membership_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Get_membership_response_CASE_Map_failure: logos_lez_rln_Get_membership_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Get_membership_response_CASE_Map_value: logos_lez_rln_Get_membership_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Get_membership_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Get_membership_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Get_membership_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_membership_response_t {
    pub kind: logos_lez_rln_Get_membership_response_KIND_t,
    pub value: logos_lez_rln_Get_membership_response_t_value,
}
pub type logos_lez_rln_Get_merkle_proofs_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Get_merkle_proofs_response_CASE_Map_failure: logos_lez_rln_Get_merkle_proofs_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Get_merkle_proofs_response_CASE_Map_value: logos_lez_rln_Get_merkle_proofs_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Get_merkle_proofs_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Get_merkle_proofs_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Get_merkle_proofs_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_merkle_proofs_response_t {
    pub kind: logos_lez_rln_Get_merkle_proofs_response_KIND_t,
    pub value: logos_lez_rln_Get_merkle_proofs_response_t_value,
}
pub type logos_lez_rln_Get_native_balance_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Get_native_balance_response_CASE_Map_failure: logos_lez_rln_Get_native_balance_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Get_native_balance_response_CASE_Map_value: logos_lez_rln_Get_native_balance_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Get_native_balance_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Get_native_balance_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Get_native_balance_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_native_balance_response_t {
    pub kind: logos_lez_rln_Get_native_balance_response_KIND_t,
    pub value: logos_lez_rln_Get_native_balance_response_t_value,
}
pub type logos_lez_rln_Get_registry_bounds_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Get_registry_bounds_response_CASE_Map_failure: logos_lez_rln_Get_registry_bounds_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Get_registry_bounds_response_CASE_Map_value: logos_lez_rln_Get_registry_bounds_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Get_registry_bounds_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Get_registry_bounds_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Get_registry_bounds_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_registry_bounds_response_t {
    pub kind: logos_lez_rln_Get_registry_bounds_response_KIND_t,
    pub value: logos_lez_rln_Get_registry_bounds_response_t_value,
}
pub type logos_lez_rln_Get_valid_roots_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Get_valid_roots_response_CASE_Map_failure: logos_lez_rln_Get_valid_roots_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Get_valid_roots_response_CASE_Map_value: logos_lez_rln_Get_valid_roots_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Get_valid_roots_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Get_valid_roots_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Get_valid_roots_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Get_valid_roots_response_t {
    pub kind: logos_lez_rln_Get_valid_roots_response_KIND_t,
    pub value: logos_lez_rln_Get_valid_roots_response_t_value,
}
pub type logos_lez_rln_Register_member_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Register_member_response_CASE_Map_failure: logos_lez_rln_Register_member_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Register_member_response_CASE_Map_value: logos_lez_rln_Register_member_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Register_member_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Register_member_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Register_member_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Register_member_response_t {
    pub kind: logos_lez_rln_Register_member_response_KIND_t,
    pub value: logos_lez_rln_Register_member_response_t_value,
}
pub type logos_lez_rln_Use_network_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Use_network_response_CASE_Map_failure: logos_lez_rln_Use_network_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Use_network_response_CASE_Map_value: logos_lez_rln_Use_network_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Use_network_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Use_network_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Use_network_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Use_network_response_t {
    pub kind: logos_lez_rln_Use_network_response_KIND_t,
    pub value: logos_lez_rln_Use_network_response_t_value,
}
pub type logos_lez_rln_Wallet_status_response_KIND_t = u32;
pub const LOGOS_ARM_lez_rln_Wallet_status_response_CASE_Map_failure: logos_lez_rln_Wallet_status_response_KIND_t = 0;
pub const LOGOS_ARM_lez_rln_Wallet_status_response_CASE_Map_value: logos_lez_rln_Wallet_status_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_lez_rln_Wallet_status_response_t_value {
    pub arm_Map_failure: logos_lez_rln_Wallet_status_response_AR_Map_failure_t,
    pub arm_Map_value: logos_lez_rln_Wallet_status_response_AR_Map_value_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_lez_rln_Wallet_status_response_t {
    pub kind: logos_lez_rln_Wallet_status_response_KIND_t,
    pub value: logos_lez_rln_Wallet_status_response_t_value,
}
pub type logos_lez_rln_Check_registry_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_lez_rln_Account_ref_t, *mut logos_lez_rln_Check_registry_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Get_fee_state_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_lez_rln_Get_fee_state_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Get_membership_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_lez_rln_Account_ref_t, logos_tstr_size_0_128_t, *mut logos_lez_rln_Get_membership_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Get_merkle_proofs_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_lez_rln_Account_ref_t, logos_tstr_size_2_65536_t, *mut logos_lez_rln_Get_merkle_proofs_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Get_native_balance_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_lez_rln_Account_ref_t, *mut logos_lez_rln_Get_native_balance_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Get_registry_bounds_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_lez_rln_Account_ref_t, *mut logos_lez_rln_Get_registry_bounds_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Get_valid_roots_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_lez_rln_Account_ref_t, *mut logos_lez_rln_Get_valid_roots_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Register_member_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_lez_rln_Account_ref_t, logos_tstr_size_0_128_t, logos_lez_rln_Account_ref_t, i64, *mut logos_lez_rln_Register_member_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Use_network_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_0_128_t, *mut logos_lez_rln_Use_network_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_lez_rln_Wallet_status_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_lez_rln_Wallet_status_response_t) -> sdk__::abi::c::logos_result_t;
}
