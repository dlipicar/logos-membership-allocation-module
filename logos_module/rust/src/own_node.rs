//! Pure-Rust embedded libp2p server node shim calling `vacp2p/nim-libp2p`'s `cbind` static
//! library through `own_node_c.c`.
//!
//! Implements the server-side libp2p operations required by `paymaster_service`:
//! `mountProtocol`, `protocolAcceptStream`, `streamReadLpJson`, `streamWriteLpJson`,
//! `streamReleaseJson`, `connectedPeers`, `createXpr`, `discoStartAdvertising`,
//! `discoStopAdvertising`, and `peerInfo`.
//!
//! `MA-C3` guarantees:
//! - Server-mode service discovery with XPR publishing enabled (`serviceDiscoveryDisableXprPublishing = false`)
//!   and optional explicit NAT IP (`cfg.natExplicitIp`).
//! - Bounded inbound stream queue (`InboundStreamQueue`): whenever the queue is full or
//!   `shutting_down` is set, rejected `stream_id`s are immediately scheduled for
//!   `libp2p_ctx_stream_close` + `libp2p_ctx_stream_release` off the nim-ffi dispatch thread.
//! - Clean teardown on `destroy`: sets `shutting_down = true`, wakes all `protocolAcceptStream`
//!   condvar waiters, drains and closes/releases all queued unaccepted streams, joins the
//!   stream reaper, then swaps `ctx = 0` under a write lock before calling `libp2p_ctx_destroy`.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde_json::Value;

pub const DEFAULT_INBOUND_QUEUE_BOUND: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcceptOutcome {
    Stream { stream_id: u64, peer_id: String },
    Timeout,
    ShuttingDown,
}

struct InboundQueueState {
    shutting_down: bool,
    total_queued: usize,
    queues: HashMap<String, VecDeque<(u64, String)>>,
}

/// Bounded per-protocol inbound stream queue with condvar wakeup and teardown draining.
pub struct InboundStreamQueue {
    max_queue: usize,
    state: Mutex<InboundQueueState>,
    cv: Condvar,
}

impl InboundStreamQueue {
    pub fn new(max_queue: usize) -> Self {
        Self {
            max_queue,
            state: Mutex::new(InboundQueueState {
                shutting_down: false,
                total_queued: 0,
                queues: HashMap::new(),
            }),
            cv: Condvar::new(),
        }
    }

    /// Enqueue an inbound stream for `proto`.
    /// Returns `Err(stream_id)` whenever the queue is full or `shutting_down` is active,
    /// signaling the caller to immediately close and release `stream_id`.
    pub fn push(&self, proto: &str, stream_id: u64, peer_id: String) -> Result<(), u64> {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if g.shutting_down || g.total_queued >= self.max_queue {
            return Err(stream_id);
        }
        g.queues
            .entry(proto.to_owned())
            .or_default()
            .push_back((stream_id, peer_id));
        g.total_queued += 1;
        self.cv.notify_all();
        Ok(())
    }

    /// Wait up to `timeout` for an inbound stream on `proto`.
    /// Wakes immediately on `shutdown()` and returns `AcceptOutcome::ShuttingDown`.
    pub fn accept(&self, proto: &str, timeout: Duration) -> AcceptOutcome {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let deadline = Instant::now() + timeout;
        loop {
            if g.shutting_down {
                return AcceptOutcome::ShuttingDown;
            }
            if let Some(q) = g.queues.get_mut(proto) {
                if let Some((stream_id, peer_id)) = q.pop_front() {
                    g.total_queued = g.total_queued.saturating_sub(1);
                    return AcceptOutcome::Stream { stream_id, peer_id };
                }
            }
            let now = Instant::now();
            if now >= deadline {
                return AcceptOutcome::Timeout;
            }
            let remaining = deadline.saturating_duration_since(now);
            let (next_g, wait_res) = self
                .cv
                .wait_timeout(g, remaining)
                .unwrap_or_else(|e| e.into_inner());
            g = next_g;
            if wait_res.timed_out() && !g.shutting_down {
                if let Some(q) = g.queues.get_mut(proto) {
                    if let Some((stream_id, peer_id)) = q.pop_front() {
                        g.total_queued = g.total_queued.saturating_sub(1);
                        return AcceptOutcome::Stream { stream_id, peer_id };
                    }
                }
                return AcceptOutcome::Timeout;
            }
        }
    }

    pub fn is_shutting_down(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .shutting_down
    }

    /// Mark the queue as shutting down, wake all `accept` waiters, and drain every queued
    /// unaccepted `stream_id` so the caller can close and release them before context destroy.
    pub fn shutdown(&self) -> Vec<u64> {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        g.shutting_down = true;
        let mut drained = Vec::with_capacity(g.total_queued);
        for (_, q) in g.queues.iter_mut() {
            while let Some((sid, _)) = q.pop_front() {
                drained.push(sid);
            }
        }
        g.queues.clear();
        g.total_queued = 0;
        self.cv.notify_all();
        drained
    }

    /// Reset for a fresh node lifecycle (after previous node is completely destroyed).
    pub fn reset(&self) {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        g.shutting_down = false;
        g.queues.clear();
        g.total_queued = 0;
    }

    #[cfg(test)]
    pub fn queued_len(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .total_queued
    }
}

/// Decode `paymaster_lp::bstr(...)` (`{"_bytes": "<url-safe-no-pad-base64>"}`) or plain UTF-8
/// string into raw service data bytes for `createXpr`.
pub fn decode_service_data_value(v: &Value) -> Result<Vec<u8>, String> {
    if let Some(b64_url) = v.get("_bytes").and_then(Value::as_str) {
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(b64_url)
            .or_else(|_| base64::engine::general_purpose::STANDARD.decode(b64_url))
            .map_err(|e| format!("createXpr: invalid _bytes base64: {e}"))
    } else if let Some(s) = v.as_str() {
        Ok(s.as_bytes().to_vec())
    } else {
        Err("createXpr: service value must be {_bytes: b64} or string".to_owned())
    }
}

/// Group `/…/p2p/<peerId>` bootstrap multiaddrs by peer ID.
pub fn parse_bootstrap_peers(peers: &[String]) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for raw in peers {
        let trimmed = raw.trim();
        let Some((addr, peer_id)) = trimmed.rsplit_once("/p2p/") else {
            return Err(format!(
                "bootstrap_peers entry is not a /p2p/ multiaddr: {trimmed}"
            ));
        };
        if addr.is_empty() || peer_id.is_empty() || peer_id.contains('/') {
            return Err(format!(
                "bootstrap_peers entry has invalid /p2p/ peer id: {trimmed}"
            ));
        }
        grouped
            .entry(peer_id.to_owned())
            .or_default()
            .push(addr.to_owned());
    }
    Ok(grouped)
}

#[derive(Clone, Debug)]
pub struct NodeConfig {
    pub state_dir: String,
    pub listen_addrs: Vec<String>,
    pub bootstrap_peers: Vec<String>,
    pub enable_discovery: bool,
    pub nat_ext_ip: Option<String>,
    pub log_level: i64,
}

#[cfg(not(test))]
mod live {
    use super::*;
    use crate::lp::{b64, b64_decode};
    use serde_json::json;
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::fs;
    use std::io::{ErrorKind, Write as _};
    use std::path::Path;
    use std::sync::{mpsc, OnceLock, RwLock};
    use std::thread::JoinHandle;

    const KEY_FILE: &str = "node.key";
    const KEY_FILE_TMP: &str = "node.key.tmp";
    const CREATE_WAIT_MS: u64 = 10_000;
    const START_WAIT_MS: u64 = 15_000;
    const CALL_WAIT_MS: u64 = 15_000;
    const DEFAULT_READ_MAX_BYTES: i64 = 1 << 20;
    const DEFAULT_MAX_CONNECTIONS: i64 = 128;

    #[repr(C)]
    struct MaBootstrapPeer {
        peer_id: *const c_char,
        addrs: *const *const c_char,
        addrs_len: usize,
    }

    #[repr(C)]
    struct MaServiceInfo {
        id: *const c_char,
        data: *const u8,
        data_len: usize,
    }

    extern "C" {
        fn ma_libp2p_create(
            listen_addrs: *const *const c_char,
            listen_addrs_len: usize,
            peers: *const MaBootstrapPeer,
            peers_len: usize,
            priv_key: *const u8,
            priv_key_len: usize,
            enable_discovery: bool,
            server_mode: bool,
            nat_ext_ip: *const c_char,
            max_connections: i64,
            log_level: i64,
            ud: *mut c_void,
        ) -> c_int;
        fn ma_libp2p_add_incoming_stream_listener(ctx: *mut c_void) -> u64;
        fn ma_libp2p_start(ctx: *mut c_void, ud: *mut c_void) -> c_int;
        fn ma_libp2p_destroy(ctx: *mut c_void) -> c_int;
        fn ma_libp2p_peer_info(ctx: *mut c_void, ud: *mut c_void) -> c_int;
        fn ma_libp2p_valid_direction(direction: i64) -> c_int;
        fn ma_libp2p_connected_peers(ctx: *mut c_void, direction: i64, ud: *mut c_void) -> c_int;
        fn ma_libp2p_mount_protocol(ctx: *mut c_void, proto: *const c_char, ud: *mut c_void)
            -> c_int;
        fn ma_libp2p_create_xpr(
            ctx: *mut c_void,
            addrs: *const *const c_char,
            addrs_len: usize,
            services: *const MaServiceInfo,
            services_len: usize,
            seq_no: u64,
            ud: *mut c_void,
        ) -> c_int;
        fn ma_libp2p_disco_start_advertising(
            ctx: *mut c_void,
            service_id: *const c_char,
            service_data: *const u8,
            service_data_len: usize,
            advertisement: *const u8,
            advertisement_len: usize,
            ud: *mut c_void,
        ) -> c_int;
        fn ma_libp2p_disco_stop_advertising(
            ctx: *mut c_void,
            service_id: *const c_char,
            ud: *mut c_void,
        ) -> c_int;
        fn ma_libp2p_stream_write_lp(
            ctx: *mut c_void,
            stream_id: u64,
            data: *const u8,
            data_len: usize,
            ud: *mut c_void,
        ) -> c_int;
        fn ma_libp2p_stream_read_lp(
            ctx: *mut c_void,
            stream_id: u64,
            max_size: i64,
            ud: *mut c_void,
        ) -> c_int;
        fn ma_libp2p_stream_close(ctx: *mut c_void, stream_id: u64, ud: *mut c_void) -> c_int;
        fn ma_libp2p_stream_release(ctx: *mut c_void, stream_id: u64, ud: *mut c_void) -> c_int;
        fn ma_libp2p_new_private_key(ud: *mut c_void) -> c_int;
        fn ma_libp2p_dial(
            ctx: *mut c_void,
            peer_id: *const c_char,
            proto: *const c_char,
            addrs: *const *const c_char,
            addrs_len: usize,
            force_dial: bool,
            timeout_ms: i64,
            ud: *mut c_void,
        ) -> c_int;
        fn ma_libp2p_lookup(
            ctx: *mut c_void,
            service_id: *const c_char,
            service_data: *const u8,
            service_data_len: usize,
            ud: *mut c_void,
        ) -> c_int;
    }

    pub struct Reply {
        pub ok: bool,
        pub error: String,
        pub value: Value,
        pub created: usize,
        pub bytes: Vec<u8>,
    }

    impl Reply {
        fn success(value: Value) -> Self {
            Self {
                ok: true,
                error: String::new(),
                value,
                created: 0,
                bytes: Vec::new(),
            }
        }

        fn failure(error: impl Into<String>) -> Self {
            Self {
                ok: false,
                error: error.into(),
                value: Value::Null,
                created: 0,
                bytes: Vec::new(),
            }
        }
    }

    unsafe fn c_msg(msg: *const c_char) -> String {
        if msg.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(msg) }.to_string_lossy().into_owned()
        }
    }

    unsafe fn slice_utf8(data: *const c_char, len: usize) -> String {
        if data.is_null() || len == 0 {
            return String::new();
        }
        let bytes = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), len) };
        String::from_utf8_lossy(bytes).into_owned()
    }

    struct RecordBuf {
        peer_id: String,
        seq_no: u64,
        addrs: Vec<Value>,
        services: Vec<Value>,
    }

    struct Pending {
        tx: mpsc::Sender<Reply>,
        acc_ok: bool,
        acc_err: String,
        acc_peers: Vec<Value>,
        acc_peer_id: String,
        acc_addrs: Vec<Value>,
        acc_records: Vec<RecordBuf>,
    }

    impl Pending {
        fn new(tx: mpsc::Sender<Reply>) -> *mut c_void {
            Box::into_raw(Box::new(Self {
                tx,
                acc_ok: false,
                acc_err: String::new(),
                acc_peers: Vec::new(),
                acc_peer_id: String::new(),
                acc_addrs: Vec::new(),
                acc_records: Vec::new(),
            }))
            .cast::<c_void>()
        }

        unsafe fn settle(ud: *mut c_void, reply: Reply) {
            if ud.is_null() {
                return;
            }
            let pending = unsafe { Box::from_raw(ud.cast::<Self>()) };
            let _ = pending.tx.send(reply);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_done(ud: *mut c_void, code: c_int, msg: *const c_char) {
        let reply = if code == 0 {
            Reply::success(Value::Bool(true))
        } else {
            Reply::failure(unsafe { c_msg(msg) })
        };
        unsafe { Pending::settle(ud, reply) };
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_bytes(
        ud: *mut c_void,
        code: c_int,
        data: *const u8,
        len: usize,
        msg: *const c_char,
    ) {
        let reply = if code == 0 {
            let bytes = if data.is_null() || len == 0 {
                Vec::new()
            } else {
                unsafe { std::slice::from_raw_parts(data, len) }.to_vec()
            };
            Reply {
                ok: true,
                error: String::new(),
                value: Value::Null,
                created: 0,
                bytes,
            }
        } else {
            Reply::failure(unsafe { c_msg(msg) })
        };
        unsafe { Pending::settle(ud, reply) };
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_created(
        ud: *mut c_void,
        code: c_int,
        ctx: *mut c_void,
        msg: *const c_char,
    ) {
        let reply = if code == 0 {
            Reply {
                ok: true,
                error: String::new(),
                value: Value::Null,
                created: ctx as usize,
                bytes: Vec::new(),
            }
        } else {
            Reply::failure(unsafe { c_msg(msg) })
        };
        unsafe { Pending::settle(ud, reply) };
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_peers_begin(
        ud: *mut c_void,
        code: c_int,
        msg: *const c_char,
    ) {
        if ud.is_null() {
            return;
        }
        let p = unsafe { &mut *ud.cast::<Pending>() };
        p.acc_ok = code == 0;
        if !p.acc_ok {
            p.acc_err = unsafe { c_msg(msg) };
        }
        p.acc_peers.clear();
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_peers_push(
        ud: *mut c_void,
        data: *const c_char,
        len: usize,
    ) {
        if ud.is_null() {
            return;
        }
        let p = unsafe { &mut *ud.cast::<Pending>() };
        p.acc_peers
            .push(Value::String(unsafe { slice_utf8(data, len) }));
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_peers_finish(ud: *mut c_void) {
        if ud.is_null() {
            return;
        }
        let pending = unsafe { Box::from_raw(ud.cast::<Pending>()) };
        let reply = if pending.acc_ok {
            Reply::success(Value::Array(pending.acc_peers))
        } else {
            Reply::failure(pending.acc_err)
        };
        let _ = pending.tx.send(reply);
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_peer_info_begin(
        ud: *mut c_void,
        code: c_int,
        peer_id: *const c_char,
        peer_id_len: usize,
        msg: *const c_char,
    ) {
        if ud.is_null() {
            return;
        }
        let p = unsafe { &mut *ud.cast::<Pending>() };
        p.acc_ok = code == 0;
        if p.acc_ok {
            p.acc_peer_id = unsafe { slice_utf8(peer_id, peer_id_len) };
        } else {
            p.acc_err = unsafe { c_msg(msg) };
        }
        p.acc_addrs.clear();
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_peer_info_addr(
        ud: *mut c_void,
        data: *const c_char,
        len: usize,
    ) {
        if ud.is_null() {
            return;
        }
        let p = unsafe { &mut *ud.cast::<Pending>() };
        p.acc_addrs
            .push(Value::String(unsafe { slice_utf8(data, len) }));
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_peer_info_finish(ud: *mut c_void) {
        if ud.is_null() {
            return;
        }
        let pending = unsafe { Box::from_raw(ud.cast::<Pending>()) };
        let reply = if pending.acc_ok {
            Reply::success(json!({
                "peerId": pending.acc_peer_id,
                "addrs": pending.acc_addrs,
            }))
        } else {
            Reply::failure(pending.acc_err)
        };
        let _ = pending.tx.send(reply);
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_read(
        ud: *mut c_void,
        code: c_int,
        data: *const u8,
        len: usize,
        msg: *const c_char,
    ) {
        let reply = if code == 0 {
            let encoded = if data.is_null() || len == 0 {
                String::new()
            } else {
                b64(unsafe { std::slice::from_raw_parts(data, len) })
            };
            Reply::success(json!({ "dataB64": encoded }))
        } else {
            Reply::failure(unsafe { c_msg(msg) })
        };
        unsafe { Pending::settle(ud, reply) };
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_dialed(
        ud: *mut c_void,
        code: c_int,
        stream_id: u64,
        msg: *const c_char,
    ) {
        let reply = if code == 0 {
            Reply::success(json!(stream_id))
        } else {
            Reply::failure(unsafe { c_msg(msg) })
        };
        unsafe { Pending::settle(ud, reply) };
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_records_begin(
        ud: *mut c_void,
        code: c_int,
        msg: *const c_char,
    ) {
        if ud.is_null() {
            return;
        }
        let p = unsafe { &mut *ud.cast::<Pending>() };
        p.acc_ok = code == 0;
        if !p.acc_ok {
            p.acc_err = unsafe { c_msg(msg) };
        }
        p.acc_records.clear();
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_records_peer(
        ud: *mut c_void,
        peer_id: *const c_char,
        peer_id_len: usize,
        seq_no: u64,
    ) {
        if ud.is_null() {
            return;
        }
        let p = unsafe { &mut *ud.cast::<Pending>() };
        p.acc_records.push(RecordBuf {
            peer_id: unsafe { slice_utf8(peer_id, peer_id_len) },
            seq_no,
            addrs: Vec::new(),
            services: Vec::new(),
        });
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_records_addr(
        ud: *mut c_void,
        addr: *const c_char,
        addr_len: usize,
    ) {
        if ud.is_null() {
            return;
        }
        let p = unsafe { &mut *ud.cast::<Pending>() };
        if let Some(last) = p.acc_records.last_mut() {
            last.addrs
                .push(Value::String(unsafe { slice_utf8(addr, addr_len) }));
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_records_service(
        ud: *mut c_void,
        id: *const c_char,
        id_len: usize,
        data: *const u8,
        data_len: usize,
    ) {
        if ud.is_null() {
            return;
        }
        let p = unsafe { &mut *ud.cast::<Pending>() };
        if let Some(last) = p.acc_records.last_mut() {
            let encoded = if data.is_null() || data_len == 0 {
                String::new()
            } else {
                b64(unsafe { std::slice::from_raw_parts(data, data_len) })
            };
            last.services.push(json!({
                "id": unsafe { slice_utf8(id, id_len) },
                "data": encoded,
            }));
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_records_finish(ud: *mut c_void) {
        if ud.is_null() {
            return;
        }
        let pending = unsafe { Box::from_raw(ud.cast::<Pending>()) };
        let reply = if pending.acc_ok {
            let recs: Vec<Value> = pending
                .acc_records
                .into_iter()
                .map(|r| {
                    json!({
                        "peerId": r.peer_id,
                        "seqNo": r.seq_no,
                        "addrs": r.addrs,
                        "services": r.services,
                    })
                })
                .collect();
            Reply::success(Value::Array(recs))
        } else {
            Reply::failure(pending.acc_err)
        };
        let _ = pending.tx.send(reply);
    }

    /// Runs on nim-libp2p's dispatch thread. Must NOT invoke nim-libp2p reentrantly.
    /// Rejected streams (queue full or shutting_down) are handed off immediately to the
    /// off-thread reaper to close + release without blocking or reentering nim-ffi.
    #[no_mangle]
    pub unsafe extern "C" fn ma_rs_on_incoming_stream(
        proto: *const c_char,
        proto_len: usize,
        stream_id: u64,
        peer_id: *const c_char,
        peer_id_len: usize,
    ) {
        let proto_s = unsafe { slice_utf8(proto, proto_len) };
        let peer_s = unsafe { slice_utf8(peer_id, peer_id_len) };
        let node = own_node();
        if let Err(rejected_id) = node.inbound.push(&proto_s, stream_id, peer_s) {
            node.schedule_reap(rejected_id);
        }
    }

    fn await_call<F>(what: &str, wait_ms: u64, submit: F) -> Reply
    where
        F: FnOnce(*mut c_void) -> c_int,
    {
        let (tx, rx) = mpsc::channel::<Reply>();
        let ud = Pending::new(tx);
        let rc = submit(ud);
        if rc != 0 {
            if rx.try_recv().is_err() {
                drop(unsafe { Box::from_raw(ud.cast::<Pending>()) });
            }
            return Reply::failure(format!("{what} (ret={rc})"));
        }
        match rx.recv_timeout(Duration::from_millis(wait_ms)) {
            Ok(mut reply) => {
                if !reply.ok {
                    reply.error = format!("{what}: {}", reply.error);
                }
                reply
            }
            Err(_) => Reply::failure(format!("{what}: timeout")),
        }
    }

    struct ReaperQueue {
        stop: bool,
        stream_ids: VecDeque<u64>,
    }

    struct OwnNode {
        lifecycle: Mutex<()>,
        ctx: RwLock<usize>,
        inbound: InboundStreamQueue,
        reaper_q: Mutex<ReaperQueue>,
        reaper_cv: Condvar,
        reaper_handle: Mutex<Option<JoinHandle<()>>>,
    }

    impl OwnNode {
        fn new() -> Self {
            Self {
                lifecycle: Mutex::new(()),
                ctx: RwLock::new(0),
                inbound: InboundStreamQueue::new(DEFAULT_INBOUND_QUEUE_BOUND),
                reaper_q: Mutex::new(ReaperQueue {
                    stop: false,
                    stream_ids: VecDeque::new(),
                }),
                reaper_cv: Condvar::new(),
                reaper_handle: Mutex::new(None),
            }
        }

        fn start_reaper(&self) {
            let mut h = self.reaper_handle.lock().unwrap_or_else(|e| e.into_inner());
            if h.is_some() {
                return;
            }
            {
                let mut rq = self.reaper_q.lock().unwrap_or_else(|e| e.into_inner());
                rq.stop = false;
            }
            let handle = std::thread::Builder::new()
                .name("ma-stream-reaper".into())
                .spawn(|| {
                    let node = own_node();
                    loop {
                        let sid = {
                            let mut rq =
                                node.reaper_q.lock().unwrap_or_else(|e| e.into_inner());
                            loop {
                                if let Some(id) = rq.stream_ids.pop_front() {
                                    break Some(id);
                                }
                                if rq.stop {
                                    break None;
                                }
                                rq = node
                                    .reaper_cv
                                    .wait(rq)
                                    .unwrap_or_else(|e| e.into_inner());
                            }
                        };
                        match sid {
                            Some(id) => node.close_and_release_stream(id),
                            None => break,
                        }
                    }
                })
                .ok();
            *h = handle;
        }

        fn stop_reaper(&self) {
            {
                let mut rq = self.reaper_q.lock().unwrap_or_else(|e| e.into_inner());
                rq.stop = true;
                self.reaper_cv.notify_all();
            }
            if let Some(handle) = self
                .reaper_handle
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
            {
                let _ = handle.join();
            }
        }

        fn schedule_reap(&self, stream_id: u64) {
            let mut rq = self.reaper_q.lock().unwrap_or_else(|e| e.into_inner());
            rq.stream_ids.push_back(stream_id);
            self.reaper_cv.notify_one();
        }

        fn with_context<F>(&self, what: &str, wait_ms: u64, submit: F) -> Reply
        where
            F: FnOnce(*mut c_void, *mut c_void) -> c_int,
        {
            await_call(what, wait_ms, |ud| {
                let guard = self.ctx.read().unwrap_or_else(|e| e.into_inner());
                let ptr = *guard as *mut c_void;
                if ptr.is_null() {
                    unsafe { Pending::settle(ud, Reply::failure("No libp2p context")) };
                    return 0;
                }
                submit(ptr, ud)
            })
        }

        fn close_and_release_stream(&self, stream_id: u64) {
            let _ = self.with_context("streamClose", 5_000, |ctx, ud| unsafe {
                ma_libp2p_stream_close(ctx, stream_id, ud)
            });
            let _ = self.with_context("streamRelease", 5_000, |ctx, ud| unsafe {
                ma_libp2p_stream_release(ctx, stream_id, ud)
            });
        }

        fn load_or_create_key(&self, state_dir: &str) -> Result<Vec<u8>, String> {
            let dir = Path::new(state_dir);
            let path = dir.join(KEY_FILE);
            match fs::read_to_string(&path) {
                Ok(text) => {
                    let trimmed = text.trim();
                    let bytes = hex::decode(trimmed)
                        .map_err(|e| format!("{}: invalid hex key: {e}", path.display()))?;
                    if bytes.is_empty() {
                        return Err(format!("{}: empty key file", path.display()));
                    }
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt as _;
                        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
                    }
                    return Ok(bytes);
                }
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
            let reply = await_call("newPrivateKey", CALL_WAIT_MS, |ud| unsafe {
                ma_libp2p_new_private_key(ud)
            });
            if !reply.ok || reply.bytes.is_empty() {
                return Err(if reply.error.is_empty() {
                    "newPrivateKey returned empty key".to_owned()
                } else {
                    reply.error
                });
            }
            let key_hex = hex::encode(&reply.bytes);
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            let tmp = dir.join(KEY_FILE_TMP);
            let mut opts = fs::OpenOptions::new();
            opts.write(true).create(true).truncate(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt as _;
                opts.mode(0o600);
            }
            let mut file = opts
                .open(&tmp)
                .map_err(|e| format!("{}: {e}", tmp.display()))?;
            file.write_all(key_hex.as_bytes())
                .map_err(|e| format!("{}: {e}", tmp.display()))?;
            file.sync_all()
                .map_err(|e| format!("{}: {e}", tmp.display()))?;
            drop(file);
            fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt as _;
                let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
            }
            Ok(reply.bytes)
        }

        fn create_and_start(&self, cfg: &NodeConfig) -> Result<(), String> {
            let _life = self.lifecycle.lock().unwrap_or_else(|e| e.into_inner());
            if *self.ctx.read().unwrap_or_else(|e| e.into_inner()) != 0 {
                return Err("embedded libp2p node already created".to_owned());
            }
            let key_bytes = self.load_or_create_key(&cfg.state_dir)?;
            let listen_c: Vec<CString> = cfg
                .listen_addrs
                .iter()
                .map(|a| {
                    CString::new(a.as_str())
                        .map_err(|_| format!("listen_addrs contains NUL: {a}"))
                })
                .collect::<Result<_, _>>()?;
            let listen_ptrs: Vec<*const c_char> = listen_c.iter().map(|c| c.as_ptr()).collect();

            let grouped = parse_bootstrap_peers(&cfg.bootstrap_peers)?;
            let mut peer_ids_c: Vec<CString> = Vec::with_capacity(grouped.len());
            let mut peer_addrs_c: Vec<Vec<CString>> = Vec::with_capacity(grouped.len());
            for (pid, addrs) in grouped {
                peer_ids_c.push(
                    CString::new(pid.as_str())
                        .map_err(|_| format!("bootstrap peer id contains NUL: {pid}"))?,
                );
                let mut ac = Vec::with_capacity(addrs.len());
                for a in addrs {
                    ac.push(
                        CString::new(a.as_str())
                            .map_err(|_| format!("bootstrap addr contains NUL: {a}"))?,
                    );
                }
                peer_addrs_c.push(ac);
            }
            let addr_ptrs: Vec<Vec<*const c_char>> = peer_addrs_c
                .iter()
                .map(|v| v.iter().map(|c| c.as_ptr()).collect())
                .collect();
            let peers_ffi: Vec<MaBootstrapPeer> = peer_ids_c
                .iter()
                .zip(addr_ptrs.iter())
                .map(|(pid, addrs)| MaBootstrapPeer {
                    peer_id: pid.as_ptr(),
                    addrs: if addrs.is_empty() {
                        std::ptr::null()
                    } else {
                        addrs.as_ptr()
                    },
                    addrs_len: addrs.len(),
                })
                .collect();

            let nat_c = match &cfg.nat_ext_ip {
                Some(ip) if !ip.trim().is_empty() => Some(
                    CString::new(ip.trim())
                        .map_err(|_| "nat_ext_ip contains NUL".to_owned())?,
                ),
                _ => None,
            };

            let created = await_call("libp2p_ctx_create", CREATE_WAIT_MS, |ud| unsafe {
                ma_libp2p_create(
                    if listen_ptrs.is_empty() {
                        std::ptr::null()
                    } else {
                        listen_ptrs.as_ptr()
                    },
                    listen_ptrs.len(),
                    if peers_ffi.is_empty() {
                        std::ptr::null()
                    } else {
                        peers_ffi.as_ptr()
                    },
                    peers_ffi.len(),
                    key_bytes.as_ptr(),
                    key_bytes.len(),
                    cfg.enable_discovery,
                    true,
                    nat_c
                        .as_ref()
                        .map_or(std::ptr::null(), |c| c.as_ptr()),
                    DEFAULT_MAX_CONNECTIONS,
                    cfg.log_level,
                    ud,
                )
            });
            if !created.ok || created.created == 0 {
                return Err(if created.error.is_empty() {
                    "libp2p_ctx_create returned no context".to_owned()
                } else {
                    created.error
                });
            }

            self.inbound.reset();
            *self.ctx.write().unwrap_or_else(|e| e.into_inner()) = created.created;
            self.start_reaper();

            unsafe {
                ma_libp2p_add_incoming_stream_listener(created.created as *mut c_void);
            }

            let started = self.with_context("libp2p_ctx_start", START_WAIT_MS, |ctx, ud| unsafe {
                ma_libp2p_start(ctx, ud)
            });
            if !started.ok {
                let _ = self.destroy_locked();
                return Err(started.error);
            }
            Ok(())
        }

        fn destroy_locked(&self) -> Result<(), String> {
            // 1. Set shutting_down, wake all protocolAcceptStream condvar waiters, and drain
            //    all queued unaccepted stream IDs.
            let queued = self.inbound.shutdown();
            // 2. Close & release drained streams while ctx is still valid.
            for sid in queued {
                self.close_and_release_stream(sid);
            }
            // 3. Drain & join the off-thread reaper before destroying ctx.
            self.stop_reaper();
            // 4. Coordinate ctx write-lock before libp2p_ctx_destroy so detached worker threads
            //    see "No libp2p context" cleanly with zero UAF.
            let doomed = {
                let mut g = self.ctx.write().unwrap_or_else(|e| e.into_inner());
                let old = *g;
                *g = 0;
                old
            };
            if doomed == 0 {
                return Ok(());
            }
            let rc = unsafe { ma_libp2p_destroy(doomed as *mut c_void) };
            if rc != 0 {
                return Err(format!("libp2p_ctx_destroy failed (rc={rc})"));
            }
            Ok(())
        }

        fn destroy(&self) -> Result<(), String> {
            let _life = self.lifecycle.lock().unwrap_or_else(|e| e.into_inner());
            self.destroy_locked()
        }

        fn peer_info(&self) -> Result<(String, Vec<String>), String> {
            let reply =
                self.with_context("peerInfo", CALL_WAIT_MS, |ctx, ud| unsafe {
                    ma_libp2p_peer_info(ctx, ud)
                });
            if !reply.ok {
                return Err(reply.error);
            }
            let peer_id = reply
                .value
                .get("peerId")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "peerInfo returned empty peerId".to_owned())?
                .to_owned();
            let addrs = reply
                .value
                .get("addrs")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            Ok((peer_id, addrs))
        }

        fn parse_blob_arg(args: &Value, what: &str) -> Result<Value, String> {
            let first = args
                .get(0)
                .ok_or_else(|| format!("{what}: missing argument"))?;
            match first {
                Value::String(s) => {
                    serde_json::from_str(s).map_err(|e| format!("{what}: JSON arg: {e}"))
                }
                other @ Value::Object(_) => Ok(other.clone()),
                _ => Err(format!("{what}: expected JSON object argument")),
            }
        }

        fn call(&self, method: &str, args_json: &str) -> Result<Value, String> {
            let args: Value = serde_json::from_str(args_json)
                .map_err(|e| format!("{method}: invalid args JSON: {e}"))?;
            match method {
                "mountProtocol" => {
                    let proto = args
                        .get(0)
                        .and_then(Value::as_str)
                        .ok_or("mountProtocol: missing proto string")?;
                    let proto_c =
                        CString::new(proto).map_err(|_| "mountProtocol: proto contains NUL")?;
                    let reply = self.with_context("mountProtocol", CALL_WAIT_MS, |ctx, ud| unsafe {
                        ma_libp2p_mount_protocol(ctx, proto_c.as_ptr(), ud)
                    });
                    if reply.ok {
                        Ok(json!(true))
                    } else {
                        Err(reply.error)
                    }
                }
                "protocolAcceptStream" => {
                    let obj = Self::parse_blob_arg(&args, "protocolAcceptStream")?;
                    let proto = obj
                        .get("proto")
                        .and_then(Value::as_str)
                        .ok_or("protocolAcceptStream: missing proto")?;
                    let timeout_ms = obj
                        .get("timeoutMs")
                        .and_then(Value::as_u64)
                        .unwrap_or(2_000);
                    let already_stopping = self.inbound.is_shutting_down();
                    match self
                        .inbound
                        .accept(proto, Duration::from_millis(timeout_ms))
                    {
                        AcceptOutcome::Stream { stream_id, peer_id } => {
                            Ok(json!({ "streamId": stream_id, "peerId": peer_id }))
                        }
                        AcceptOutcome::Timeout => {
                            Err("timeout waiting for inbound stream".to_owned())
                        }
                        AcceptOutcome::ShuttingDown => {
                            if already_stopping {
                                // Back off detached worker loops during teardown so they do not
                                // busy-spin before the host process exits.
                                std::thread::sleep(Duration::from_millis(200));
                            }
                            Err("No libp2p context".to_owned())
                        }
                    }
                }
                "streamReadLpJson" => {
                    let obj = Self::parse_blob_arg(&args, "streamReadLpJson")?;
                    let stream_id = obj
                        .get("streamId")
                        .and_then(Value::as_u64)
                        .ok_or("streamReadLpJson: missing streamId")?;
                    let max_size = obj
                        .get("maxSize")
                        .and_then(Value::as_i64)
                        .filter(|&n| n > 0)
                        .unwrap_or(DEFAULT_READ_MAX_BYTES);
                    let timeout_ms = obj
                        .get("timeoutMs")
                        .and_then(Value::as_u64)
                        .filter(|&ms| ms > 0)
                        .unwrap_or(60_000);
                    let reply = self.with_context(
                        "streamReadLpJson",
                        timeout_ms.saturating_add(5_000),
                        |ctx, ud| unsafe { ma_libp2p_stream_read_lp(ctx, stream_id, max_size, ud) },
                    );
                    if reply.ok {
                        Ok(reply.value)
                    } else {
                        Err(reply.error)
                    }
                }
                "streamWriteLpJson" => {
                    let obj = Self::parse_blob_arg(&args, "streamWriteLpJson")?;
                    let stream_id = obj
                        .get("streamId")
                        .and_then(Value::as_u64)
                        .ok_or("streamWriteLpJson: missing streamId")?;
                    let data_b64 = obj
                        .get("dataB64")
                        .and_then(Value::as_str)
                        .ok_or("streamWriteLpJson: missing dataB64")?;
                    let data = b64_decode(data_b64)?;
                    let reply = self.with_context("streamWriteLpJson", 30_000, |ctx, ud| unsafe {
                        ma_libp2p_stream_write_lp(
                            ctx,
                            stream_id,
                            if data.is_empty() {
                                std::ptr::null()
                            } else {
                                data.as_ptr()
                            },
                            data.len(),
                            ud,
                        )
                    });
                    if reply.ok {
                        Ok(json!(true))
                    } else {
                        Err(reply.error)
                    }
                }
                "streamReleaseJson" => {
                    let obj = Self::parse_blob_arg(&args, "streamReleaseJson")?;
                    let stream_id = obj
                        .get("streamId")
                        .and_then(Value::as_u64)
                        .ok_or("streamReleaseJson: missing streamId")?;
                    self.close_and_release_stream(stream_id);
                    Ok(json!(true))
                }
                "connectedPeers" => {
                    let direction = args
                        .get(0)
                        .and_then(Value::as_i64)
                        .unwrap_or(crate::lp::PEER_DIRECTION_OUTBOUND);
                    if unsafe { ma_libp2p_valid_direction(direction) } == 0 {
                        return Err(format!("connectedPeers: invalid direction: {direction}"));
                    }
                    let reply = self.with_context("connectedPeers", CALL_WAIT_MS, |ctx, ud| unsafe {
                        ma_libp2p_connected_peers(ctx, direction, ud)
                    });
                    if reply.ok {
                        Ok(reply.value)
                    } else {
                        Err(reply.error)
                    }
                }
                "createXpr" => {
                    let addrs_arr = args
                        .get(0)
                        .and_then(Value::as_array)
                        .ok_or("createXpr: missing addrs array")?;
                    let addrs_c: Vec<CString> = addrs_arr
                        .iter()
                        .map(|v| {
                            let s = v.as_str().ok_or("createXpr: addr must be a string")?;
                            CString::new(s).map_err(|_| "createXpr: addr contains NUL")
                        })
                        .collect::<Result<_, _>>()?;
                    let addr_ptrs: Vec<*const c_char> =
                        addrs_c.iter().map(|c| c.as_ptr()).collect();

                    let services_obj = args
                        .get(1)
                        .and_then(Value::as_object)
                        .ok_or("createXpr: missing services object")?;
                    let mut svc_ids_c: Vec<CString> = Vec::with_capacity(services_obj.len());
                    let mut svc_data: Vec<Vec<u8>> = Vec::with_capacity(services_obj.len());
                    for (id, val) in services_obj {
                        svc_ids_c.push(
                            CString::new(id.as_str())
                                .map_err(|_| "createXpr: service id contains NUL")?,
                        );
                        svc_data.push(decode_service_data_value(val)?);
                    }
                    let svc_ffi: Vec<MaServiceInfo> = svc_ids_c
                        .iter()
                        .zip(svc_data.iter())
                        .map(|(id, data)| MaServiceInfo {
                            id: id.as_ptr(),
                            data: if data.is_empty() {
                                std::ptr::null()
                            } else {
                                data.as_ptr()
                            },
                            data_len: data.len(),
                        })
                        .collect();

                    let seq_no = args.get(2).and_then(Value::as_u64).unwrap_or(0);
                    let reply = self.with_context("createXpr", CALL_WAIT_MS, |ctx, ud| unsafe {
                        ma_libp2p_create_xpr(
                            ctx,
                            if addr_ptrs.is_empty() {
                                std::ptr::null()
                            } else {
                                addr_ptrs.as_ptr()
                            },
                            addr_ptrs.len(),
                            if svc_ffi.is_empty() {
                                std::ptr::null()
                            } else {
                                svc_ffi.as_ptr()
                            },
                            svc_ffi.len(),
                            seq_no,
                            ud,
                        )
                    });
                    if reply.ok {
                        Ok(Value::String(b64(&reply.bytes)))
                    } else {
                        Err(reply.error)
                    }
                }
                "discoStartAdvertising" => {
                    let service_id = args
                        .get(0)
                        .and_then(Value::as_str)
                        .ok_or("discoStartAdvertising: missing serviceId")?;
                    let service_data = args
                        .get(1)
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .as_bytes();
                    let record_b64 = args.get(2).and_then(Value::as_str).unwrap_or("");
                    let advertisement = if record_b64.is_empty() {
                        Vec::new()
                    } else {
                        b64_decode(record_b64)?
                    };
                    let sid_c = CString::new(service_id)
                        .map_err(|_| "discoStartAdvertising: serviceId contains NUL")?;
                    let reply = self.with_context(
                        "discoStartAdvertising",
                        CALL_WAIT_MS,
                        |ctx, ud| unsafe {
                            ma_libp2p_disco_start_advertising(
                                ctx,
                                sid_c.as_ptr(),
                                if service_data.is_empty() {
                                    std::ptr::null()
                                } else {
                                    service_data.as_ptr()
                                },
                                service_data.len(),
                                if advertisement.is_empty() {
                                    std::ptr::null()
                                } else {
                                    advertisement.as_ptr()
                                },
                                advertisement.len(),
                                ud,
                            )
                        },
                    );
                    if reply.ok {
                        Ok(json!(true))
                    } else {
                        Err(reply.error)
                    }
                }
                "discoStopAdvertising" => {
                    let service_id = args
                        .get(0)
                        .and_then(Value::as_str)
                        .ok_or("discoStopAdvertising: missing serviceId")?;
                    let sid_c = CString::new(service_id)
                        .map_err(|_| "discoStopAdvertising: serviceId contains NUL")?;
                    let reply = self.with_context(
                        "discoStopAdvertising",
                        CALL_WAIT_MS,
                        |ctx, ud| unsafe {
                            ma_libp2p_disco_stop_advertising(ctx, sid_c.as_ptr(), ud)
                        },
                    );
                    if reply.ok {
                        Ok(json!(true))
                    } else {
                        Err(reply.error)
                    }
                }
                other => Err(format!("unsupported embedded libp2p method: {other}")),
            }
        }
    }

    fn own_node() -> &'static OwnNode {
        static NODE: OnceLock<OwnNode> = OnceLock::new();
        NODE.get_or_init(OwnNode::new)
    }

    pub fn create_and_start(cfg: &NodeConfig) -> Result<(), String> {
        own_node().create_and_start(cfg)
    }

    pub fn destroy() -> Result<(), String> {
        own_node().destroy()
    }

    pub fn peer_info() -> Result<(String, Vec<String>), String> {
        own_node().peer_info()
    }

    pub fn call(method: &str, args_json: &str) -> Result<Value, String> {
        own_node().call(method, args_json)
    }

    /// Loopback probe helper (used only by `src/bin/ma_loopback_probe.rs`).
    pub fn probe_client_start(bootstrap_peer_id: &str, bootstrap_addr: &str) -> Result<(), String> {
        let listen = CString::new("/ip4/127.0.0.1/tcp/0").unwrap();
        let listen_ptrs = [listen.as_ptr()];
        let pid_c = CString::new(bootstrap_peer_id).map_err(|_| "NUL in peer_id")?;
        let addr_c = CString::new(bootstrap_addr).map_err(|_| "NUL in addr")?;
        let addr_ptrs = [addr_c.as_ptr()];
        let peers = [MaBootstrapPeer {
            peer_id: pid_c.as_ptr(),
            addrs: addr_ptrs.as_ptr(),
            addrs_len: 1,
        }];
        let created = await_call("probe create", CREATE_WAIT_MS, |ud| unsafe {
            ma_libp2p_create(
                listen_ptrs.as_ptr(),
                1,
                peers.as_ptr(),
                1,
                std::ptr::null(),
                0,
                true,
                false,
                std::ptr::null(),
                32,
                5, // LOG_LEVEL_WARN
                ud,
            )
        });
        if !created.ok || created.created == 0 {
            return Err(created.error);
        }
        *own_node().ctx.write().unwrap_or_else(|e| e.into_inner()) = created.created;
        let started = own_node().with_context("probe start", START_WAIT_MS, |ctx, ud| unsafe {
            ma_libp2p_start(ctx, ud)
        });
        if !started.ok {
            let _ = own_node().destroy();
            return Err(started.error);
        }
        Ok(())
    }

    /// Loopback probe helper: lookup service records via Kademlia service discovery.
    pub fn probe_lookup(service_id: &str, service_data: &[u8]) -> Result<Value, String> {
        let sid_c = CString::new(service_id).map_err(|_| "NUL in service_id")?;
        let reply = own_node().with_context("probe lookup", 15_000, |ctx, ud| unsafe {
            ma_libp2p_lookup(
                ctx,
                sid_c.as_ptr(),
                if service_data.is_empty() {
                    std::ptr::null()
                } else {
                    service_data.as_ptr()
                },
                service_data.len(),
                ud,
            )
        });
        if reply.ok {
            Ok(reply.value)
        } else {
            Err(reply.error)
        }
    }

    /// Loopback probe helper: dial `proto`, send a length-prefixed request, read reply, close & release.
    pub fn probe_roundtrip(
        peer_id: &str,
        addr: &str,
        proto: &str,
        req_bytes: &[u8],
    ) -> Result<Vec<u8>, String> {
        let pid_c = CString::new(peer_id).map_err(|_| "NUL in peer_id")?;
        let proto_c = CString::new(proto).map_err(|_| "NUL in proto")?;
        let addr_c = CString::new(addr).map_err(|_| "NUL in addr")?;
        let addrs = [addr_c.as_ptr()];
        let dialed = own_node().with_context("probe dial", 15_000, |ctx, ud| unsafe {
            ma_libp2p_dial(
                ctx,
                pid_c.as_ptr(),
                proto_c.as_ptr(),
                addrs.as_ptr(),
                1,
                false,
                10_000,
                ud,
            )
        });
        if !dialed.ok {
            return Err(dialed.error);
        }
        let sid = dialed
            .value
            .as_u64()
            .ok_or("probe dial: missing streamId")?;
        let wrote = own_node().with_context("probe write", 15_000, |ctx, ud| unsafe {
            ma_libp2p_stream_write_lp(ctx, sid, req_bytes.as_ptr(), req_bytes.len(), ud)
        });
        if !wrote.ok {
            own_node().close_and_release_stream(sid);
            return Err(wrote.error);
        }
        let read = own_node().with_context("probe read", 30_000, |ctx, ud| unsafe {
            ma_libp2p_stream_read_lp(ctx, sid, 1 << 20, ud)
        });
        own_node().close_and_release_stream(sid);
        if !read.ok {
            return Err(read.error);
        }
        let b64_str = read
            .value
            .get("dataB64")
            .and_then(Value::as_str)
            .ok_or("probe read: missing dataB64")?;
        b64_decode(b64_str)
    }
}

#[cfg(not(test))]
pub use live::{
    call, create_and_start, destroy, peer_info, probe_client_start, probe_lookup, probe_roundtrip,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn bounded_inbound_queue_rejects_overflow_and_returns_stream_id_for_cleanup() {
        let q = InboundStreamQueue::new(2);
        assert_eq!(q.push("/p/1", 10, "peerA".into()), Ok(()));
        assert_eq!(q.push("/p/1", 11, "peerB".into()), Ok(()));
        // 3rd push overflows bound -> MUST return Err(12) so caller closes & releases it!
        assert_eq!(q.push("/p/1", 12, "peerC".into()), Err(12));
        assert_eq!(q.queued_len(), 2);

        // Popping frees a slot.
        assert_eq!(
            q.accept("/p/1", Duration::from_millis(50)),
            AcceptOutcome::Stream {
                stream_id: 10,
                peer_id: "peerA".into(),
            }
        );
        assert_eq!(q.push("/p/1", 13, "peerD".into()), Ok(()));
        assert_eq!(q.queued_len(), 2);

        // Shutdown drains all remaining unaccepted streams and rejects subsequent pushes.
        let drained = q.shutdown();
        assert_eq!(drained, vec![11, 13]);
        assert_eq!(q.queued_len(), 0);
        assert_eq!(q.push("/p/1", 14, "peerE".into()), Err(14));
    }

    #[test]
    fn shutdown_wakes_blocked_accept_waiter_immediately() {
        let q = Arc::new(InboundStreamQueue::new(4));
        let q2 = Arc::clone(&q);
        let waiter = std::thread::spawn(move || q2.accept("/p/1", Duration::from_secs(10)));
        std::thread::sleep(Duration::from_millis(40));
        let start = Instant::now();
        let drained = q.shutdown();
        assert!(drained.is_empty());
        let outcome = waiter.join().unwrap();
        assert_eq!(outcome, AcceptOutcome::ShuttingDown);
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "waiter did not wake promptly on shutdown"
        );
    }

    #[test]
    fn decode_service_data_handles_bstr_url_safe_base64() {
        let bstr_val = crate::lp::bstr(b"registry:type");
        assert_eq!(decode_service_data_value(&bstr_val).unwrap(), b"registry:type");
        assert_eq!(
            decode_service_data_value(&serde_json::json!("plain")).unwrap(),
            b"plain"
        );
    }

    #[test]
    fn parse_bootstrap_peers_groups_by_peer_id_and_rejects_bad_entries() {
        let peers = vec![
            "/ip4/127.0.0.1/tcp/4001/p2p/16Uiu2A".to_owned(),
            "/ip4/127.0.0.1/tcp/4002/p2p/16Uiu2A".to_owned(),
            "/ip4/127.0.0.1/tcp/4003/p2p/16Uiu2B".to_owned(),
        ];
        let grouped = parse_bootstrap_peers(&peers).unwrap();
        assert_eq!(grouped["16Uiu2A"].len(), 2);
        assert_eq!(grouped["16Uiu2B"].len(), 1);
        assert!(parse_bootstrap_peers(&["/ip4/127.0.0.1/tcp/4001".to_owned()]).is_err());
    }
}
