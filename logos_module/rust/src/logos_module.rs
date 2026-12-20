//! `membership_allocation_module`'s native Logos Core Rust SDK integration.
//!
//! Exports `logos_membership_allocation_module_MODULE_*` (including `_MODULE_async_api`)
//! and `logos_membership_allocation_module_CALL_*` directly from this `cdylib` via
//! `::logos_sdk`, executing blocking libp2p / allocator lifecycle calls on a dedicated
//! blocking lane with `DestroyPolicy::Detach`.

#[allow(unsafe_code, warnings)]
#[path = "generated/membership_allocation_module_types.rs"]
pub mod membership_allocation_module_types;

#[allow(unsafe_code, warnings)]
#[path = "generated/membership_allocation_module_provider.rs"]
pub mod membership_allocation_module_provider;

#[allow(unsafe_code, warnings)]
#[path = "generated/membership_allocation_module_module.rs"]
pub mod membership_allocation_module_module;

/// Bridges exported C ABI symbols (including `_MODULE_async_api`) to `logos-sdk`'s confined runtime.
type Hooks = ::logos_sdk::async_provider::ConfinedHooks<
    membership_allocation_module_provider::ConfinedRuntime<AllocatorServerAdapter>,
>;

use ::logos_sdk as sdk;
use membership_allocation_module_provider::ConfinedProvider;
use membership_allocation_module_types::configuration::membership_allocation::{
    Configuration, Configuration_LogLevel,
};
use membership_allocation_module_types::membership_allocation as t;
use sdk::async_provider::{ConfinedModuleInit, Invocation};
use sdk::consumer::RouteSet;
use sdk::failure::{ErrorCode, Failure};
use sdk::lanes::{DestroyPolicy, FullQueuePolicy, LaneConfig, LanePool, LaneSubmitError};
use sdk::typed::BoundedText;
use serde_json::{json, Value};
use std::cell::Cell;
use std::collections::HashSet;
use std::future::Future;
use std::io::Write;
use std::net::IpAddr;
use std::path::Path;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

const BLOCKING_WORKERS: usize = 4;
const QUEUE_BOUND: usize = 32;
const MAX_DETAIL_LEN: u64 = 1024;
const DEFAULT_LISTEN_ADDR: &str = "/ip4/127.0.0.1/tcp/0";
const NULLIFIERS_FILE: &str = "consumed_nullifiers.json";

/// One-instance-per-process guard (`[G111]`, `MA-C4`).
static INSTANCE_ACTIVE: AtomicBool = AtomicBool::new(false);

struct InstanceSlotGuard {
    armed: bool,
}

impl InstanceSlotGuard {
    fn acquire() -> Result<Self, Failure> {
        if INSTANCE_ACTIVE
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(Failure::module(
                "membership_allocation_module supports only one instance per process",
            ));
        }
        Ok(Self { armed: true })
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for InstanceSlotGuard {
    fn drop(&mut self) {
        if self.armed {
            INSTANCE_ACTIVE.store(false, Ordering::SeqCst);
        }
    }
}

// -- logging ----------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum LogLevel {
    Debug = 0,
    Info = 1,
    Warn = 2,
    Error = 3,
}

impl LogLevel {
    fn from_config(cfg: &Configuration_LogLevel) -> Self {
        match cfg {
            Configuration_LogLevel::Arm0 => Self::Info,
            Configuration_LogLevel::Arm1 => Self::Warn,
            Configuration_LogLevel::Arm2 => Self::Debug,
            Configuration_LogLevel::Arm3 => Self::Error,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }

    /// Maps to `nim-libp2p`'s `LOG_LEVEL_*` constants.
    fn to_libp2p_level(self) -> i64 {
        match self {
            Self::Debug => 2, // LOG_LEVEL_DEBUG
            Self::Info => 3,  // LOG_LEVEL_INFO
            Self::Warn => 5,  // LOG_LEVEL_WARN
            Self::Error => 6, // LOG_LEVEL_ERROR
        }
    }
}

static LOG_LEVEL: Mutex<LogLevel> = Mutex::new(LogLevel::Warn);

fn set_log_level(level: LogLevel) {
    *LOG_LEVEL.lock().unwrap_or_else(|e| e.into_inner()) = level;
}

fn log_msg(level: LogLevel, msg: &str) {
    let cur = *LOG_LEVEL.lock().unwrap_or_else(|e| e.into_inner());
    if level < cur {
        return;
    }
    let line = format!("membership_allocation_module {}: {}\n", level.as_str(), msg);
    let _ = std::io::stderr().write_all(line.as_bytes());
}

// -- text & typed response helpers ------------------------------------------------------------

fn clip(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_owned();
    }
    let mut n = limit.saturating_sub(3);
    while n > 0 && !text.is_char_boundary(n) {
        n -= 1;
    }
    format!("{}...", &text[..n])
}

fn non_empty_bounded<const MAX: u64>(s: &str, fallback: &str) -> BoundedText<1, MAX> {
    let text = if s.is_empty() { fallback } else { s };
    BoundedText::<1, MAX>::new(clip(text, MAX as usize)).expect("clipped text fits bounds")
}

fn opt_bounded<const MAX: u64>(v: Option<&str>) -> Option<BoundedText<1, MAX>> {
    v.filter(|s| !s.is_empty()).map(|s| {
        BoundedText::<1, MAX>::new(clip(s, MAX as usize)).expect("clipped text fits bounds")
    })
}

pub(crate) fn make_failure(code: t::FailureCode, detail: &str) -> t::Failure {
    t::Failure {
        code,
        detail: non_empty_bounded::<MAX_DETAIL_LEN>(detail, "allocation server failed"),
    }
}

fn classify_serve_error(err: &str) -> t::FailureCode {
    if err.starts_with("mountProtocol:") {
        t::FailureCode::MountFailed
    } else if err.starts_with("advertise:") {
        t::FailureCode::AdvertiseFailed
    } else if err.contains("missing ")
        || err.contains("registries")
        || err.contains("authVerifiers")
        || err.contains("auth_verifiers")
        || err.contains("account ")
        || err.contains("at most ")
        || err.contains("maxQueueDepth")
        || err.contains("confirmBudgetSec")
        || err.contains("reserved")
    {
        t::FailureCode::InvalidRequest
    } else {
        t::FailureCode::Failed
    }
}

/// Validate a typed `ServeRequest` and translate it into upstream `server::serve` JSON args,
/// unconditionally pinning `consumedNullifiersPath` to `<state_dir>/consumed_nullifiers.json`
/// (`MA-C2`) and rejecting reserved module names in `auth_verifiers[].module` (`MA-C4`).
pub(crate) fn build_serve_args_json(
    req: &t::ServeRequest,
    nullifiers_path: &str,
) -> Result<(String, Vec<String>), t::Failure> {
    let mut map = serde_json::Map::new();
    map.insert(
        "config".into(),
        Value::String(req.config.0.as_str().to_owned()),
    );
    map.insert(
        "consumedNullifiersPath".into(),
        Value::String(nullifiers_path.to_owned()),
    );

    if let Some(registries) = &req.registries {
        let mut items = Vec::with_capacity(registries.len());
        for entry in registries {
            match entry {
                t::RegistryEntry::MembershipAllocationAccountRef(acct) => {
                    items.push(Value::String(acct.0.as_str().to_owned()));
                }
                t::RegistryEntry::MapConfig(obj) => {
                    let mut o = serde_json::Map::new();
                    o.insert("config".into(), Value::String(obj.config.0.as_str().to_owned()));
                    if let Some(cap) = obj.max_rate_limit {
                        o.insert("maxRateLimit".into(), json!(cap));
                    }
                    items.push(Value::Object(o));
                }
            }
        }
        map.insert("registries".into(), Value::Array(items));
    }

    let mut external_modules = Vec::new();
    if let Some(verifiers) = &req.auth_verifiers {
        let mut vmap = serde_json::Map::new();
        let mut seen = HashSet::new();
        for v in verifiers {
            let atype = v.auth_type.as_str().trim();
            if atype.is_empty() {
                return Err(make_failure(
                    t::FailureCode::InvalidRequest,
                    "auth_verifiers entry has empty auth_type",
                ));
            }
            if !seen.insert(atype.to_owned()) {
                return Err(make_failure(
                    t::FailureCode::InvalidRequest,
                    &format!("auth_verifiers lists '{atype}' more than once"),
                ));
            }
            let mut entry = serde_json::Map::new();
            if let Some(module) = &v.module {
                let m = module.as_str().trim();
                if m.is_empty() {
                    return Err(make_failure(
                        t::FailureCode::InvalidRequest,
                        &format!("auth_verifiers['{atype}']: module must be non-empty"),
                    ));
                }
                if crate::lp_bridge::is_reserved_verifier_module(m) {
                    return Err(make_failure(
                        t::FailureCode::InvalidRequest,
                        &format!(
                            "auth_verifiers['{atype}']: module '{m}' is reserved and cannot be used as an auth verifier"
                        ),
                    ));
                }
                entry.insert("module".into(), Value::String(m.to_owned()));
                external_modules.push(m.to_owned());
            }
            if let Some(cfg_json) = &v.config_json {
                let trimmed = cfg_json.as_str().trim();
                if !trimmed.is_empty() {
                    let parsed: Value = serde_json::from_str(trimmed).map_err(|e| {
                        make_failure(
                            t::FailureCode::InvalidRequest,
                            &format!("auth_verifiers['{atype}'].config_json: {e}"),
                        )
                    })?;
                    entry.insert("config".into(), parsed);
                }
            }
            vmap.insert(atype.to_owned(), Value::Object(entry));
        }
        map.insert("authVerifiers".into(), Value::Object(vmap));
    }

    if let Some(cap) = req.max_rate_limit {
        map.insert("maxRateLimit".into(), json!(cap));
    }
    if let Some(budget) = req.confirm_budget_sec {
        map.insert("confirmBudgetSec".into(), json!(budget));
    }
    if let Some(depth) = req.max_queue_depth {
        map.insert("maxQueueDepth".into(), json!(depth));
    }
    if let Some(adv) = req.advertise {
        map.insert("advertise".into(), Value::Bool(adv));
    }
    if let Some(addrs) = &req.advertise_addrs {
        let items: Vec<Value> = addrs
            .iter()
            .map(|a| Value::String(a.0.as_str().to_owned()))
            .collect();
        map.insert("advertiseAddrs".into(), Value::Array(items));
    }

    Ok((Value::Object(map).to_string(), external_modules))
}

#[derive(Default, Clone)]
struct ServeSnapshot {
    mounted: bool,
    registries: Vec<String>,
    advertised: bool,
}

fn convert_serve_result(
    res: Result<Value, String>,
    snapshot: &Arc<Mutex<ServeSnapshot>>,
) -> t::ServeResponse {
    match res {
        Ok(v) => {
            let mounted = v.get("mounted").and_then(Value::as_bool).unwrap_or(false);
            let advertised = v
                .get("advertised")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let registries_raw: Vec<String> = v
                .get("registries")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            {
                let mut snap = snapshot.lock().unwrap_or_else(|e| e.into_inner());
                snap.mounted = mounted;
                snap.registries = registries_raw.clone();
                snap.advertised = advertised;
            }
            let registries: Vec<t::AccountRef> = registries_raw
                .iter()
                .filter_map(|r| opt_bounded::<128>(Some(r)).map(t::AccountRef))
                .collect();
            let service_id = opt_bounded::<256>(v.get("serviceId").and_then(Value::as_str));
            let service_data = opt_bounded::<4096>(v.get("serviceData").and_then(Value::as_str));
            let advertised_to_peers = v
                .get("advertisedToPeers")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok());
            let advertise_pending = v.get("advertisePending").and_then(Value::as_bool);
            let advertise_error =
                opt_bounded::<1024>(v.get("advertiseError").and_then(Value::as_str));
            t::ServeResponse::Ok(t::ServeResponse_Ok {
                mounted,
                registries,
                advertised,
                service_id,
                service_data,
                advertised_to_peers,
                advertise_pending,
                advertise_error,
            })
        }
        Err(err) => t::ServeResponse::Failed(t::ServeResponse_Failed {
            failure: make_failure(classify_serve_error(&err), &err),
        }),
    }
}

fn ensure_nullifiers_file(path: &Path) -> Result<(), Failure> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            Failure::module(format!("create state dir {}: {e}", parent.display()))
        })?;
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600);
    }
    opts.open(path).map_err(|e| {
        Failure::module(format!("open nullifiers store {}: {e}", path.display()))
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(|e| {
            Failure::module(format!("chmod nullifiers store {}: {e}", path.display()))
        })?;
    }
    Ok(())
}

// -- blocking lane future ---------------------------------------------------------------------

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

struct LaneFuture<T> {
    slot: Arc<OneshotSlot<Result<T, Failure>>>,
    inv: Invocation,
    cancelled_fut: Pin<Box<dyn Future<Output = ()> + 'static>>,
    method: &'static str,
    cancel_on_drop: Option<Box<dyn FnOnce()>>,
}

impl<T> Future for LaneFuture<T> {
    type Output = Result<T, Failure>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if this.inv.is_cancelled() || this.cancelled_fut.as_mut().poll(cx).is_ready() {
            if let Some(c) = this.cancel_on_drop.take() {
                c();
            }
            if this.inv.is_teardown_cancelled() {
                return Poll::Ready(Err(Failure::new(
                    ErrorCode::NotReady,
                    "the module was destroyed",
                )));
            }
            return Poll::Ready(Err(Failure::new(
                ErrorCode::Cancelled,
                format!("{} was cancelled", this.method),
            )));
        }
        let mut g = this.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = g.value.take() {
            this.cancel_on_drop = None;
            return Poll::Ready(v);
        }
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

// -- ConfinedProvider adapter -----------------------------------------------------------------

struct AllocatorServerAdapter {
    nullifiers_path: String,
    serve_state: Arc<Mutex<paymaster_service::ServeState>>,
    snapshot: Arc<Mutex<ServeSnapshot>>,
    destroying: Rc<Cell<bool>>,
    closed: Arc<AtomicBool>,
    lane: Arc<LanePool>,
    route_set: Arc<RouteSet>,
    _dispatcher_guard: crate::lp_bridge::DispatcherGuard,
}

impl AllocatorServerAdapter {
    fn invoke_blocking<R: Send + 'static>(
        &self,
        inv: Invocation,
        meth: &'static str,
        work: Box<dyn FnOnce() -> R + Send + 'static>,
    ) -> Pin<Box<dyn Future<Output = Result<R, Failure>> + 'static>> {
        let destroying = self.destroying.get();
        let closed = Arc::clone(&self.closed);
        let lane = Arc::clone(&self.lane);
        Box::pin(async move {
            if destroying || closed.load(Ordering::SeqCst) {
                return Err(Failure::new(
                    ErrorCode::NotReady,
                    "membership_allocation_module is stopping",
                ));
            }
            let slot: Arc<OneshotSlot<Result<R, Failure>>> = OneshotSlot::new();
            let slot_run = Arc::clone(&slot);
            let slot_abort = Arc::clone(&slot);
            let job_id = lane.alloc_job_id();
            let lane_for_cancel = Arc::clone(&lane);
            let inv_for_check = inv.clone();
            let closed_run = Arc::clone(&closed);
            let submit_res = lane.submit(
                job_id,
                meth,
                &move || inv_for_check.is_cancelled(),
                None,
                Box::new(move || {
                    if closed_run.load(Ordering::SeqCst) {
                        slot_run.send(Err(Failure::new(
                            ErrorCode::NotReady,
                            "membership_allocation_module is stopping",
                        )));
                        return;
                    }
                    let res = work();
                    if closed_run.load(Ordering::SeqCst) {
                        return;
                    }
                    slot_run.send(Ok(res));
                }),
                Box::new(move |f| {
                    slot_abort.send(Err(f));
                }),
            );
            match submit_res {
                Ok(()) => {}
                Err(LaneSubmitError::Closed) => {
                    return Err(Failure::new(
                        ErrorCode::NotReady,
                        "membership_allocation_module is stopping",
                    ));
                }
                Err(LaneSubmitError::Cancelled) => {
                    return Err(Failure::new(
                        ErrorCode::Cancelled,
                        format!("{meth} was cancelled"),
                    ));
                }
                Err(e) => return Err(e.into_failure()),
            }
            let cancel_on_drop: Box<dyn FnOnce()> = Box::new(move || {
                let _ = lane_for_cancel.cancel_queued(job_id);
            });
            let cancelled_fut = Box::pin(inv.cancelled());
            LaneFuture {
                slot,
                inv,
                cancelled_fut,
                method: meth,
                cancel_on_drop: Some(cancel_on_drop),
            }
            .await
        })
    }
}

fn validate_listen_addrs(addrs: Option<&Vec<BoundedText<1, 256>>>) -> Result<Vec<String>, Failure> {
    let Some(list) = addrs else {
        return Ok(vec![DEFAULT_LISTEN_ADDR.to_owned()]);
    };
    if list.is_empty() {
        return Ok(vec![DEFAULT_LISTEN_ADDR.to_owned()]);
    }
    let mut out = Vec::with_capacity(list.len());
    for a in list {
        let trimmed = a.as_str().trim();
        if !trimmed.starts_with('/') || trimmed.len() < 2 {
            return Err(Failure::new(
                ErrorCode::InvalidParams,
                format!("listen_addrs entry is not a multiaddr: {trimmed}"),
            ));
        }
        out.push(trimmed.to_owned());
    }
    Ok(out)
}

fn validate_bootstrap_peers(
    peers: Option<&Vec<BoundedText<1, 512>>>,
) -> Result<Vec<String>, Failure> {
    let Some(list) = peers else {
        return Ok(Vec::new());
    };
    let strings: Vec<String> = list.iter().map(|p| p.as_str().trim().to_owned()).collect();
    crate::own_node::parse_bootstrap_peers(&strings)
        .map_err(|e| Failure::new(ErrorCode::InvalidParams, e))?;
    Ok(strings)
}

fn validate_nat_ext_ip(ip: Option<&BoundedText<1, 64>>) -> Result<Option<String>, Failure> {
    let Some(raw) = ip else {
        return Ok(None);
    };
    let trimmed = raw.as_str().trim();
    if trimmed.is_empty() {
        return Err(Failure::new(
            ErrorCode::InvalidParams,
            "nat_ext_ip must not be empty",
        ));
    }
    trimmed.parse::<IpAddr>().map_err(|_| {
        Failure::new(
            ErrorCode::InvalidParams,
            format!("nat_ext_ip is not a valid IP address: {trimmed}"),
        )
    })?;
    Ok(Some(trimmed.to_owned()))
}

/// Gives the SDK's panic hook the whole library (MODULE-KIT §6, `MA-C4`).
fn quiet_panics() {
    sdk::panic::reinstall_panic_hook(sdk::panic::HookScope::WholeLibrary);
}

impl ConfinedProvider for AllocatorServerAdapter {
    fn init(init: ConfinedModuleInit, config: Configuration) -> Result<Self, Failure> {
        // Install panic hook BEFORE nim-libp2p initialization (MA-C4).
        quiet_panics();

        let mut instance_guard = InstanceSlotGuard::acquire()?;

        let Some(state_dir) = init.state_dir.clone().filter(|d| !d.is_empty()) else {
            return Err(Failure::module(
                "membership_allocation_module needs a state directory",
            ));
        };

        let listen_addrs = validate_listen_addrs(config.listen_addrs.as_ref())?;
        let bootstrap_peers = validate_bootstrap_peers(config.bootstrap_peers.as_ref())?;
        let enable_discovery = config.enable_discovery.unwrap_or(true);
        let nat_ext_ip = validate_nat_ext_ip(config.nat_ext_ip.as_ref())?;
        let level = config
            .log_level
            .as_ref()
            .map(LogLevel::from_config)
            .unwrap_or(LogLevel::Warn);
        set_log_level(level);

        // Pre-create <state_dir>/consumed_nullifiers.json with mode 0600 (MA-C2).
        let nullifiers_buf = Path::new(&state_dir).join(NULLIFIERS_FILE);
        ensure_nullifiers_file(&nullifiers_buf)?;
        let nullifiers_path = nullifiers_buf.to_string_lossy().into_owned();

        let route_set = Arc::new(RouteSet::new_confined(&init.services)?);
        let dispatcher_guard =
            crate::lp_bridge::install_dispatcher(Arc::clone(&route_set), init.services.poster());

        // Start the embedded libp2p server node (persisting <state_dir>/node.key at mode 0600).
        #[cfg(not(test))]
        {
            let node_cfg = crate::own_node::NodeConfig {
                state_dir: state_dir.clone(),
                listen_addrs: listen_addrs.clone(),
                bootstrap_peers: bootstrap_peers.clone(),
                enable_discovery,
                nat_ext_ip: nat_ext_ip.clone(),
                log_level: level.to_libp2p_level(),
            };
            crate::own_node::create_and_start(&node_cfg)
                .map_err(|e| Failure::module(format!("embedded libp2p node init failed: {e}")))?;
        }

        // Reinstall panic hook AFTER nim-libp2p initialization (MA-C4).
        quiet_panics();

        // Register paymaster_lp owner thread and pre-create handles for embedded libp2p + registry.
        crate::lp::init_as(
            "membership_allocation_module",
            &[crate::lp::LIBP2P_MODULE, crate::server::REGISTRY_MODULE],
        );

        let lane = init.services.add_lane(LaneConfig {
            name: "ma-blocking".into(),
            workers: BLOCKING_WORKERS,
            queue_bound: QUEUE_BOUND,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Detach,
        })?;

        instance_guard.disarm();
        log_msg(
            LogLevel::Info,
            &format!(
                "initialized; state_dir={}, listen_addrs={}, bootstrap_peers={}, enable_discovery={}, nat_ext_ip={}",
                state_dir,
                listen_addrs.len(),
                bootstrap_peers.len(),
                enable_discovery,
                nat_ext_ip.as_deref().unwrap_or("none"),
            ),
        );

        Ok(Self {
            nullifiers_path,
            serve_state: Arc::new(Mutex::new(paymaster_service::ServeState::default())),
            snapshot: Arc::new(Mutex::new(ServeSnapshot::default())),
            destroying: Rc::new(Cell::new(false)),
            closed: Arc::new(AtomicBool::new(false)),
            lane,
            route_set,
            _dispatcher_guard: dispatcher_guard,
        })
    }

    fn destroy(&self) {
        self.destroying.set(true);
        self.closed.store(true, Ordering::SeqCst);
        #[cfg(not(test))]
        {
            if let Err(e) = crate::own_node::destroy() {
                log_msg(LogLevel::Warn, &format!("embedded node destroy error: {e}"));
            }
        }
        self.lane.close_and_join();
        self.route_set.close();
        INSTANCE_ACTIVE.store(false, Ordering::SeqCst);
        log_msg(LogLevel::Info, "destroyed");
    }

    fn serve(
        self: Rc<Self>,
        inv: Invocation,
        request: t::ServeRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::ServeResponse, Failure>> + 'static>> {
        let (args_json, external_modules) =
            match build_serve_args_json(&request, &self.nullifiers_path) {
                Ok(v) => v,
                Err(failure) => {
                    return Box::pin(async move {
                        Ok(t::ServeResponse::Failed(t::ServeResponse_Failed {
                            failure,
                        }))
                    });
                }
            };
        // Pre-create lp client handles for any external auth verifier modules on the owner thread
        // before handing execution to the blocking worker thread.
        for m in &external_modules {
            if let Err(e) = crate::lp::ensure_client(m) {
                return Box::pin(async move {
                    Ok(t::ServeResponse::Failed(t::ServeResponse_Failed {
                        failure: make_failure(t::FailureCode::Failed, &e),
                    }))
                });
            }
        }
        let serve_state = Arc::clone(&self.serve_state);
        let snapshot = Arc::clone(&self.snapshot);
        self.invoke_blocking(
            inv,
            "serve",
            Box::new(move || {
                let mut guard = serve_state.lock().unwrap_or_else(|e| e.into_inner());
                let res = crate::server::serve(&mut guard, &args_json);
                convert_serve_result(res, &snapshot)
            }),
        )
    }

    fn peer_id(
        self: Rc<Self>,
        inv: Invocation,
        _request: t::PeerIdRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::PeerIdResponse, Failure>> + 'static>> {
        self.invoke_blocking(
            inv,
            "peer_id",
            Box::new(|| {
                #[cfg(not(test))]
                let info = crate::own_node::peer_info();
                #[cfg(test)]
                let info: Result<(String, Vec<String>), String> =
                    Err("no embedded node in unit test".to_owned());
                match info {
                    Ok((peer_id, addrs)) => {
                        let Some(pid) = opt_bounded::<128>(Some(&peer_id)).map(t::PeerIdStr) else {
                            return t::PeerIdResponse::Failed(t::PeerIdResponse_Failed {
                                failure: make_failure(
                                    t::FailureCode::Failed,
                                    "embedded node returned empty peer_id",
                                ),
                            });
                        };
                        let listen_addrs = addrs
                            .iter()
                            .filter_map(|a| opt_bounded::<256>(Some(a)).map(t::Multiaddr))
                            .collect();
                        t::PeerIdResponse::Ok(t::PeerIdResponse_Ok {
                            peer_id: pid,
                            listen_addrs,
                        })
                    }
                    Err(e) => t::PeerIdResponse::Failed(t::PeerIdResponse_Failed {
                        failure: make_failure(t::FailureCode::NotReady, &e),
                    }),
                }
            }),
        )
    }

    fn status(
        self: Rc<Self>,
        inv: Invocation,
        _request: t::StatusRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::StatusResponse, Failure>> + 'static>> {
        let snapshot = Arc::clone(&self.snapshot);
        self.invoke_blocking(
            inv,
            "status",
            Box::new(move || {
                #[cfg(not(test))]
                let info = crate::own_node::peer_info();
                #[cfg(test)]
                let info: Result<(String, Vec<String>), String> =
                    Err("no embedded node in unit test".to_owned());
                let snap = snapshot.lock().unwrap_or_else(|e| e.into_inner()).clone();
                match info {
                    Ok((peer_id, addrs)) => {
                        let Some(pid) = opt_bounded::<128>(Some(&peer_id)).map(t::PeerIdStr) else {
                            return t::StatusResponse::Failed(t::StatusResponse_Failed {
                                failure: make_failure(
                                    t::FailureCode::Failed,
                                    "embedded node returned empty peer_id",
                                ),
                            });
                        };
                        let listen_addrs = addrs
                            .iter()
                            .filter_map(|a| opt_bounded::<256>(Some(a)).map(t::Multiaddr))
                            .collect();
                        let registries = snap
                            .registries
                            .iter()
                            .filter_map(|r| opt_bounded::<128>(Some(r)).map(t::AccountRef))
                            .collect();
                        t::StatusResponse::Ok(t::StatusResponse_Ok {
                            mounted: snap.mounted,
                            peer_id: pid,
                            listen_addrs,
                            registries,
                            advertised: snap.advertised,
                        })
                    }
                    Err(e) => t::StatusResponse::Failed(t::StatusResponse_Failed {
                        failure: make_failure(t::FailureCode::NotReady, &e),
                    }),
                }
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acct_ref(b: u8) -> t::AccountRef {
        t::AccountRef(BoundedText::<1, 128>::new(hex::encode([b; 32])).unwrap())
    }

    #[test]
    fn serve_args_pins_nullifiers_path_and_translates_typed_fields() {
        let req = t::ServeRequest {
            config: acct_ref(0xdd),
            registries: Some(vec![
                t::RegistryEntry::MembershipAllocationAccountRef(acct_ref(0xaa)),
                t::RegistryEntry::MapConfig(t::RegistryEntry_MapConfig {
                    config: acct_ref(0xbb),
                    max_rate_limit: Some(25),
                }),
            ]),
            auth_verifiers: Some(vec![t::AuthVerifier {
                auth_type: BoundedText::<1, 128>::new("peer-any").unwrap(),
                module: None,
                config_json: None,
            }]),
            max_rate_limit: Some(100),
            confirm_budget_sec: Some(90),
            max_queue_depth: Some(8),
            advertise: Some(false),
            advertise_addrs: None,
        };
        let (json_str, ext_mods) =
            build_serve_args_json(&req, "/state/consumed_nullifiers.json").unwrap();
        assert!(ext_mods.is_empty());
        let v: Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(v["consumedNullifiersPath"], "/state/consumed_nullifiers.json");
        assert_eq!(v["maxRateLimit"], 100);
        assert_eq!(v["confirmBudgetSec"], 90);
        assert_eq!(v["maxQueueDepth"], 8);
        assert_eq!(v["advertise"], false);
        assert_eq!(v["registries"][1]["maxRateLimit"], 25);
        assert!(v["authVerifiers"]["peer-any"].is_object());
    }

    #[test]
    fn serve_args_rejects_reserved_auth_verifier_modules() {
        for reserved in [
            "lez_rln_module",
            "rln_lez_module",
            "membership_allocation_module",
            "libp2p_module",
        ] {
            let req = t::ServeRequest {
                config: acct_ref(0xdd),
                registries: None,
                auth_verifiers: Some(vec![t::AuthVerifier {
                    auth_type: BoundedText::<1, 128>::new("custom-auth").unwrap(),
                    module: Some(BoundedText::<1, 64>::new(reserved).unwrap()),
                    config_json: None,
                }]),
                max_rate_limit: None,
                confirm_budget_sec: None,
                max_queue_depth: None,
                advertise: Some(false),
                advertise_addrs: None,
            };
            let err = build_serve_args_json(&req, "/state/consumed_nullifiers.json").unwrap_err();
            assert_eq!(err.code, t::FailureCode::InvalidRequest);
            assert!(
                err.detail.as_str().contains("reserved"),
                "expected reserved error for {reserved}, got: {}",
                err.detail.as_str()
            );
        }
    }

    #[test]
    fn serve_args_rejects_bad_config_json_and_duplicate_auth_types() {
        let bad_json = t::ServeRequest {
            config: acct_ref(0xdd),
            registries: None,
            auth_verifiers: Some(vec![t::AuthVerifier {
                auth_type: BoundedText::<1, 128>::new("peer-allowlist").unwrap(),
                module: None,
                config_json: Some(BoundedText::<0, 16384>::new("{not-json").unwrap()),
            }]),
            max_rate_limit: None,
            confirm_budget_sec: None,
            max_queue_depth: None,
            advertise: Some(false),
            advertise_addrs: None,
        };
        assert_eq!(
            build_serve_args_json(&bad_json, "/state/n").unwrap_err().code,
            t::FailureCode::InvalidRequest
        );

        let dup = t::ServeRequest {
            config: acct_ref(0xdd),
            registries: None,
            auth_verifiers: Some(vec![
                t::AuthVerifier {
                    auth_type: BoundedText::<1, 128>::new("peer-any").unwrap(),
                    module: None,
                    config_json: None,
                },
                t::AuthVerifier {
                    auth_type: BoundedText::<1, 128>::new("peer-any").unwrap(),
                    module: None,
                    config_json: None,
                },
            ]),
            max_rate_limit: None,
            confirm_budget_sec: None,
            max_queue_depth: None,
            advertise: Some(false),
            advertise_addrs: None,
        };
        assert_eq!(
            build_serve_args_json(&dup, "/state/n").unwrap_err().code,
            t::FailureCode::InvalidRequest
        );
    }

    #[test]
    fn validates_nat_ext_ip_and_listen_addrs() {
        let ok_ip = BoundedText::<1, 64>::new("203.0.113.10").unwrap();
        assert_eq!(validate_nat_ext_ip(Some(&ok_ip)).unwrap().as_deref(), Some("203.0.113.10"));
        let bad_ip = BoundedText::<1, 64>::new("not-an-ip").unwrap();
        assert!(validate_nat_ext_ip(Some(&bad_ip)).is_err());

        let bad_addr = vec![BoundedText::<1, 256>::new("127.0.0.1:4001").unwrap()];
        assert!(validate_listen_addrs(Some(&bad_addr)).is_err());
        assert_eq!(validate_listen_addrs(None).unwrap(), vec![DEFAULT_LISTEN_ADDR]);
    }
}

#[cfg(test)]
mod panic_tests {
    const TOKEN: &str = "planted-9a3f72";
    const PROBE: &str = "LCN_MODULE_PANIC_PROBE";

    fn stderr_of(probe: &str) -> String {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "logos_module::panic_tests::a_panic_prints_no_message"])
            .args(["--nocapture", "--test-threads=1"])
            .env(PROBE, probe)
            .output()
            .expect("spawn probe");
        assert!(!out.status.success(), "the probe must panic");
        String::from_utf8_lossy(&out.stderr).into_owned()
    }

    #[test]
    fn a_panic_prints_no_message() {
        match std::env::var(PROBE).as_deref() {
            Ok("quiet") => {
                super::quiet_panics();
                let _ = std::thread::spawn(|| panic!("{TOKEN}")).join();
                std::process::exit(1);
            }
            Ok("default") => {
                let _ = std::thread::spawn(|| panic!("{TOKEN}")).join();
                std::process::exit(1);
            }
            _ => {}
        }
        let default = stderr_of("default");
        assert!(default.contains(TOKEN), "control: {default:?}");
        let quiet = stderr_of("quiet");
        assert!(!quiet.contains(TOKEN), "message reached stderr: {quiet:?}");
    }
}
