// membership_allocation_module_types.rs: the Rust types, codec and schema of the membership_allocation_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "513c8faaeac02b35eb091ba41b5ee12f9cb6262e", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0x10, 0x58, 0xe9, 0xbc, 0x16, 0x4d, 0xcc, 0xb4, 0xad, 0xa7, 0x98, 0xbe, 0xd8, 0x93, 0xd9, 0xf7, 0xf0, 0xdb, 0x70, 0xed, 0x4c, 0x76, 0xfb, 0xa6, 0x09, 0xb9, 0x55, 0x89, 0xa7, 0x2f, 0x0d, 0x8f], c_mapping_revision: 7 };

/// The primary contract's schema root (COMMITMENT §9.1).
#[rustfmt::skip]
pub const PRIMARY_ROOT: [u8; 32] = [0xd3, 0xee, 0x16, 0xb3, 0x88, 0x0e, 0xed, 0xdc, 0x71, 0x2f, 0x30, 0x39, 0xda, 0x0d, 0xd1, 0x3e, 0x6c, 0x7c, 0x3e, 0x26, 0xf9, 0xd9, 0x7a, 0xc6, 0xc3, 0x64, 0xc3, 0x38, 0x0b, 0x93, 0xbb, 0x54];

/// The module membership_allocation_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_membership_allocation_module_MODULE_name"), ("init", "logos_membership_allocation_module_MODULE_init"), ("destroy", "logos_membership_allocation_module_MODULE_destroy"), ("call_surface", "logos_membership_allocation_module_MODULE_call_surface"), ("free", "logos_membership_allocation_module_MODULE_free"), ("dispatch", "logos_membership_allocation_module_MODULE_dispatch"), ("call", "logos_membership_allocation_module_CALL_membership_allocation_Peer_id"), ("call", "logos_membership_allocation_module_CALL_membership_allocation_Serve"), ("call", "logos_membership_allocation_module_CALL_membership_allocation_Status")];

#[rustfmt::skip]
pub mod membership_allocation {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountRef(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for AccountRef { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for AccountRef { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for AccountRef { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for AccountRef { fn schema() -> &'static sdk__::schema::Node { &S__AccountRef } }
pub static S__AccountRef: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthVerifier {
    pub auth_type: sdk__::typed::BoundedText<1, 128>,
    pub config_json: ::core::option::Option<sdk__::typed::BoundedText<0, 16384>>,
    pub module: ::core::option::Option<sdk__::typed::BoundedText<1, 64>>,
}
impl sdk__::typed::Encode for AuthVerifier { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.config_json.is_some()) + usize::from(self.module.is_some())); if let ::core::option::Option::Some(x1__) = &self.module { sdk__::cbor::write_text(s__, "module"); sdk__::cbor::write_text(s__, (x1__).as_str()); } sdk__::cbor::write_text(s__, "auth_type"); sdk__::cbor::write_text(s__, (&self.auth_type).as_str()); if let ::core::option::Option::Some(x1__) = &self.config_json { sdk__::cbor::write_text(s__, "config_json"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for AuthVerifier { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { auth_type: <sdk__::typed::BoundedText<1, 128>>::new((v__.get("auth_type")?).as_str()?).ok()?, config_json: match v__.get("config_json") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 16384>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, module: match v__.get("module") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 64>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for AuthVerifier { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.auth_type); if let ::core::option::Option::Some(x1__) = &mut self.config_json { sdk__::wipe::Wipe::wipe(x1__); } self.config_json = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.module { sdk__::wipe::Wipe::wipe(x1__); } self.module = ::core::option::Option::None; } }
impl sdk__::typed::Typed for AuthVerifier { fn schema() -> &'static sdk__::schema::Node { &S__AuthVerifier } }
pub static S__AuthVerifier: sdk__::schema::Node = sdk__::schema::Node::Map(&F__4);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub code: FailureCode,
    pub detail: sdk__::typed::BoundedText<1, 1024>,
}
impl sdk__::typed::Encode for Failure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); sdk__::cbor::write_text(s__, "detail"); sdk__::cbor::write_text(s__, (&self.detail).as_str());  } }
impl sdk__::typed::FromValid for Failure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <FailureCode as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, detail: <sdk__::typed::BoundedText<1, 1024>>::new((v__.get("detail")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for Failure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); sdk__::wipe::Wipe::wipe(&mut self.detail); } }
impl sdk__::typed::Typed for Failure { fn schema() -> &'static sdk__::schema::Node { &S__Failure } }
pub static S__Failure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailureCode {
    Failed,
    NotReady,
    MountFailed,
    InvalidRequest,
    AdvertiseFailed,
}
impl sdk__::typed::Encode for FailureCode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed => { sdk__::cbor::write_text(s__, "failed"); } Self::NotReady => { sdk__::cbor::write_text(s__, "not_ready"); } Self::MountFailed => { sdk__::cbor::write_text(s__, "mount_failed"); } Self::InvalidRequest => { sdk__::cbor::write_text(s__, "invalid_request"); } Self::AdvertiseFailed => { sdk__::cbor::write_text(s__, "advertise_failed"); } } } }
impl sdk__::typed::FromValid for FailureCode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__FailureCode, v__)? { 0 => ::core::option::Option::Some(Self::Failed), 1 => ::core::option::Option::Some(Self::NotReady), 2 => ::core::option::Option::Some(Self::MountFailed), 3 => ::core::option::Option::Some(Self::InvalidRequest), 4 => ::core::option::Option::Some(Self::AdvertiseFailed), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for FailureCode { fn wipe(&mut self) { match self { Self::Failed => {} Self::NotReady => {} Self::MountFailed => {} Self::InvalidRequest => {} Self::AdvertiseFailed => {} }} }
impl sdk__::typed::Typed for FailureCode { fn schema() -> &'static sdk__::schema::Node { &S__FailureCode } }
pub static S__FailureCode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__12, &P__19);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Multiaddr(pub sdk__::typed::BoundedText<1, 256>);
impl sdk__::typed::Encode for Multiaddr { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Multiaddr { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 256>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Multiaddr { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Multiaddr { fn schema() -> &'static sdk__::schema::Node { &S__Multiaddr } }
pub static S__Multiaddr: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdRequest {
}
impl sdk__::typed::Encode for PeerIdRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for PeerIdRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PeerIdRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PeerIdRequest { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdRequest } }
pub static S__PeerIdRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeerIdResponse {
    Failed(PeerIdResponse_Failed),
    Ok(PeerIdResponse_Ok),
}
impl sdk__::typed::Encode for PeerIdResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PeerIdResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PeerIdResponse, v__)? { 0 => ::core::option::Option::Some(Self::Failed(<PeerIdResponse_Failed as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<PeerIdResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PeerIdResponse { fn wipe(&mut self) { match self { Self::Failed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PeerIdResponse { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdResponse } }
pub static S__PeerIdResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__21, &P__25);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdResponse_Failed {
    pub failure: Failure,
}
impl sdk__::typed::Encode for PeerIdResponse_Failed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "failed"); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for PeerIdResponse_Failed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for PeerIdResponse_Failed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for PeerIdResponse_Failed { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdResponse_Failed } }
static S__PeerIdResponse_Failed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__27);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdResponse_Ok {
    pub listen_addrs: ::std::vec::Vec<Multiaddr>,
    pub peer_id: PeerIdStr,
}
impl sdk__::typed::Encode for PeerIdResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "peer_id"); sdk__::typed::Encode::encode(&self.peer_id, s__); sdk__::cbor::write_text(s__, "listen_addrs"); { let l1__ = &self.listen_addrs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for PeerIdResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { listen_addrs: { let xs1__ = (v__.get("listen_addrs")?).as_array()?; let mut o1__: ::std::vec::Vec<Multiaddr> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Multiaddr as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, peer_id: <PeerIdStr as sdk__::typed::FromValid>::from_valid(v__.get("peer_id")?)?, }) } }
impl sdk__::wipe::Wipe for PeerIdResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.listen_addrs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.peer_id); } }
impl sdk__::typed::Typed for PeerIdResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdResponse_Ok } }
static S__PeerIdResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__30);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdStr(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for PeerIdStr { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for PeerIdStr { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for PeerIdStr { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for PeerIdStr { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdStr } }
pub static S__PeerIdStr: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryEntry {
    MapConfig(RegistryEntry_MapConfig),
    MembershipAllocationAccountRef(AccountRef),
}
impl sdk__::typed::Encode for RegistryEntry { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapConfig(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MembershipAllocationAccountRef(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RegistryEntry { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RegistryEntry, v__)? { 0 => ::core::option::Option::Some(Self::MapConfig(<RegistryEntry_MapConfig as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MembershipAllocationAccountRef(<AccountRef as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RegistryEntry { fn wipe(&mut self) { match self { Self::MapConfig(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MembershipAllocationAccountRef(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RegistryEntry { fn schema() -> &'static sdk__::schema::Node { &S__RegistryEntry } }
pub static S__RegistryEntry: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__31, &P__35);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryEntry_MapConfig {
    pub config: AccountRef,
    pub max_rate_limit: ::core::option::Option<u64>,
}
impl sdk__::typed::Encode for RegistryEntry_MapConfig { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.max_rate_limit.is_some())); sdk__::cbor::write_text(s__, "config"); sdk__::typed::Encode::encode(&self.config, s__); if let ::core::option::Option::Some(x1__) = &self.max_rate_limit { sdk__::cbor::write_text(s__, "max_rate_limit"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for RegistryEntry_MapConfig { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { config: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("config")?)?, max_rate_limit: match v__.get("max_rate_limit") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for RegistryEntry_MapConfig { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.config); if let ::core::option::Option::Some(x1__) = &mut self.max_rate_limit { sdk__::wipe::Wipe::wipe(x1__); } self.max_rate_limit = ::core::option::Option::None; } }
impl sdk__::typed::Typed for RegistryEntry_MapConfig { fn schema() -> &'static sdk__::schema::Node { &S__RegistryEntry_MapConfig } }
static S__RegistryEntry_MapConfig: sdk__::schema::Node = sdk__::schema::Node::Map(&F__36);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServeRequest {
    pub advertise: ::core::option::Option<bool>,
    pub advertise_addrs: ::core::option::Option<::std::vec::Vec<Multiaddr>>,
    pub auth_verifiers: ::core::option::Option<::std::vec::Vec<AuthVerifier>>,
    pub config: AccountRef,
    pub confirm_budget_sec: ::core::option::Option<u64>,
    pub max_queue_depth: ::core::option::Option<u32>,
    pub max_rate_limit: ::core::option::Option<u64>,
    pub registries: ::core::option::Option<::std::vec::Vec<RegistryEntry>>,
}
impl sdk__::typed::Encode for ServeRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.advertise.is_some()) + usize::from(self.advertise_addrs.is_some()) + usize::from(self.auth_verifiers.is_some()) + usize::from(self.confirm_budget_sec.is_some()) + usize::from(self.max_queue_depth.is_some()) + usize::from(self.max_rate_limit.is_some()) + usize::from(self.registries.is_some())); sdk__::cbor::write_text(s__, "config"); sdk__::typed::Encode::encode(&self.config, s__); if let ::core::option::Option::Some(x1__) = &self.advertise { sdk__::cbor::write_text(s__, "advertise"); sdk__::cbor::write_bool(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.registries { sdk__::cbor::write_text(s__, "registries"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } if let ::core::option::Option::Some(x1__) = &self.auth_verifiers { sdk__::cbor::write_text(s__, "auth_verifiers"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } if let ::core::option::Option::Some(x1__) = &self.max_rate_limit { sdk__::cbor::write_text(s__, "max_rate_limit"); sdk__::cbor::write_uint(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.advertise_addrs { sdk__::cbor::write_text(s__, "advertise_addrs"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::typed::Encode::encode(x2__, s__); } } } if let ::core::option::Option::Some(x1__) = &self.max_queue_depth { sdk__::cbor::write_text(s__, "max_queue_depth"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); } if let ::core::option::Option::Some(x1__) = &self.confirm_budget_sec { sdk__::cbor::write_text(s__, "confirm_budget_sec"); sdk__::cbor::write_uint(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for ServeRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { advertise: match v__.get("advertise") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, advertise_addrs: match v__.get("advertise_addrs") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<Multiaddr> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<Multiaddr as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, auth_verifiers: match v__.get("auth_verifiers") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<AuthVerifier> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<AuthVerifier as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, config: <AccountRef as sdk__::typed::FromValid>::from_valid(v__.get("config")?)?, confirm_budget_sec: match v__.get("confirm_budget_sec") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, max_queue_depth: match v__.get("max_queue_depth") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, max_rate_limit: match v__.get("max_rate_limit") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, registries: match v__.get("registries") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<RegistryEntry> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<RegistryEntry as sdk__::typed::FromValid>::from_valid(x2__)?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ServeRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.advertise { sdk__::wipe::Wipe::wipe(x1__); } self.advertise = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.advertise_addrs { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.advertise_addrs = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.auth_verifiers { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.auth_verifiers = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.config); if let ::core::option::Option::Some(x1__) = &mut self.confirm_budget_sec { sdk__::wipe::Wipe::wipe(x1__); } self.confirm_budget_sec = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.max_queue_depth { sdk__::wipe::Wipe::wipe(x1__); } self.max_queue_depth = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.max_rate_limit { sdk__::wipe::Wipe::wipe(x1__); } self.max_rate_limit = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.registries { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.registries = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ServeRequest { fn schema() -> &'static sdk__::schema::Node { &S__ServeRequest } }
pub static S__ServeRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__40);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServeResponse {
    Failed(ServeResponse_Failed),
    Ok(ServeResponse_Ok),
}
impl sdk__::typed::Encode for ServeResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ServeResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ServeResponse, v__)? { 0 => ::core::option::Option::Some(Self::Failed(<ServeResponse_Failed as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<ServeResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ServeResponse { fn wipe(&mut self) { match self { Self::Failed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ServeResponse { fn schema() -> &'static sdk__::schema::Node { &S__ServeResponse } }
pub static S__ServeResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__41, &P__45);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServeResponse_Failed {
    pub failure: Failure,
}
impl sdk__::typed::Encode for ServeResponse_Failed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "failed"); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for ServeResponse_Failed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for ServeResponse_Failed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for ServeResponse_Failed { fn schema() -> &'static sdk__::schema::Node { &S__ServeResponse_Failed } }
static S__ServeResponse_Failed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__47);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServeResponse_Ok {
    pub advertise_error: ::core::option::Option<sdk__::typed::BoundedText<1, 1024>>,
    pub advertise_pending: ::core::option::Option<bool>,
    pub advertised: bool,
    pub advertised_to_peers: ::core::option::Option<u32>,
    pub mounted: bool,
    pub registries: ::std::vec::Vec<AccountRef>,
    pub service_data: ::core::option::Option<sdk__::typed::BoundedText<1, 4096>>,
    pub service_id: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
}
impl sdk__::typed::Encode for ServeResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.advertise_error.is_some()) + usize::from(self.advertise_pending.is_some()) + usize::from(self.advertised_to_peers.is_some()) + usize::from(self.service_data.is_some()) + usize::from(self.service_id.is_some())); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "mounted"); sdk__::cbor::write_bool(s__, *(&self.mounted)); sdk__::cbor::write_text(s__, "advertised"); sdk__::cbor::write_bool(s__, *(&self.advertised)); sdk__::cbor::write_text(s__, "registries"); { let l1__ = &self.registries; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } if let ::core::option::Option::Some(x1__) = &self.service_id { sdk__::cbor::write_text(s__, "service_id"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.service_data { sdk__::cbor::write_text(s__, "service_data"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.advertise_error { sdk__::cbor::write_text(s__, "advertise_error"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.advertise_pending { sdk__::cbor::write_text(s__, "advertise_pending"); sdk__::cbor::write_bool(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.advertised_to_peers { sdk__::cbor::write_text(s__, "advertised_to_peers"); sdk__::cbor::write_uint(s__, u64::from(*(x1__))); }  } }
impl sdk__::typed::FromValid for ServeResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { advertise_error: match v__.get("advertise_error") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 1024>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, advertise_pending: match v__.get("advertise_pending") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, advertised: (v__.get("advertised")?).as_bool()?, advertised_to_peers: match v__.get("advertised_to_peers") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<u32>::try_from((x1__).as_u64()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, mounted: (v__.get("mounted")?).as_bool()?, registries: { let xs1__ = (v__.get("registries")?).as_array()?; let mut o1__: ::std::vec::Vec<AccountRef> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<AccountRef as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, service_data: match v__.get("service_data") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 4096>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, service_id: match v__.get("service_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for ServeResponse_Ok { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.advertise_error { sdk__::wipe::Wipe::wipe(x1__); } self.advertise_error = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.advertise_pending { sdk__::wipe::Wipe::wipe(x1__); } self.advertise_pending = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.advertised); if let ::core::option::Option::Some(x1__) = &mut self.advertised_to_peers { sdk__::wipe::Wipe::wipe(x1__); } self.advertised_to_peers = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.mounted); { let l1__ = &mut self.registries; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } if let ::core::option::Option::Some(x1__) = &mut self.service_data { sdk__::wipe::Wipe::wipe(x1__); } self.service_data = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.service_id { sdk__::wipe::Wipe::wipe(x1__); } self.service_id = ::core::option::Option::None; } }
impl sdk__::typed::Typed for ServeResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__ServeResponse_Ok } }
static S__ServeResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__53);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusRequest {
}
impl sdk__::typed::Encode for StatusRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for StatusRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for StatusRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for StatusRequest { fn schema() -> &'static sdk__::schema::Node { &S__StatusRequest } }
pub static S__StatusRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__54);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusResponse {
    Failed(StatusResponse_Failed),
    Ok(StatusResponse_Ok),
}
impl sdk__::typed::Encode for StatusResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for StatusResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__StatusResponse, v__)? { 0 => ::core::option::Option::Some(Self::Failed(<StatusResponse_Failed as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<StatusResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for StatusResponse { fn wipe(&mut self) { match self { Self::Failed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for StatusResponse { fn schema() -> &'static sdk__::schema::Node { &S__StatusResponse } }
pub static S__StatusResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__55, &P__59);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusResponse_Failed {
    pub failure: Failure,
}
impl sdk__::typed::Encode for StatusResponse_Failed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "failed"); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for StatusResponse_Failed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for StatusResponse_Failed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for StatusResponse_Failed { fn schema() -> &'static sdk__::schema::Node { &S__StatusResponse_Failed } }
static S__StatusResponse_Failed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__61);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusResponse_Ok {
    pub advertised: bool,
    pub listen_addrs: ::std::vec::Vec<Multiaddr>,
    pub mounted: bool,
    pub peer_id: PeerIdStr,
    pub registries: ::std::vec::Vec<AccountRef>,
}
impl sdk__::typed::Encode for StatusResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "mounted"); sdk__::cbor::write_bool(s__, *(&self.mounted)); sdk__::cbor::write_text(s__, "peer_id"); sdk__::typed::Encode::encode(&self.peer_id, s__); sdk__::cbor::write_text(s__, "advertised"); sdk__::cbor::write_bool(s__, *(&self.advertised)); sdk__::cbor::write_text(s__, "registries"); { let l1__ = &self.registries; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "listen_addrs"); { let l1__ = &self.listen_addrs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for StatusResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { advertised: (v__.get("advertised")?).as_bool()?, listen_addrs: { let xs1__ = (v__.get("listen_addrs")?).as_array()?; let mut o1__: ::std::vec::Vec<Multiaddr> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Multiaddr as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, mounted: (v__.get("mounted")?).as_bool()?, peer_id: <PeerIdStr as sdk__::typed::FromValid>::from_valid(v__.get("peer_id")?)?, registries: { let xs1__ = (v__.get("registries")?).as_array()?; let mut o1__: ::std::vec::Vec<AccountRef> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<AccountRef as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for StatusResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.advertised); { let l1__ = &mut self.listen_addrs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.mounted); sdk__::wipe::Wipe::wipe(&mut self.peer_id); { let l1__ = &mut self.registries; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for StatusResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__StatusResponse_Ok } }
static S__StatusResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__65);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static N__2: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 16384 });
static N__3: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__4: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "auth_type", optional: false, node: &N__1 }, sdk__::schema::Field { name: "config_json", optional: true, node: &N__2 }, sdk__::schema::Field { name: "module", optional: true, node: &N__3 }];
static N__5: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1024 });
static F__6: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "code", optional: false, node: &S__FailureCode }, sdk__::schema::Field { name: "detail", optional: false, node: &N__5 }];
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static N__8: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not_ready"));
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("mount_failed"));
static N__10: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("invalid_request"));
static N__11: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("advertise_failed"));
static I__12: [&sdk__::schema::Node; 5] = [&N__7, &N__8, &N__9, &N__10, &N__11];
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__16: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__17: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__18: [sdk__::schema::Branch; 7] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("failed")), next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not_ready")), next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("mount_failed")), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("invalid_request")), next: ::core::option::Option::Some(&P__16) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("advertise_failed")), next: ::core::option::Option::Some(&P__17) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__19: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__18);
static F__20: [sdk__::schema::Field; 0] = [];
static I__21: [&sdk__::schema::Node; 2] = [&S__PeerIdResponse_Failed, &S__PeerIdResponse_Ok];
static P__22: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__23: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__24: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__22) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__23) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__25: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__24);
static N__26: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static F__27: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }, sdk__::schema::Field { name: "status", optional: false, node: &N__26 }];
static N__28: sdk__::schema::Node = sdk__::schema::Node::List(&S__Multiaddr);
static N__29: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__30: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "listen_addrs", optional: false, node: &N__28 }, sdk__::schema::Field { name: "peer_id", optional: false, node: &S__PeerIdStr }, sdk__::schema::Field { name: "status", optional: false, node: &N__29 }];
static I__31: [&sdk__::schema::Node; 2] = [&S__RegistryEntry_MapConfig, &S__AccountRef];
static P__32: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__33: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__34: [sdk__::schema::Branch; 8] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(0), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(1), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(2), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(3), next: ::core::option::Option::Some(&P__32) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(4), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(5), next: ::core::option::Option::Some(&P__33) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(6), next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Major(7), next: ::core::option::Option::None }];
static P__35: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::MajorType, "", &B__34);
static F__36: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "config", optional: false, node: &S__AccountRef }, sdk__::schema::Field { name: "max_rate_limit", optional: true, node: &sdk__::schema::UINT64 }];
static N__37: sdk__::schema::Node = sdk__::schema::Node::List(&S__Multiaddr);
static N__38: sdk__::schema::Node = sdk__::schema::Node::List(&S__AuthVerifier);
static N__39: sdk__::schema::Node = sdk__::schema::Node::List(&S__RegistryEntry);
static F__40: [sdk__::schema::Field; 8] = [sdk__::schema::Field { name: "advertise", optional: true, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "advertise_addrs", optional: true, node: &N__37 }, sdk__::schema::Field { name: "auth_verifiers", optional: true, node: &N__38 }, sdk__::schema::Field { name: "config", optional: false, node: &S__AccountRef }, sdk__::schema::Field { name: "confirm_budget_sec", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "max_queue_depth", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "max_rate_limit", optional: true, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "registries", optional: true, node: &N__39 }];
static I__41: [&sdk__::schema::Node; 2] = [&S__ServeResponse_Failed, &S__ServeResponse_Ok];
static P__42: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__43: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__44: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__42) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__43) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__45: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "advertised", &B__44);
static N__46: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static F__47: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }, sdk__::schema::Field { name: "status", optional: false, node: &N__46 }];
static N__48: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1024 });
static N__49: sdk__::schema::Node = sdk__::schema::Node::List(&S__AccountRef);
static N__50: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 4096 });
static N__51: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__52: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__53: [sdk__::schema::Field; 9] = [sdk__::schema::Field { name: "advertise_error", optional: true, node: &N__48 }, sdk__::schema::Field { name: "advertise_pending", optional: true, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "advertised", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "advertised_to_peers", optional: true, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "mounted", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "registries", optional: false, node: &N__49 }, sdk__::schema::Field { name: "service_data", optional: true, node: &N__50 }, sdk__::schema::Field { name: "service_id", optional: true, node: &N__51 }, sdk__::schema::Field { name: "status", optional: false, node: &N__52 }];
static F__54: [sdk__::schema::Field; 0] = [];
static I__55: [&sdk__::schema::Node; 2] = [&S__StatusResponse_Failed, &S__StatusResponse_Ok];
static P__56: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__57: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__58: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__56) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__57) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__59: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "advertised", &B__58);
static N__60: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static F__61: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }, sdk__::schema::Field { name: "status", optional: false, node: &N__60 }];
static N__62: sdk__::schema::Node = sdk__::schema::Node::List(&S__Multiaddr);
static N__63: sdk__::schema::Node = sdk__::schema::Node::List(&S__AccountRef);
static N__64: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__65: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "advertised", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "listen_addrs", optional: false, node: &N__62 }, sdk__::schema::Field { name: "mounted", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "peer_id", optional: false, node: &S__PeerIdStr }, sdk__::schema::Field { name: "registries", optional: false, node: &N__63 }, sdk__::schema::Field { name: "status", optional: false, node: &N__64 }];
}
/// The module's configuration types and commitment roots (CONFIG §2, §6).
#[rustfmt::skip]
pub mod configuration {
pub static ROOTS: ::logos_sdk::provider::ConfigurationRoots = ::logos_sdk::provider::ConfigurationRoots { schema_root: [0x25, 0x69, 0x0d, 0xba, 0xf4, 0x42, 0x37, 0xb9, 0x18, 0xab, 0xe3, 0xf3, 0x26, 0xc0, 0x45, 0x8a, 0xf7, 0xc8, 0xb0, 0x61, 0x09, 0x78, 0x02, 0xc6, 0x01, 0x2c, 0xe0, 0xa7, 0xd3, 0x35, 0xfb, 0x60], subtree_root: [0x8d, 0x91, 0xcc, 0x55, 0xcd, 0x9e, 0xa5, 0xe2, 0x27, 0x26, 0xa3, 0x4d, 0xab, 0xb6, 0x8d, 0x9d, 0x0f, 0x2e, 0xda, 0xfa, 0x28, 0x5e, 0x5f, 0x0e, 0xaf, 0x18, 0x03, 0x52, 0x92, 0x62, 0x99, 0x60] };
#[rustfmt::skip]
pub mod membership_allocation {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    pub bootstrap_peers: ::core::option::Option<::std::vec::Vec<sdk__::typed::BoundedText<1, 512>>>,
    pub enable_discovery: ::core::option::Option<bool>,
    pub listen_addrs: ::core::option::Option<::std::vec::Vec<sdk__::typed::BoundedText<1, 256>>>,
    pub log_level: ::core::option::Option<Configuration_LogLevel>,
    pub nat_ext_ip: ::core::option::Option<sdk__::typed::BoundedText<1, 64>>,
}
impl sdk__::typed::Encode for Configuration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.bootstrap_peers.is_some()) + usize::from(self.enable_discovery.is_some()) + usize::from(self.listen_addrs.is_some()) + usize::from(self.log_level.is_some()) + usize::from(self.nat_ext_ip.is_some())); if let ::core::option::Option::Some(x1__) = &self.log_level { sdk__::cbor::write_text(s__, "log_level"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.nat_ext_ip { sdk__::cbor::write_text(s__, "nat_ext_ip"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.listen_addrs { sdk__::cbor::write_text(s__, "listen_addrs"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_text(s__, (x2__).as_str()); } } } if let ::core::option::Option::Some(x1__) = &self.bootstrap_peers { sdk__::cbor::write_text(s__, "bootstrap_peers"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_text(s__, (x2__).as_str()); } } } if let ::core::option::Option::Some(x1__) = &self.enable_discovery { sdk__::cbor::write_text(s__, "enable_discovery"); sdk__::cbor::write_bool(s__, *(x1__)); }  } }
impl sdk__::typed::FromValid for Configuration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { bootstrap_peers: match v__.get("bootstrap_peers") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 512>> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<sdk__::typed::BoundedText<1, 512>>::new((x2__).as_str()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, enable_discovery: match v__.get("enable_discovery") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, listen_addrs: match v__.get("listen_addrs") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 256>> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<sdk__::typed::BoundedText<1, 256>>::new((x2__).as_str()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, log_level: match v__.get("log_level") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Configuration_LogLevel as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, nat_ext_ip: match v__.get("nat_ext_ip") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 64>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Configuration { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.bootstrap_peers { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.bootstrap_peers = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.enable_discovery { sdk__::wipe::Wipe::wipe(x1__); } self.enable_discovery = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.listen_addrs { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.listen_addrs = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.log_level { sdk__::wipe::Wipe::wipe(x1__); } self.log_level = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.nat_ext_ip { sdk__::wipe::Wipe::wipe(x1__); } self.nat_ext_ip = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Configuration { fn schema() -> &'static sdk__::schema::Node { &S__Configuration } }
pub static S__Configuration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__6);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Configuration_LogLevel {
    Arm0,
    Arm1,
    Arm2,
    Arm3,
}
impl sdk__::typed::Encode for Configuration_LogLevel { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Arm0 => { sdk__::cbor::write_text(s__, "info"); } Self::Arm1 => { sdk__::cbor::write_text(s__, "warn"); } Self::Arm2 => { sdk__::cbor::write_text(s__, "debug"); } Self::Arm3 => { sdk__::cbor::write_text(s__, "error"); } } } }
impl sdk__::typed::FromValid for Configuration_LogLevel { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Configuration_LogLevel, v__)? { 0 => ::core::option::Option::Some(Self::Arm0), 1 => ::core::option::Option::Some(Self::Arm1), 2 => ::core::option::Option::Some(Self::Arm2), 3 => ::core::option::Option::Some(Self::Arm3), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Configuration_LogLevel { fn wipe(&mut self) { match self { Self::Arm0 => {} Self::Arm1 => {} Self::Arm2 => {} Self::Arm3 => {} }} }
impl sdk__::typed::Typed for Configuration_LogLevel { fn schema() -> &'static sdk__::schema::Node { &S__Configuration_LogLevel } }
static S__Configuration_LogLevel: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__11, &P__17);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 512 });
static N__2: sdk__::schema::Node = sdk__::schema::Node::List(&N__1);
static N__3: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__4: sdk__::schema::Node = sdk__::schema::Node::List(&N__3);
static N__5: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__6: [sdk__::schema::Field; 5] = [sdk__::schema::Field { name: "bootstrap_peers", optional: true, node: &N__2 }, sdk__::schema::Field { name: "enable_discovery", optional: true, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "listen_addrs", optional: true, node: &N__4 }, sdk__::schema::Field { name: "log_level", optional: true, node: &S__Configuration_LogLevel }, sdk__::schema::Field { name: "nat_ext_ip", optional: true, node: &N__5 }];
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("info"));
static N__8: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("warn"));
static N__9: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("debug"));
static N__10: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("error"));
static I__11: [&sdk__::schema::Node; 4] = [&N__7, &N__8, &N__9, &N__10];
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__13: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__15: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__16: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("info")), next: ::core::option::Option::Some(&P__12) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("warn")), next: ::core::option::Option::Some(&P__13) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("debug")), next: ::core::option::Option::Some(&P__14) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("error")), next: ::core::option::Option::Some(&P__15) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__17: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__16);
}
}
/// The C mirror of membership_allocation_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_0_16384_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_1024_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_128_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_4096_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_64_t = *const ::std::ffi::c_char;
pub type logos_membership_allocation_Account_ref_t = logos_tstr_size_1_128_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Auth_verifier_t {
    pub auth_type: logos_tstr_size_1_128_t,
    pub has_config_json: bool,
    pub config_json: logos_tstr_size_0_16384_t,
    pub has_module: bool,
    pub module: logos_tstr_size_1_64_t,
}
pub type logos_membership_allocation_Failure_code_KIND_t = u32;
pub const LOGOS_ARM_membership_allocation_Failure_code_CASE_Advertise_failed: logos_membership_allocation_Failure_code_KIND_t = 0;
pub const LOGOS_ARM_membership_allocation_Failure_code_CASE_Failed: logos_membership_allocation_Failure_code_KIND_t = 1;
pub const LOGOS_ARM_membership_allocation_Failure_code_CASE_Invalid_request: logos_membership_allocation_Failure_code_KIND_t = 2;
pub const LOGOS_ARM_membership_allocation_Failure_code_CASE_Mount_failed: logos_membership_allocation_Failure_code_KIND_t = 3;
pub const LOGOS_ARM_membership_allocation_Failure_code_CASE_Not_ready: logos_membership_allocation_Failure_code_KIND_t = 4;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Failure_code_t {
    pub kind: logos_membership_allocation_Failure_code_KIND_t,
}
pub type logos_membership_allocation_Multiaddr_t = logos_tstr_size_1_256_t;
pub type logos_membership_allocation_Peer_id_str_t = logos_tstr_size_1_128_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Failure_t {
    pub code: logos_membership_allocation_Failure_code_t,
    pub detail: logos_tstr_size_1_1024_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Peer_id_response_AR_Ok_t {
    pub listen_addrs: *const logos_membership_allocation_Multiaddr_t,
    pub listen_addrs_count: usize,
    pub peer_id: logos_membership_allocation_Peer_id_str_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Registry_entry_AR_Map_config_t {
    pub config: logos_membership_allocation_Account_ref_t,
    pub has_max_rate_limit: bool,
    pub max_rate_limit: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Serve_response_AR_Ok_t {
    pub has_advertise_error: bool,
    pub advertise_error: logos_tstr_size_1_1024_t,
    pub has_advertise_pending: bool,
    pub advertise_pending: bool,
    pub advertised: bool,
    pub has_advertised_to_peers: bool,
    pub advertised_to_peers: u32,
    pub mounted: bool,
    pub registries: *const logos_membership_allocation_Account_ref_t,
    pub registries_count: usize,
    pub has_service_data: bool,
    pub service_data: logos_tstr_size_1_4096_t,
    pub has_service_id: bool,
    pub service_id: logos_tstr_size_1_256_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Status_response_AR_Ok_t {
    pub advertised: bool,
    pub listen_addrs: *const logos_membership_allocation_Multiaddr_t,
    pub listen_addrs_count: usize,
    pub mounted: bool,
    pub peer_id: logos_membership_allocation_Peer_id_str_t,
    pub registries: *const logos_membership_allocation_Account_ref_t,
    pub registries_count: usize,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Peer_id_response_AR_Failed_t {
    pub failure: logos_membership_allocation_Failure_t,
    pub status: *const ::std::ffi::c_char,
}
pub type logos_membership_allocation_Registry_entry_KIND_t = u32;
pub const LOGOS_ARM_membership_allocation_Registry_entry_CASE_Map_config: logos_membership_allocation_Registry_entry_KIND_t = 0;
pub const LOGOS_ARM_membership_allocation_Registry_entry_CASE_membership_allocation_Account_ref: logos_membership_allocation_Registry_entry_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_membership_allocation_Registry_entry_t_value {
    pub arm_Map_config: logos_membership_allocation_Registry_entry_AR_Map_config_t,
    pub arm_membership_allocation_Account_ref: logos_membership_allocation_Account_ref_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Registry_entry_t {
    pub kind: logos_membership_allocation_Registry_entry_KIND_t,
    pub value: logos_membership_allocation_Registry_entry_t_value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Serve_response_AR_Failed_t {
    pub failure: logos_membership_allocation_Failure_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Status_response_AR_Failed_t {
    pub failure: logos_membership_allocation_Failure_t,
    pub status: *const ::std::ffi::c_char,
}
pub type logos_membership_allocation_Peer_id_response_KIND_t = u32;
pub const LOGOS_ARM_membership_allocation_Peer_id_response_CASE_Failed: logos_membership_allocation_Peer_id_response_KIND_t = 0;
pub const LOGOS_ARM_membership_allocation_Peer_id_response_CASE_Ok: logos_membership_allocation_Peer_id_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_membership_allocation_Peer_id_response_t_value {
    pub arm_Failed: logos_membership_allocation_Peer_id_response_AR_Failed_t,
    pub arm_Ok: logos_membership_allocation_Peer_id_response_AR_Ok_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Peer_id_response_t {
    pub kind: logos_membership_allocation_Peer_id_response_KIND_t,
    pub value: logos_membership_allocation_Peer_id_response_t_value,
}
pub type logos_membership_allocation_Serve_response_KIND_t = u32;
pub const LOGOS_ARM_membership_allocation_Serve_response_CASE_Failed: logos_membership_allocation_Serve_response_KIND_t = 0;
pub const LOGOS_ARM_membership_allocation_Serve_response_CASE_Ok: logos_membership_allocation_Serve_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_membership_allocation_Serve_response_t_value {
    pub arm_Failed: logos_membership_allocation_Serve_response_AR_Failed_t,
    pub arm_Ok: logos_membership_allocation_Serve_response_AR_Ok_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Serve_response_t {
    pub kind: logos_membership_allocation_Serve_response_KIND_t,
    pub value: logos_membership_allocation_Serve_response_t_value,
}
pub type logos_membership_allocation_Status_response_KIND_t = u32;
pub const LOGOS_ARM_membership_allocation_Status_response_CASE_Failed: logos_membership_allocation_Status_response_KIND_t = 0;
pub const LOGOS_ARM_membership_allocation_Status_response_CASE_Ok: logos_membership_allocation_Status_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_membership_allocation_Status_response_t_value {
    pub arm_Failed: logos_membership_allocation_Status_response_AR_Failed_t,
    pub arm_Ok: logos_membership_allocation_Status_response_AR_Ok_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_allocation_Status_response_t {
    pub kind: logos_membership_allocation_Status_response_KIND_t,
    pub value: logos_membership_allocation_Status_response_t_value,
}
pub type logos_membership_allocation_Peer_id_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_membership_allocation_Peer_id_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_membership_allocation_Serve_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, bool, bool, *const logos_membership_allocation_Multiaddr_t, usize, bool, *const logos_membership_allocation_Auth_verifier_t, usize, logos_membership_allocation_Account_ref_t, bool, u64, bool, u32, bool, u64, bool, *const logos_membership_allocation_Registry_entry_t, usize, *mut logos_membership_allocation_Serve_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_membership_allocation_Status_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_membership_allocation_Status_response_t) -> sdk__::abi::c::logos_result_t;
}
