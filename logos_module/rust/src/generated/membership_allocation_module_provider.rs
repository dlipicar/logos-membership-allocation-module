// membership_allocation_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module membership_allocation_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of membership_allocation_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::membership_allocation_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance with its checked configuration.
    fn init(init: sdk__::provider::ModuleInit, config: t__::configuration::membership_allocation::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `peer_id` (`membership_allocation.peer_id`).
    fn peer_id(&self, request: t__::membership_allocation::PeerIdRequest) -> ::core::result::Result<t__::membership_allocation::PeerIdResponse, sdk__::failure::Failure>;
    /// Handles `serve` (`membership_allocation.serve`).
    fn serve(&self, request: t__::membership_allocation::ServeRequest) -> ::core::result::Result<t__::membership_allocation::ServeResponse, sdk__::failure::Failure>;
    /// Handles `status` (`membership_allocation.status`).
    fn status(&self, request: t__::membership_allocation::StatusRequest) -> ::core::result::Result<t__::membership_allocation::StatusResponse, sdk__::failure::Failure>;
}

/// The confined-mode provider trait for this module (G335, INTERFACE §2.9.2).
/// The module type need not be `Send` or `Sync`: it is created, invoked, destroyed,
/// and dropped exclusively on its confined module thread.
#[rustfmt::skip]
pub trait ConfinedProvider: ::core::marker::Sized + 'static {
    /// Initializes a confined module instance on its module thread with its checked configuration.
    fn init(init: sdk__::async_provider::ConfinedModuleInit, config: t__::configuration::membership_allocation::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure>;
    /// Optional teardown hook run on the module thread during destroy step 2 (Fable S6).
    fn destroy(&self) {}
    /// Handles `peer_id` (`membership_allocation.peer_id`) asynchronously on the confined module thread.
    fn peer_id(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::membership_allocation::PeerIdRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::membership_allocation::PeerIdResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `serve` (`membership_allocation.serve`) asynchronously on the confined module thread.
    fn serve(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::membership_allocation::ServeRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::membership_allocation::ServeResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `status` (`membership_allocation.status`) asynchronously on the confined module thread.
    fn status(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::membership_allocation::StatusRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::membership_allocation::StatusResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Auth_verifier_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Auth_verifier_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("auth_type"), unsafe { sdk__::arena::in_text(s__.auth_type)? })); f__.pc = 1; }
        1 => { if !s__.has_config_json { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("config_json"), unsafe { sdk__::arena::in_text(s__.config_json)? })); f__.pc = 2; }
        2 => { if !s__.has_module { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("module"), unsafe { sdk__::arena::in_text(s__.module)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Auth_verifier_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Auth_verifier_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("auth_type").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.auth_type = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("config_json") else { d__.has_config_json = false; f__.pc = 2; continue; }; d__.has_config_json = true; d__.config_json = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("module") else { d__.has_module = false; f__.pc = 3; continue; }; d__.has_module = true; d__.module = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Failure_code_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Failure_code_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("advertise_failed"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("failed"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("invalid_request"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("mount_failed"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not_ready"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_allocation_Failure_code_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Failure_code_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Failure_code_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_allocation::FailureCode as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        4 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Failure_code_t, (&raw const s__.code).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("code"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("detail"), unsafe { sdk__::arena::in_text(s__.detail)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Failure_code_t, fv__, (&raw mut d__.code).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("detail").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.detail = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Peer_id_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Peer_id_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.listen_addrs, s__.listen_addrs_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.listen_addrs.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("listen_addrs"), out__.finish())); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("peer_id"), unsafe { sdk__::arena::in_text(s__.peer_id)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Peer_id_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Peer_id_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("listen_addrs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_membership_allocation_Multiaddr_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.listen_addrs = buf__.cast_const(); d__.listen_addrs_count = xs__.len(); f__.pc = 1; }
        1 => { let fv__ = f__.v.get("peer_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peer_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Registry_entry_AR_Map_config_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Registry_entry_AR_Map_config_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("config"), unsafe { sdk__::arena::in_text(s__.config)? })); f__.pc = 1; }
        1 => { if !s__.has_max_rate_limit { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("max_rate_limit"), sdk__::cbor::Value::Uint(s__.max_rate_limit))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Registry_entry_AR_Map_config_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Registry_entry_AR_Map_config_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("config").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.config = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("max_rate_limit") else { d__.has_max_rate_limit = false; f__.pc = 2; continue; }; d__.has_max_rate_limit = true; d__.max_rate_limit = sdk__::convert::out_u64(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Serve_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Serve_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_advertise_error { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("advertise_error"), unsafe { sdk__::arena::in_text(s__.advertise_error)? })); f__.pc = 1; }
        1 => { if !s__.has_advertise_pending { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("advertise_pending"), sdk__::cbor::Value::Bool(s__.advertise_pending))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("advertised"), sdk__::cbor::Value::Bool(s__.advertised))); f__.pc = 3; }
        3 => { if !s__.has_advertised_to_peers { f__.pc = 4; continue; } f__.entries.push((sdk__::cbor::Value::text("advertised_to_peers"), sdk__::cbor::Value::Uint(u64::from(s__.advertised_to_peers)))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("mounted"), sdk__::cbor::Value::Bool(s__.mounted))); f__.pc = 5; }
        5 => { let n__ = sdk__::arena::counted(s__.registries, s__.registries_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.registries.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("registries"), out__.finish())); f__.pc = 6; }
        6 => { if !s__.has_service_data { f__.pc = 7; continue; } f__.entries.push((sdk__::cbor::Value::text("service_data"), unsafe { sdk__::arena::in_text(s__.service_data)? })); f__.pc = 7; }
        7 => { if !s__.has_service_id { f__.pc = 8; continue; } f__.entries.push((sdk__::cbor::Value::text("service_id"), unsafe { sdk__::arena::in_text(s__.service_id)? })); f__.pc = 8; }
        8 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Serve_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Serve_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("advertise_error") else { d__.has_advertise_error = false; f__.pc = 1; continue; }; d__.has_advertise_error = true; d__.advertise_error = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("advertise_pending") else { d__.has_advertise_pending = false; f__.pc = 2; continue; }; d__.has_advertise_pending = true; d__.advertise_pending = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("advertised").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.advertised = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("advertised_to_peers") else { d__.has_advertised_to_peers = false; f__.pc = 4; continue; }; d__.has_advertised_to_peers = true; d__.advertised_to_peers = sdk__::convert::out_u32(fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("mounted").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.mounted = sdk__::convert::out_bool(fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("registries").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_membership_allocation_Account_ref_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.registries = buf__.cast_const(); d__.registries_count = xs__.len(); f__.pc = 6; }
        6 => { let ::core::option::Option::Some(fv__) = f__.v.get("service_data") else { d__.has_service_data = false; f__.pc = 7; continue; }; d__.has_service_data = true; d__.service_data = sdk__::convert::out_text(a__, fv__)?; f__.pc = 7; }
        7 => { let ::core::option::Option::Some(fv__) = f__.v.get("service_id") else { d__.has_service_id = false; f__.pc = 8; continue; }; d__.has_service_id = true; d__.service_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 8; }
        8 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 9; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Status_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Status_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("advertised"), sdk__::cbor::Value::Bool(s__.advertised))); f__.pc = 1; }
        1 => { let n__ = sdk__::arena::counted(s__.listen_addrs, s__.listen_addrs_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.listen_addrs.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("listen_addrs"), out__.finish())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("mounted"), sdk__::cbor::Value::Bool(s__.mounted))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("peer_id"), unsafe { sdk__::arena::in_text(s__.peer_id)? })); f__.pc = 4; }
        4 => { let n__ = sdk__::arena::counted(s__.registries, s__.registries_count)?; let mut out__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.registries.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("registries"), out__.finish())); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Status_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Status_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("advertised").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.advertised = sdk__::convert::out_bool(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("listen_addrs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_membership_allocation_Multiaddr_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.listen_addrs = buf__.cast_const(); d__.listen_addrs_count = xs__.len(); f__.pc = 2; }
        2 => { let fv__ = f__.v.get("mounted").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.mounted = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("peer_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peer_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("registries").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_membership_allocation_Account_ref_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.registries = buf__.cast_const(); d__.registries_count = xs__.len(); f__.pc = 5; }
        5 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Peer_id_response_AR_Failed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Peer_id_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Peer_id_response_AR_Failed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Peer_id_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Registry_entry_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Registry_entry_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Registry_entry_AR_Map_config_t, (unsafe { &raw const s__.value.arm_Map_config }).cast(), f__.depth + 1))) }
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(unsafe { sdk__::arena::in_text(unsafe { s__.value.arm_membership_allocation_Account_ref })? })),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_allocation_Registry_entry_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Registry_entry_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Registry_entry_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_allocation::RegistryEntry as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Registry_entry_AR_Map_config_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_config }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; d__.value.arm_membership_allocation_Account_ref = sdk__::convert::out_text(a__, f__.v)?; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Serve_response_AR_Failed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Serve_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Serve_response_AR_Failed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Serve_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Status_response_AR_Failed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Status_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Status_response_AR_Failed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Status_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Peer_id_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Peer_id_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Peer_id_response_AR_Failed_t, (unsafe { &raw const s__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Peer_id_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_allocation_Peer_id_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Peer_id_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Peer_id_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_allocation::PeerIdResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Peer_id_response_AR_Failed_t, f__.v, (unsafe { &raw mut d__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Peer_id_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Serve_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Serve_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Serve_response_AR_Failed_t, (unsafe { &raw const s__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Serve_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_allocation_Serve_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Serve_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Serve_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_allocation::ServeResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Serve_response_AR_Failed_t, f__.v, (unsafe { &raw mut d__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Serve_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_allocation_Status_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_allocation_Status_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Status_response_AR_Failed_t, (unsafe { &raw const s__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Status_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_allocation_Status_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_allocation_Status_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_allocation_Status_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_allocation::StatusResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Status_response_AR_Failed_t, f__.v, (unsafe { &raw mut d__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Status_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.
#[derive(Debug)]
pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);

#[rustfmt::skip]
impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {
    const DECLARES_EVENTS: bool = false;
    const ACCEPTS_ADMISSION_REFERENCE: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    type Instance = M;

    fn create(mut init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::membership_allocation::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__)
    }

    fn destroy(instance: M) { M::destroy(instance); }

    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {
        match bare {
            "peer_id" => {
                let req__ = sdk__::provider::decode_request::<t__::membership_allocation::PeerIdRequest>(params, false)?;
                let resp__ = instance.peer_id(req__)?;
                sdk__::provider::encode_checked_response::<t__::membership_allocation::PeerIdResponse>(&resp__, false)
            }
            "serve" => {
                let req__ = sdk__::provider::decode_request::<t__::membership_allocation::ServeRequest>(params, false)?;
                let resp__ = instance.serve(req__)?;
                sdk__::provider::encode_checked_response::<t__::membership_allocation::ServeResponse>(&resp__, false)
            }
            "status" => {
                let req__ = sdk__::provider::decode_request::<t__::membership_allocation::StatusRequest>(params, false)?;
                let resp__ = instance.status(req__)?;
                sdk__::provider::encode_checked_response::<t__::membership_allocation::StatusResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_0__: *mut t__::C::logos_membership_allocation_Peer_id_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_membership_allocation_Peer_id_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_allocation::PeerIdRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.peer_id(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_allocation::PeerIdResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_membership_allocation_Peer_id_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Peer_id_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_18__: *mut t__::C::logos_membership_allocation_Serve_response_t = unsafe { *params[18].cast::<*mut t__::C::logos_membership_allocation_Serve_response_t>() };
                if out_18__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(8);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: bool = unsafe { *params[1].cast::<bool>() }; entries__.entry("advertise", sdk__::cbor::Value::Bool(val__)); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_membership_allocation_Multiaddr_t = unsafe { *params[3].cast::<*const t__::C::logos_membership_allocation_Multiaddr_t>() }; let lc__: usize = unsafe { *params[4].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *lp__.add(i__) }; xs__.push(unsafe { sdk__::arena::in_text(el__)? }); } entries__.entry("advertise_addrs", xs__.finish()); }
                    let pres__ = unsafe { *params[5].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_membership_allocation_Auth_verifier_t = unsafe { *params[6].cast::<*const t__::C::logos_membership_allocation_Auth_verifier_t>() }; let lc__: usize = unsafe { *params[7].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Auth_verifier_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("auth_verifiers", xs__.finish()); }
                    let val__: t__::C::logos_membership_allocation_Account_ref_t = unsafe { *params[8].cast::<t__::C::logos_membership_allocation_Account_ref_t>() }; entries__.entry("config", unsafe { sdk__::arena::in_text(val__)? });
                    let pres__ = unsafe { *params[9].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[10].cast::<u64>() }; entries__.entry("confirm_budget_sec", sdk__::cbor::Value::Uint(val__)); }
                    let pres__ = unsafe { *params[11].cast::<bool>() }; if pres__ { let val__: u32 = unsafe { *params[12].cast::<u32>() }; entries__.entry("max_queue_depth", sdk__::cbor::Value::Uint(u64::from(val__))); }
                    let pres__ = unsafe { *params[13].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[14].cast::<u64>() }; entries__.entry("max_rate_limit", sdk__::cbor::Value::Uint(val__)); }
                    let pres__ = unsafe { *params[15].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_membership_allocation_Registry_entry_t = unsafe { *params[16].cast::<*const t__::C::logos_membership_allocation_Registry_entry_t>() }; let lc__: usize = unsafe { *params[17].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Registry_entry_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("registries", xs__.finish()); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_allocation::ServeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.serve(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_allocation::ServeResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_18__: t__::C::logos_membership_allocation_Serve_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Serve_response_t, &resp_val__, (&raw mut loc_18__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_18__ = loc_18__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_0__: *mut t__::C::logos_membership_allocation_Status_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_membership_allocation_Status_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_allocation::StatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.status(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_allocation::StatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_membership_allocation_Status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Status_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            _ => sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index"),
        }
    }
}

/// Confined-mode runtime bridge for `logos_sdk::async_provider::ConfinedHooks<ConfinedRuntime<M>>`.
pub struct ConfinedRuntime<M>(::std::rc::Rc<M>);

#[rustfmt::skip]
impl<M: ConfinedProvider> sdk__::async_provider::ConfinedRuntime for ConfinedRuntime<M> {
    const HAS_EVENTS: bool = false;
    const ACCEPTS_ADMISSION_REFERENCE: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    const CONFIG_LIVE: bool = false;

    fn init(mut init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::membership_allocation::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))
    }

    fn destroy(&self) { self.0.destroy(); }

    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "peer_id" => {
                    let req__ = sdk__::provider::decode_request::<t__::membership_allocation::PeerIdRequest>(&params, false)?;
                    let resp__ = M::peer_id(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::membership_allocation::PeerIdResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "serve" => {
                    let req__ = sdk__::provider::decode_request::<t__::membership_allocation::ServeRequest>(&params, false)?;
                    let resp__ = M::serve(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::membership_allocation::ServeResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "status" => {
                    let req__ = sdk__::provider::decode_request::<t__::membership_allocation::StatusRequest>(&params, false)?;
                    let resp__ = M::status(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::membership_allocation::StatusResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_0__: *mut t__::C::logos_membership_allocation_Peer_id_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_membership_allocation_Peer_id_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_allocation::PeerIdRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::peer_id(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_allocation::PeerIdResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_membership_allocation_Peer_id_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Peer_id_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_membership_allocation_Peer_id_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_18__: *mut t__::C::logos_membership_allocation_Serve_response_t = unsafe { *params[18].cast::<*mut t__::C::logos_membership_allocation_Serve_response_t>() };
                if out_18__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(8);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: bool = unsafe { *params[1].cast::<bool>() }; entries__.entry("advertise", sdk__::cbor::Value::Bool(val__)); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_membership_allocation_Multiaddr_t = unsafe { *params[3].cast::<*const t__::C::logos_membership_allocation_Multiaddr_t>() }; let lc__: usize = unsafe { *params[4].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *lp__.add(i__) }; xs__.push(unsafe { sdk__::arena::in_text(el__)? }); } entries__.entry("advertise_addrs", xs__.finish()); }
                    let pres__ = unsafe { *params[5].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_membership_allocation_Auth_verifier_t = unsafe { *params[6].cast::<*const t__::C::logos_membership_allocation_Auth_verifier_t>() }; let lc__: usize = unsafe { *params[7].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Auth_verifier_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("auth_verifiers", xs__.finish()); }
                    let val__: t__::C::logos_membership_allocation_Account_ref_t = unsafe { *params[8].cast::<t__::C::logos_membership_allocation_Account_ref_t>() }; entries__.entry("config", unsafe { sdk__::arena::in_text(val__)? });
                    let pres__ = unsafe { *params[9].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[10].cast::<u64>() }; entries__.entry("confirm_budget_sec", sdk__::cbor::Value::Uint(val__)); }
                    let pres__ = unsafe { *params[11].cast::<bool>() }; if pres__ { let val__: u32 = unsafe { *params[12].cast::<u32>() }; entries__.entry("max_queue_depth", sdk__::cbor::Value::Uint(u64::from(val__))); }
                    let pres__ = unsafe { *params[13].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[14].cast::<u64>() }; entries__.entry("max_rate_limit", sdk__::cbor::Value::Uint(val__)); }
                    let pres__ = unsafe { *params[15].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_membership_allocation_Registry_entry_t = unsafe { *params[16].cast::<*const t__::C::logos_membership_allocation_Registry_entry_t>() }; let lc__: usize = unsafe { *params[17].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let v__ = unsafe { sdk__::convert::run_in(sdk__::convert::InFrame::new(c_in_logos_membership_allocation_Registry_entry_t, lp__.add(i__).cast(), 2))? }; xs__.push(v__); } entries__.entry("registries", xs__.finish()); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_allocation::ServeRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_18_addr__ = out_18__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::serve(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_allocation::ServeResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_18__: t__::C::logos_membership_allocation_Serve_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Serve_response_t, &resp_val__, (&raw mut loc_18__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_18_addr__ as *mut t__::C::logos_membership_allocation_Serve_response_t) = loc_18__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_0__: *mut t__::C::logos_membership_allocation_Status_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_membership_allocation_Status_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_allocation::StatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::status(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_allocation::StatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_membership_allocation_Status_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_allocation_Status_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_membership_allocation_Status_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
