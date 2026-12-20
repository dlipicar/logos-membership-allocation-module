//! Bridges `paymaster_lp`'s `extern "C"` `lp_*` hooks to:
//! 1. Embedded `own_node` for `"libp2p_module"` (zero external `libp2p_module` dependency);
//! 2. Pinned `lez_rln_module` typed client (`logos-sdk-gen` bindings + contract root extracted
//!    directly from the mirrored `lez_rln_module.cddl` / `.lcnbd`) for `"rln_lez_module"` and
//!    `"lez_rln_module"` (`MA-C1`);
//! 3. Dynamic Logos Core `RouteSet` discovery for optional external `auth_verifiers[].module`
//!    providers, rejecting reserved module names (`MA-C4`).
//!
//! All `lp_*` symbols are kept internal to this cdylib via the canonical linker export list
//! (`membership_allocation_module.map` / `.exports`).

#[allow(unsafe_code, warnings)]
#[path = "generated/lez_rln_module_types.rs"]
pub mod lez_rln_module_types;

#[allow(unsafe_code, warnings)]
#[path = "generated/lez_rln_module_client.rs"]
pub mod lez_rln_module_client;

use ::logos_sdk as sdk;
use lez_rln_module_client::Client as LezRlnClient;
use lez_rln_module_types::lez_rln as lez;
use sdk::cbor::{self, DecodeOptions};
use sdk::consumer::{PreparedCall, Route, RouteSet};
use sdk::executor::{spawn_local, Poster};
use sdk::failure::{ErrorCode, Failure};
use sdk::common::logos::SchemaCommitment;
use sdk::runtime_control::logos::runtime::ModuleName;
use sdk::runtime_control::logos::runtime_control::{
    DescribeProviderRequest, DescribeProviderResponse, EstablishRouteRequest,
    EstablishRouteResponse, ListModulesRequest, ListModulesResponse,
    ProviderRequirementCardinality, RouteAccess, RouteState, State,
};
use sdk::typed::BoundedText;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::task::{Context, Poll, Waker};
#[cfg(not(test))]
use std::time::Duration;

const LP_OK: c_int = 0;
const LP_ERR: c_int = -1;
const LEZ_RLN_ROUTE_KEY: &str = "__pinned_lez_rln_module__";

/// Compiled description emitted from the mirrored `lez_rln_module.cddl` by `lcn-common describe`.
/// Used to extract `schema_root` and `schema_cbor` without hand-typed root constants.
static LEZ_RLN_LCNBD: &[u8] = include_bytes!("generated/lez_rln_module.lcnbd");

pub const RESERVED_VERIFIER_MODULES: &[&str] = &[
    "lez_rln_module",
    "rln_lez_module",
    "membership_allocation_module",
    "libp2p_module",
];

/// Returns true if `module` is a reserved module name that must not be configured as an
/// external auth-verifier module (`MA-C4`).
pub fn is_reserved_verifier_module(module: &str) -> bool {
    let trimmed = module.trim();
    RESERVED_VERIFIER_MODULES
        .iter()
        .any(|reserved| trimmed.eq_ignore_ascii_case(reserved))
}

fn is_registry_target(target: &str) -> bool {
    target == "rln_lez_module" || target == "lez_rln_module"
}

pub struct PinnedContract {
    pub schema_root: [u8; 32],
    pub schema_cbor: Vec<u8>,
}

/// Extract the pinned `lez_rln_module` contract root and materialize-ready schema CBOR directly
/// from the mirrored `lez_rln_module.lcnbd` description.
pub fn lez_rln_pinned_contract() -> Result<&'static PinnedContract, String> {
    static PINNED: OnceLock<Result<PinnedContract, String>> = OnceLock::new();
    PINNED
        .get_or_init(|| {
            let desc = cbor::decode(LEZ_RLN_LCNBD, &DecodeOptions::PAYLOAD)
                .map_err(|_| "lez_rln_module.lcnbd is not valid CBOR".to_owned())?;
            let surface_bytes = desc
                .get("binding")
                .and_then(|b| b.get("call_surface"))
                .and_then(cbor::Value::as_bytes)
                .ok_or_else(|| "lez_rln_module.lcnbd missing binding.call_surface".to_owned())?;
            let surface = cbor::decode(surface_bytes, &DecodeOptions::PAYLOAD)
                .map_err(|_| "lez_rln_module call_surface is not valid CBOR".to_owned())?;
            let root_bytes = surface
                .get("primary")
                .and_then(|p| p.get("commitment"))
                .and_then(|c| c.get("schema_root"))
                .and_then(cbor::Value::as_bytes)
                .ok_or_else(|| "lez_rln_module call_surface missing schema_root".to_owned())?;
            let schema_root = <[u8; 32]>::try_from(root_bytes)
                .map_err(|_| "lez_rln_module schema_root is not 32 bytes".to_owned())?;
            let schema_cbor = schema_cbor_from_surface(surface_bytes)
                .map_err(|f| format!("lez_rln_module schema_cbor: {}", failure_msg(&f)))?;
            Ok(PinnedContract {
                schema_root,
                schema_cbor,
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

type LpResultCb = extern "C" fn(ok: c_int, json: *const c_char, user_data: *mut c_void);

static NEXT_REQ_KEY: AtomicU64 = AtomicU64::new(1);

struct RouteDispatcher {
    id: u64,
    route_set: Arc<RouteSet>,
    poster: Poster,
    routes: Mutex<HashMap<String, Route>>,
}

static DISPATCHER: Mutex<Option<Arc<RouteDispatcher>>> = Mutex::new(None);
static NEXT_DISPATCHER_ID: AtomicU64 = AtomicU64::new(1);

pub(crate) struct DispatcherGuard {
    id: u64,
}

impl Drop for DispatcherGuard {
    fn drop(&mut self) {
        let mut guard = DISPATCHER.lock().unwrap_or_else(|e| e.into_inner());
        if guard.as_ref().is_some_and(|d| d.id == self.id) {
            *guard = None;
        }
    }
}

pub(crate) fn install_dispatcher(route_set: Arc<RouteSet>, poster: Poster) -> DispatcherGuard {
    let id = NEXT_DISPATCHER_ID.fetch_add(1, Ordering::Relaxed);
    let dispatcher = Arc::new(RouteDispatcher {
        id,
        route_set,
        poster,
        routes: Mutex::new(HashMap::new()),
    });
    *DISPATCHER.lock().unwrap_or_else(|e| e.into_inner()) = Some(dispatcher);
    DispatcherGuard { id }
}

struct OneshotState<T> {
    value: Option<T>,
    waker: Option<Waker>,
}

struct OneshotSlot<T> {
    state: Mutex<OneshotState<T>>,
}

impl<T> OneshotSlot<T> {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(OneshotState {
                value: None,
                waker: None,
            }),
        })
    }

    fn send(&self, val: T) {
        let waker = {
            let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if g.value.is_some() {
                return;
            }
            g.value = Some(val);
            g.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

struct CallFuture<T> {
    _call: PreparedCall,
    slot: Arc<OneshotSlot<Result<T, Failure>>>,
}

impl<T> Future for CallFuture<T> {
    type Output = Result<T, Failure>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut g = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = g.value.take() {
            return Poll::Ready(v);
        }
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

async fn rc_typed<Req, Resp>(
    route_set: &RouteSet,
    method: &str,
    req: &Req,
) -> Result<Resp, Failure>
where
    Req: sdk::typed::Typed,
    Resp: sdk::typed::Typed + Send + 'static,
{
    let slot = OneshotSlot::<Result<Resp, Failure>>::new();
    let slot_tx = Arc::clone(&slot);
    let call = route_set.prepare_rc_typed(method, req, None, move |res| {
        slot_tx.send(res);
    })?;
    call.submit();
    CallFuture { _call: call, slot }.await
}

fn schema_cbor_from_surface(surface: &[u8]) -> Result<Vec<u8>, Failure> {
    let val = cbor::decode(surface, &DecodeOptions::PAYLOAD)
        .map_err(|_| Failure::module("provider surface is not valid CBOR"))?;
    let primary = val
        .get("primary")
        .ok_or_else(|| Failure::module("provider surface has no primary contract"))?;
    let schema_text = primary
        .get("document")
        .or_else(|| primary.get("schema"))
        .and_then(cbor::Value::as_str)
        .ok_or_else(|| Failure::module("provider surface primary has no document text"))?;

    let mut out = Vec::with_capacity(schema_text.len() + 64);
    cbor::write_map_head(&mut out, 3);
    cbor::write_text(&mut out, "schema");
    cbor::write_text(&mut out, schema_text);
    cbor::write_text(&mut out, "interface_schemas");
    if let Some(ifaces) = val.get("interfaces").and_then(cbor::Value::as_array) {
        cbor::write_array_head(&mut out, ifaces.len());
        for iface in ifaces {
            if let (Some(doc), Some(commit)) = (
                iface.get("document").and_then(cbor::Value::as_str),
                iface.get("commitment"),
            ) {
                cbor::write_map_head(&mut out, 2);
                cbor::write_text(&mut out, "schema");
                cbor::write_text(&mut out, doc);
                cbor::write_text(&mut out, "commitment");
                write_cbor_value(&mut out, commit);
            } else {
                write_cbor_value(&mut out, iface);
            }
        }
    } else {
        cbor::write_array_head(&mut out, 0);
    }
    cbor::write_text(&mut out, "supporting_schemas");
    if let Some(supp) = primary
        .get("supporting_schemas")
        .and_then(cbor::Value::as_array)
    {
        cbor::write_array_head(&mut out, supp.len());
        for s in supp {
            if let (Some(doc), Some(commit)) = (
                s.get("document").and_then(cbor::Value::as_str),
                s.get("commitment"),
            ) {
                cbor::write_map_head(&mut out, 2);
                cbor::write_text(&mut out, "schema");
                cbor::write_text(&mut out, doc);
                cbor::write_text(&mut out, "commitment");
                write_cbor_value(&mut out, commit);
            } else {
                write_cbor_value(&mut out, s);
            }
        }
    } else {
        cbor::write_array_head(&mut out, 0);
    }
    Ok(out)
}

fn write_cbor_value(out: &mut Vec<u8>, v: &cbor::Value) {
    match v {
        cbor::Value::Uint(u) => cbor::write_uint(out, *u),
        cbor::Value::Nint(n) => cbor::write_head(out, 1, *n),
        cbor::Value::Bytes(b) => cbor::write_bytes(out, b),
        cbor::Value::Text { bytes, .. } => {
            cbor::write_head(out, 3, bytes.len() as u64);
            out.extend_from_slice(bytes);
        }
        cbor::Value::Bool(b) => cbor::write_bool(out, *b),
        cbor::Value::Array(xs) => {
            cbor::write_array_head(out, xs.len());
            for x in xs {
                write_cbor_value(out, x);
            }
        }
        cbor::Value::Map(entries) => {
            let mut sorted: Vec<(&cbor::Value, &cbor::Value, Vec<u8>)> = entries
                .iter()
                .map(|(k, v)| {
                    let mut kb = Vec::new();
                    write_cbor_value(&mut kb, k);
                    (k, v, kb)
                })
                .collect();
            sorted.sort_by(|a, b| a.2.len().cmp(&b.2.len()).then_with(|| a.2.cmp(&b.2)));
            cbor::write_map_head(out, sorted.len());
            for (_, v, kb) in sorted {
                out.extend_from_slice(&kb);
                write_cbor_value(out, v);
            }
        }
    }
}

pub(crate) fn json_to_cbor(v: &Value) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    write_json_as_cbor(&mut out, v)?;
    Ok(out)
}

fn write_json_as_cbor(out: &mut Vec<u8>, v: &Value) -> Result<(), String> {
    match v {
        Value::Null => return Err("null is unsupported in Logos deterministic CBOR".into()),
        Value::Bool(b) => cbor::write_bool(out, *b),
        Value::Number(n) => {
            if let Some(u) = n.as_u64() {
                cbor::write_uint(out, u);
            } else if let Some(i) = n.as_i64() {
                cbor::write_int(out, i);
            } else {
                return Err("floating-point numbers are unsupported in Logos CBOR".into());
            }
        }
        Value::String(s) => cbor::write_text(out, s),
        Value::Array(xs) => {
            let non_null: Vec<&Value> = xs.iter().filter(|x| !x.is_null()).collect();
            cbor::write_array_head(out, non_null.len());
            for x in non_null {
                write_json_as_cbor(out, x)?;
            }
        }
        Value::Object(map) => {
            let mut entries: Vec<(&str, &Value)> = map
                .iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k.as_str(), v))
                .collect();
            entries.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(b.0)));
            cbor::write_map_head(out, entries.len());
            for (k, val) in entries {
                cbor::write_text(out, k);
                write_json_as_cbor(out, val)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn cbor_to_json(v: &cbor::Value) -> Value {
    match v {
        cbor::Value::Bool(b) => Value::Bool(*b),
        cbor::Value::Uint(u) => json!(*u),
        cbor::Value::Nint(n) => json!(-1i128 - (*n as i128)),
        cbor::Value::Text { bytes, .. } => {
            Value::String(String::from_utf8_lossy(bytes).into_owned())
        }
        cbor::Value::Bytes(b) => Value::String(hex::encode(b)),
        cbor::Value::Array(xs) => Value::Array(xs.iter().map(cbor_to_json).collect()),
        cbor::Value::Map(entries) => {
            let mut map = serde_json::Map::new();
            for (k, val) in entries {
                if let Some(ks) = k.as_str() {
                    map.insert(ks.to_owned(), cbor_to_json(val));
                }
            }
            Value::Object(map)
        }
    }
}

// -- MA-C1: lez_rln_module dialect translation ------------------------------------------------

/// Translate a `lez_rln_module` `MapFailure { failure }` back into the crate dialect expected by
/// upstream `rust-lib/src/server.rs` (`MA-C1`).
///
/// - The 5 typed refusal codes (`invalid-commitment`, `invalid-rate-limit`, `registry-full`,
///   `tree-full`, `insufficient-balance`) map to `Ok({"error": "<snake_case_kind>: <detail>"})`
///   so `server.rs`'s refusal classifier preserves exact error kinds end-to-end.
/// - `"failed"` with a `"send_failed:"` detail maps to `Ok({"error": "<detail>"})` so
///   `server.rs`'s sequencer retry and ambiguous-send confirmation polling remain intact.
/// - Other `"failed"`, `"stopping"`, and `"too-large"` failures return `Err((lp_code, detail))`
///   so `paymaster_lp` reports `LP_ERR` (`CallError::Failed`).
pub fn translate_lez_rln_failure(failure: &lez::Failure) -> Result<String, (String, String)> {
    let detail = failure
        .detail
        .as_ref()
        .map(|d| d.as_str().trim())
        .filter(|s| !s.is_empty());

    let refusal_kind = match failure.code {
        lez::FailureCode::InvalidCommitment => Some("invalid_commitment"),
        lez::FailureCode::InvalidRateLimit => Some("invalid_rate_limit"),
        lez::FailureCode::RegistryFull => Some("registry_full"),
        lez::FailureCode::TreeFull => Some("tree_full"),
        lez::FailureCode::InsufficientBalance => Some("insufficient_balance"),
        lez::FailureCode::Failed | lez::FailureCode::Stopping | lez::FailureCode::TooLarge => None,
    };

    if let Some(kind) = refusal_kind {
        let msg = match detail {
            Some(d) => format!("{kind}: {d}"),
            None => kind.to_owned(),
        };
        return Ok(json!({ "error": msg }).to_string());
    }

    match failure.code {
        lez::FailureCode::Failed => {
            if let Some(d) = detail {
                if d.starts_with("send_failed:") {
                    return Ok(json!({ "error": d }).to_string());
                }
                Err(("call_failed".to_owned(), d.to_owned()))
            } else {
                Err(("call_failed".to_owned(), "lez_rln_module call failed".to_owned()))
            }
        }
        lez::FailureCode::Stopping => Err((
            "object_unavailable".to_owned(),
            detail.unwrap_or("lez_rln_module is stopping").to_owned(),
        )),
        lez::FailureCode::TooLarge => Err((
            "call_failed".to_owned(),
            detail.unwrap_or("lez_rln_module reply too large").to_owned(),
        )),
        _ => unreachable!("handled above"),
    }
}

fn account_ref_arg(arr: &[Value], idx: usize, name: &str) -> Result<lez::AccountRef, (String, String)> {
    let s = arr
        .get(idx)
        .and_then(Value::as_str)
        .ok_or_else(|| ("invalid_args".to_owned(), format!("missing string arg {name}")))?;
    BoundedText::<0, 128>::new(s.to_owned())
        .map(lez::AccountRef)
        .map_err(|_| ("invalid_args".to_owned(), format!("{name} exceeds 128 bytes")))
}

fn bounded_str_arg<const MAX: u64>(
    arr: &[Value],
    idx: usize,
    name: &str,
) -> Result<BoundedText<0, MAX>, (String, String)> {
    let s = arr
        .get(idx)
        .and_then(Value::as_str)
        .ok_or_else(|| ("invalid_args".to_owned(), format!("missing string arg {name}")))?;
    BoundedText::<0, MAX>::new(s.to_owned())
        .map_err(|_| ("invalid_args".to_owned(), format!("{name} exceeds {MAX} bytes")))
}

pub fn parse_get_membership_args(args_json: &str) -> Result<lez::GetMembershipRequest, (String, String)> {
    let arr: Vec<Value> = serde_json::from_str(args_json)
        .map_err(|e| ("invalid_args".to_owned(), format!("get_membership args: {e}")))?;
    Ok(lez::GetMembershipRequest {
        config_account_id: account_ref_arg(&arr, 0, "config_account_id")?,
        id_commitment_hex: bounded_str_arg::<128>(&arr, 1, "id_commitment_hex")?,
    })
}

pub fn parse_register_member_args(args_json: &str) -> Result<lez::RegisterMemberRequest, (String, String)> {
    let arr: Vec<Value> = serde_json::from_str(args_json)
        .map_err(|e| ("invalid_args".to_owned(), format!("register_member args: {e}")))?;
    let rate_raw = arr
        .get(3)
        .and_then(Value::as_u64)
        .ok_or_else(|| ("invalid_args".to_owned(), "missing integer arg rate_limit".to_owned()))?;
    let rate_limit = i64::try_from(rate_raw)
        .map_err(|_| ("invalid_args".to_owned(), "rate_limit exceeds i64::MAX".to_owned()))?;
    Ok(lez::RegisterMemberRequest {
        config_account_id: account_ref_arg(&arr, 0, "config_account_id")?,
        payer_account_id: account_ref_arg(&arr, 1, "payer_account_id")?,
        id_commitment_hex: bounded_str_arg::<128>(&arr, 2, "id_commitment_hex")?,
        rate_limit,
    })
}

pub fn parse_get_registry_bounds_args(
    args_json: &str,
) -> Result<lez::GetRegistryBoundsRequest, (String, String)> {
    let arr: Vec<Value> = serde_json::from_str(args_json)
        .map_err(|e| ("invalid_args".to_owned(), format!("get_registry_bounds args: {e}")))?;
    Ok(lez::GetRegistryBoundsRequest {
        config_account_id: account_ref_arg(&arr, 0, "config_account_id")?,
    })
}

pub fn parse_check_registry_args(
    args_json: &str,
) -> Result<lez::CheckRegistryRequest, (String, String)> {
    let arr: Vec<Value> = serde_json::from_str(args_json)
        .map_err(|e| ("invalid_args".to_owned(), format!("check_registry args: {e}")))?;
    Ok(lez::CheckRegistryRequest {
        config_account_id: account_ref_arg(&arr, 0, "config_account_id")?,
    })
}

/// Establish and cache a pinned route to `lez_rln_module` using its contract root directly
/// (`MA-C1`: zero `list_modules` / `describe_provider` needed).
async fn ensure_lez_rln_route(dispatcher: &Arc<RouteDispatcher>) -> Result<Route, Failure> {
    if let Some(existing) = dispatcher
        .routes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(LEZ_RLN_ROUTE_KEY)
        .cloned()
    {
        return Ok(existing);
    }
    let pinned = lez_rln_pinned_contract().map_err(Failure::module)?;
    let key = NEXT_REQ_KEY.fetch_add(1, Ordering::Relaxed);
    let est_req = EstablishRouteRequest {
        request_key: BoundedText::<1, 128>::new(format!("ma-lez-rln-{key}")).expect("short key"),
        contract: SchemaCommitment {
            schema_root: pinned.schema_root,
        },
        cardinality: ProviderRequirementCardinality::Single,
        provider: None,
        access: RouteAccess {
            methods: None,
            publish_events: None,
            subscribe_events: None,
        },
    };
    let est: EstablishRouteResponse =
        rc_typed(&dispatcher.route_set, "establish_route", &est_req).await?;
    let route_rec = est
        .routes
        .into_iter()
        .find(|r| r.state == RouteState::Ready)
        .ok_or_else(|| Failure::new(ErrorCode::NotReady, "no ready lez_rln_module route"))?;

    let weak_disp = Arc::downgrade(dispatcher);
    let route = dispatcher.route_set.materialize(
        route_rec.route.0.as_str(),
        pinned.schema_root,
        &pinned.schema_cbor,
        Some(Box::new(move |_| {
            if let Some(d) = weak_disp.upgrade() {
                if let Some(old) = d
                    .routes
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(LEZ_RLN_ROUTE_KEY)
                {
                    old.release();
                }
            }
        })),
    )?;
    dispatcher
        .routes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(LEZ_RLN_ROUTE_KEY.to_owned(), route.clone());
    Ok(route)
}

async fn invoke_lez_rln(
    dispatcher: Arc<RouteDispatcher>,
    method: String,
    args_json: String,
    timeout_ms: Option<u64>,
) -> Result<String, (String, String)> {
    let route = ensure_lez_rln_route(&dispatcher)
        .await
        .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
    let client = LezRlnClient::new(route);
    match method.as_str() {
        "get_membership" => {
            let req = parse_get_membership_args(&args_json)?;
            let slot = OneshotSlot::<Result<lez::GetMembershipResponse, Failure>>::new();
            let slot_tx = Arc::clone(&slot);
            let call = client
                .prepare_get_membership(&req, timeout_ms, move |res| slot_tx.send(res))
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            call.submit();
            let resp = CallFuture { _call: call, slot }
                .await
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            match resp {
                lez::GetMembershipResponse::MapValue(v) => Ok(v.value.as_str().to_owned()),
                lez::GetMembershipResponse::MapFailure(f) => translate_lez_rln_failure(&f.failure),
            }
        }
        "register_member" => {
            let req = parse_register_member_args(&args_json)?;
            let slot = OneshotSlot::<Result<lez::RegisterMemberResponse, Failure>>::new();
            let slot_tx = Arc::clone(&slot);
            let call = client
                .prepare_register_member(&req, timeout_ms, move |res| slot_tx.send(res))
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            call.submit();
            let resp = CallFuture { _call: call, slot }
                .await
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            match resp {
                lez::RegisterMemberResponse::MapValue(v) => Ok(v.value.as_str().to_owned()),
                lez::RegisterMemberResponse::MapFailure(f) => translate_lez_rln_failure(&f.failure),
            }
        }
        "get_registry_bounds" => {
            let req = parse_get_registry_bounds_args(&args_json)?;
            let slot = OneshotSlot::<Result<lez::GetRegistryBoundsResponse, Failure>>::new();
            let slot_tx = Arc::clone(&slot);
            let call = client
                .prepare_get_registry_bounds(&req, timeout_ms, move |res| slot_tx.send(res))
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            call.submit();
            let resp = CallFuture { _call: call, slot }
                .await
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            match resp {
                lez::GetRegistryBoundsResponse::MapValue(v) => Ok(v.value.as_str().to_owned()),
                lez::GetRegistryBoundsResponse::MapFailure(f) => {
                    translate_lez_rln_failure(&f.failure)
                }
            }
        }
        "check_registry" => {
            let req = parse_check_registry_args(&args_json)?;
            let slot = OneshotSlot::<Result<lez::CheckRegistryResponse, Failure>>::new();
            let slot_tx = Arc::clone(&slot);
            let call = client
                .prepare_check_registry(&req, timeout_ms, move |res| slot_tx.send(res))
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            call.submit();
            let resp = CallFuture { _call: call, slot }
                .await
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            match resp {
                lez::CheckRegistryResponse::MapValue(v) => Ok(v.value.as_str().to_owned()),
                lez::CheckRegistryResponse::MapFailure(f) => translate_lez_rln_failure(&f.failure),
            }
        }
        "wallet_status" => {
            let req = lez::WalletStatusRequest {};
            let slot = OneshotSlot::<Result<lez::WalletStatusResponse, Failure>>::new();
            let slot_tx = Arc::clone(&slot);
            let call = client
                .prepare_wallet_status(&req, timeout_ms, move |res| slot_tx.send(res))
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            call.submit();
            let resp = CallFuture { _call: call, slot }
                .await
                .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
            match resp {
                lez::WalletStatusResponse::MapValue(v) => Ok(v.value.as_str().to_owned()),
                lez::WalletStatusResponse::MapFailure(f) => translate_lez_rln_failure(&f.failure),
            }
        }
        other => Err((
            "invalid_args".to_owned(),
            format!("unsupported lez_rln_module method: {other}"),
        )),
    }
}

// -- External auth-verifier dynamic route -----------------------------------------------------

fn encode_auth_args(args_json: &str) -> Result<Vec<u8>, String> {
    let parsed: Value =
        serde_json::from_str(args_json).map_err(|e| format!("auth args JSON: {e}"))?;
    let cbor_obj = match parsed {
        Value::Array(mut arr) if arr.len() == 1 => match arr.remove(0) {
            Value::String(inner) => match serde_json::from_str::<Value>(&inner) {
                Ok(Value::Object(map)) => Value::Object(map),
                _ => json!({ "request_json": inner }),
            },
            other @ Value::Object(_) => other,
            other => json!({ "request": other }),
        },
        other @ Value::Object(_) => other,
        other => json!({ "args": other }),
    };
    json_to_cbor(&cbor_obj)
}

async fn ensure_external_verifier_route(
    dispatcher: &Arc<RouteDispatcher>,
    target: &str,
) -> Result<Route, Failure> {
    if is_reserved_verifier_module(target) {
        return Err(Failure::new(
            ErrorCode::NotAuthorised,
            format!("reserved module '{target}' cannot be used as an auth verifier"),
        ));
    }
    if let Some(existing) = dispatcher
        .routes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(target)
        .cloned()
    {
        return Ok(existing);
    }
    let module_name = ModuleName(
        BoundedText::<1, 64>::new(target.to_owned()).map_err(|_| {
            Failure::new(
                ErrorCode::InvalidParams,
                format!("invalid auth verifier module name: {target}"),
            )
        })?,
    );
    let list_req = ListModulesRequest {
        cursor: None,
        instance: None,
        limit: Some(16),
        module: Some(module_name),
    };
    let listed: ListModulesResponse =
        rc_typed(&dispatcher.route_set, "list_modules", &list_req).await?;
    let rec = listed
        .modules
        .into_iter()
        .find(|m| m.state == State::Ready && m.provider.is_some() && m.primary_contract.is_some())
        .ok_or_else(|| {
            Failure::new(
                ErrorCode::NotReady,
                format!("no ready auth verifier module named '{target}'"),
            )
        })?;
    let provider_addr = rec.provider.expect("checked");
    let contract = rec.primary_contract.expect("checked");

    let desc_req = DescribeProviderRequest {
        provider: provider_addr.clone(),
    };
    let desc: DescribeProviderResponse =
        rc_typed(&dispatcher.route_set, "describe_provider", &desc_req).await?;
    let schema_cbor = schema_cbor_from_surface(desc.surface.as_bytes())?;

    let key = NEXT_REQ_KEY.fetch_add(1, Ordering::Relaxed);
    let est_req = EstablishRouteRequest {
        request_key: BoundedText::<1, 128>::new(format!("ma-auth-{key}")).expect("short key"),
        contract: contract.clone(),
        cardinality: ProviderRequirementCardinality::Single,
        provider: Some(provider_addr),
        access: RouteAccess {
            methods: None,
            publish_events: None,
            subscribe_events: None,
        },
    };
    let est: EstablishRouteResponse =
        rc_typed(&dispatcher.route_set, "establish_route", &est_req).await?;
    let route_rec = est
        .routes
        .into_iter()
        .find(|r| r.state == RouteState::Ready)
        .ok_or_else(|| {
            Failure::module(format!(
                "no ready route established for auth verifier '{target}'"
            ))
        })?;

    let target_key = target.to_owned();
    let weak_disp = Arc::downgrade(dispatcher);
    let route = dispatcher.route_set.materialize(
        route_rec.route.0.as_str(),
        contract.schema_root,
        &schema_cbor,
        Some(Box::new(move |_| {
            if let Some(d) = weak_disp.upgrade() {
                if let Some(old) = d
                    .routes
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&target_key)
                {
                    old.release();
                }
            }
        })),
    )?;
    dispatcher
        .routes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(target.to_owned(), route.clone());
    Ok(route)
}

async fn invoke_over_route(
    dispatcher: Arc<RouteDispatcher>,
    target: String,
    method: String,
    args_json: String,
    timeout_ms: Option<u64>,
) -> Result<String, (String, String)> {
    if is_registry_target(&target) {
        return invoke_lez_rln(dispatcher, method, args_json, timeout_ms).await;
    }
    let route = ensure_external_verifier_route(&dispatcher, &target)
        .await
        .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
    let params = encode_auth_args(&args_json).map_err(|e| ("invalid_args".to_owned(), e))?;
    let slot = OneshotSlot::<Result<Vec<u8>, Failure>>::new();
    let slot_tx = Arc::clone(&slot);
    let call = route
        .prepare_raw(&method, &params, timeout_ms, false, move |res| {
            slot_tx.send(res);
        })
        .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
    call.submit();
    let reply_bytes = CallFuture { _call: call, slot }
        .await
        .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
    let val = cbor::decode(&reply_bytes, &DecodeOptions::PAYLOAD).map_err(|_| {
        (
            "call_failed".to_owned(),
            "auth verifier returned invalid CBOR".to_owned(),
        )
    })?;
    let json_val = cbor_to_json(&val);
    Ok(json_val.to_string())
}

fn code_str(code: ErrorCode) -> String {
    match code {
        ErrorCode::InvalidParams => "invalid_args".to_owned(),
        ErrorCode::NotAuthorised => "unauthorized".to_owned(),
        ErrorCode::MethodNotFound | ErrorCode::NotReady => "object_unavailable".to_owned(),
        ErrorCode::Timeout => "timeout".to_owned(),
        _ => "call_failed".to_owned(),
    }
}

fn failure_msg(f: &Failure) -> String {
    match f.message() {
        Some(m) if !m.is_empty() => m.to_owned(),
        _ => format!("{:?}", f.code()),
    }
}

fn error_json(code: &str, message: &str) -> String {
    json!({
        "code": code,
        "message": message,
        "origin": "membership_allocation_module",
    })
    .to_string()
}

fn alloc_c_string(s: &str) -> *mut c_char {
    let clean = s.replace('\0', " ");
    CString::new(clean)
        .map(CString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

#[cfg(not(test))]
fn dispatch_embedded_libp2p(method: &str, args_json: &str) -> String {
    match crate::own_node::call(method, args_json) {
        Ok(val) => json!({ "success": true, "value": val }).to_string(),
        Err(err) => json!({ "success": false, "error": err }).to_string(),
    }
}

struct LpClientBox {
    target: String,
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn lp_client_create(
    target_module: *const c_char,
    _origin_module: *const c_char,
    _target_transport_json: *const c_char,
    _capability_transport_json: *const c_char,
) -> *mut c_void {
    if target_module.is_null() {
        return std::ptr::null_mut();
    }
    let target = unsafe { CStr::from_ptr(target_module) }
        .to_string_lossy()
        .into_owned();
    if target.is_empty() {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new(LpClientBox { target })).cast::<c_void>()
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn lp_invoke(
    client: *mut c_void,
    method: *const c_char,
    args_json: *const c_char,
    timeout_ms: c_int,
    out_result_json: *mut *mut c_char,
    out_error_json: *mut *mut c_char,
) -> c_int {
    if !out_result_json.is_null() {
        unsafe { *out_result_json = std::ptr::null_mut() };
    }
    if !out_error_json.is_null() {
        unsafe { *out_error_json = std::ptr::null_mut() };
    }
    let write_err = |code: &str, msg: &str| {
        if !out_error_json.is_null() {
            unsafe { *out_error_json = alloc_c_string(&error_json(code, msg)) };
        }
        LP_ERR
    };
    if client.is_null() || method.is_null() {
        return write_err("invalid_args", "lp_invoke: null client or method");
    }
    let target = unsafe { &*(client as *const LpClientBox) }.target.clone();
    let method_str = unsafe { CStr::from_ptr(method) }
        .to_string_lossy()
        .into_owned();
    let args_str = if args_json.is_null() {
        "[]".to_owned()
    } else {
        unsafe { CStr::from_ptr(args_json) }
            .to_string_lossy()
            .into_owned()
    };

    if target == crate::lp::LIBP2P_MODULE {
        let env = dispatch_embedded_libp2p(&method_str, &args_str);
        if !out_result_json.is_null() {
            unsafe { *out_result_json = alloc_c_string(&env) };
        }
        return LP_OK;
    }

    let dispatcher = DISPATCHER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(dispatcher) = dispatcher else {
        return write_err(
            "object_unavailable",
            &format!("no route runtime available for target '{target}'"),
        );
    };
    let timeout_opt = u64::try_from(timeout_ms).ok().filter(|&ms| ms > 0);
    let (tx, rx) = mpsc::channel::<Result<String, (String, String)>>();
    let poster = dispatcher.poster.clone();
    let posted = poster.post(move || {
        spawn_local(async move {
            let res =
                invoke_over_route(dispatcher, target, method_str, args_str, timeout_opt).await;
            let _ = tx.send(res);
        });
    });
    if !posted {
        return write_err("object_unavailable", "module is shutting down");
    }
    let wait = Duration::from_millis(timeout_opt.unwrap_or(30_000) + 5_000);
    match rx.recv_timeout(wait) {
        Ok(Ok(json_res)) => {
            if !out_result_json.is_null() {
                unsafe { *out_result_json = alloc_c_string(&json_res) };
            }
            LP_OK
        }
        Ok(Err((code, msg))) => write_err(&code, &msg),
        Err(_) => write_err("timeout", "module route call timed out"),
    }
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn lp_invoke_async(
    client: *mut c_void,
    method: *const c_char,
    args_json: *const c_char,
    timeout_ms: c_int,
    cb: Option<LpResultCb>,
    user_data: *mut c_void,
) -> c_int {
    let Some(cb) = cb else {
        return LP_ERR;
    };
    if client.is_null() || method.is_null() {
        return LP_ERR;
    }
    let target = unsafe { &*(client as *const LpClientBox) }.target.clone();
    let method_str = unsafe { CStr::from_ptr(method) }
        .to_string_lossy()
        .into_owned();
    let args_str = if args_json.is_null() {
        "[]".to_owned()
    } else {
        unsafe { CStr::from_ptr(args_json) }
            .to_string_lossy()
            .into_owned()
    };

    if target == crate::lp::LIBP2P_MODULE {
        let env = dispatch_embedded_libp2p(&method_str, &args_str);
        let clean = env.replace('\0', " ");
        let c = CString::new(clean).unwrap_or_default();
        cb(1, c.as_ptr(), user_data);
        return LP_OK;
    }

    let dispatcher = DISPATCHER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(dispatcher) = dispatcher else {
        let err = CString::new(error_json(
            "object_unavailable",
            &format!("no route runtime available for target '{target}'"),
        ))
        .unwrap_or_else(|_| CString::new("{\"code\":\"object_unavailable\"}").unwrap());
        cb(0, err.as_ptr(), user_data);
        return LP_OK;
    };
    let timeout_opt = u64::try_from(timeout_ms).ok().filter(|&ms| ms > 0);
    let ud = user_data as usize;
    let poster = dispatcher.poster.clone();
    let posted = poster.post(move || {
        spawn_local(async move {
            let res =
                invoke_over_route(dispatcher, target, method_str, args_str, timeout_opt).await;
            let raw_ud = ud as *mut c_void;
            match res {
                Ok(json_res) => {
                    let clean = json_res.replace('\0', " ");
                    let c = CString::new(clean).unwrap_or_default();
                    cb(1, c.as_ptr(), raw_ud);
                }
                Err((code, msg)) => {
                    let clean = error_json(&code, &msg).replace('\0', " ");
                    let c = CString::new(clean).unwrap_or_default();
                    cb(0, c.as_ptr(), raw_ud);
                }
            }
        });
    });
    if !posted {
        return LP_ERR;
    }
    LP_OK
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn lp_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_failure(code: lez::FailureCode, detail: Option<&str>) -> lez::Failure {
        lez::Failure {
            code,
            detail: detail.map(|s| BoundedText::<1, 256>::new(s.to_owned()).unwrap()),
        }
    }

    #[test]
    fn pinned_lez_rln_contract_root_matches_frozen_root() {
        let pinned = lez_rln_pinned_contract().unwrap();
        assert_eq!(
            hex::encode(pinned.schema_root),
            "06b28059383fcdde7c2984b945eb73f7639e7e2efe6f7f7055f6ce0fe973b86c"
        );
        assert!(!pinned.schema_cbor.is_empty());
    }

    #[test]
    fn translates_all_five_lez_rln_refusal_codes_to_crate_error_dialect() {
        let cases = [
            (
                lez::FailureCode::InvalidCommitment,
                "not a BN254 element",
                "invalid_commitment: not a BN254 element",
            ),
            (
                lez::FailureCode::InvalidRateLimit,
                "above cap",
                "invalid_rate_limit: above cap",
            ),
            (
                lez::FailureCode::RegistryFull,
                "registry capacity reached",
                "registry_full: registry capacity reached",
            ),
            (
                lez::FailureCode::TreeFull,
                "merkle tree full",
                "tree_full: merkle tree full",
            ),
            (
                lez::FailureCode::InsufficientBalance,
                "payer needs 1000",
                "insufficient_balance: payer needs 1000",
            ),
        ];
        for (code, detail, expected) in cases {
            let out = translate_lez_rln_failure(&mk_failure(code, Some(detail))).unwrap();
            let v: Value = serde_json::from_str(&out).unwrap();
            assert_eq!(v["error"], json!(expected));
        }

        // Without detail, emits bare snake_case kind.
        let bare = translate_lez_rln_failure(&mk_failure(
            lez::FailureCode::InsufficientBalance,
            None,
        ))
        .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&bare).unwrap(),
            json!({ "error": "insufficient_balance" })
        );
    }

    #[test]
    fn translates_non_refusal_lez_rln_failures_to_lp_errors_and_preserves_send_failed() {
        let (c1, m1) =
            translate_lez_rln_failure(&mk_failure(lez::FailureCode::Failed, Some("wallet not ready")))
                .unwrap_err();
        assert_eq!(c1, "call_failed");
        assert_eq!(m1, "wallet not ready");

        let (c2, _) =
            translate_lez_rln_failure(&mk_failure(lez::FailureCode::Stopping, None)).unwrap_err();
        assert_eq!(c2, "object_unavailable");

        let (c3, _) =
            translate_lez_rln_failure(&mk_failure(lez::FailureCode::TooLarge, None)).unwrap_err();
        assert_eq!(c3, "call_failed");

        // send_failed detail passes through as crate refusal JSON so server.rs can retry/poll.
        let send_err = translate_lez_rln_failure(&mk_failure(
            lez::FailureCode::Failed,
            Some("send_failed: sequencer: timeout"),
        ))
        .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&send_err).unwrap(),
            json!({ "error": "send_failed: sequencer: timeout" })
        );
    }

    #[test]
    fn parses_positional_lez_rln_args_into_typed_requests() {
        let gm = parse_get_membership_args(&json!(["cfg1", "abcd"]).to_string()).unwrap();
        assert_eq!(gm.config_account_id.0.as_str(), "cfg1");
        assert_eq!(gm.id_commitment_hex.as_str(), "abcd");

        let rm = parse_register_member_args(&json!(["cfg1", "", "abcd", 50]).to_string()).unwrap();
        assert_eq!(rm.config_account_id.0.as_str(), "cfg1");
        assert_eq!(rm.payer_account_id.0.as_str(), "");
        assert_eq!(rm.id_commitment_hex.as_str(), "abcd");
        assert_eq!(rm.rate_limit, 50);
    }

    #[test]
    fn rejects_reserved_auth_verifier_modules() {
        for m in [
            "lez_rln_module",
            "rln_lez_module",
            "membership_allocation_module",
            "libp2p_module",
            "LEZ_RLN_MODULE",
        ] {
            assert!(is_reserved_verifier_module(m), "must reject {m}");
        }
        assert!(!is_reserved_verifier_module("my_custom_auth_verifier"));
    }

    #[test]
    fn json_cbor_roundtrip() {
        let orig = json!({
            "auth_type": "custom",
            "count": 42,
            "ok": true,
            "items": ["a", "b"],
        });
        let bytes = json_to_cbor(&orig).unwrap();
        let decoded = cbor::decode(&bytes, &DecodeOptions::PAYLOAD).unwrap();
        assert_eq!(cbor_to_json(&decoded), orig);
    }
}
