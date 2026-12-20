#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include <libp2p.h>

/* Rust-side settlement callbacks (internal to the cdylib). */
extern void ma_rs_on_done(void* ud, int code, const char* msg);
extern void ma_rs_on_bytes(void* ud, int code, const uint8_t* data, size_t len, const char* msg);
extern void ma_rs_on_created(void* ud, int code, void* ctx, const char* msg);
extern void ma_rs_on_peers_begin(void* ud, int code, const char* msg);
extern void ma_rs_on_peers_push(void* ud, const char* data, size_t len);
extern void ma_rs_on_peers_finish(void* ud);
extern void ma_rs_on_peer_info_begin(void* ud, int code, const char* peer_id, size_t peer_id_len, const char* msg);
extern void ma_rs_on_peer_info_addr(void* ud, const char* data, size_t len);
extern void ma_rs_on_peer_info_finish(void* ud);
extern void ma_rs_on_read(void* ud, int code, const uint8_t* data, size_t len, const char* msg);
extern void ma_rs_on_incoming_stream(
    const char* proto,
    size_t proto_len,
    uint64_t stream_id,
    const char* peer_id,
    size_t peer_id_len
);
extern void ma_rs_on_dialed(void* ud, int code, uint64_t stream_id, const char* msg);
extern void ma_rs_on_records_begin(void* ud, int code, const char* msg);
extern void ma_rs_on_records_peer(void* ud, const char* peer_id, size_t peer_id_len, uint64_t seq_no);
extern void ma_rs_on_records_addr(void* ud, const char* addr, size_t addr_len);
extern void ma_rs_on_records_service(
    void* ud,
    const char* id,
    size_t id_len,
    const uint8_t* data,
    size_t data_len
);
extern void ma_rs_on_records_finish(void* ud);

static void cb_done(int code, const bool* ignored, const char* message, void* ud) {
    (void)ignored;
    ma_rs_on_done(ud, code == NIMFFI_RET_OK ? 0 : (code == 0 ? 1 : code), message);
}

static void cb_bytes(int code, const NimFfiBytes* bytes, const char* message, void* ud) {
    const uint8_t* data = (bytes && bytes->data) ? bytes->data : NULL;
    size_t len = bytes ? bytes->len : 0;
    ma_rs_on_bytes(ud, code == NIMFFI_RET_OK ? 0 : (code == 0 ? 1 : code), data, len, message);
}

static void cb_created(int code, LibP2PCtx* ctx, const char* message, void* ud) {
    ma_rs_on_created(ud, code == NIMFFI_RET_OK ? 0 : (code == 0 ? 1 : code), (void*)ctx, message);
}

static void cb_peers(int code, const PeersResponse* peers, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    ma_rs_on_peers_begin(ud, ok, message);
    if (ok == 0 && peers && peers->peerIds.data) {
        for (size_t i = 0; i < peers->peerIds.len; ++i) {
            NimFfiStr s = peers->peerIds.data[i];
            ma_rs_on_peers_push(ud, s.data ? s.data : "", s.data ? s.len : 0);
        }
    }
    ma_rs_on_peers_finish(ud);
}

static void cb_peer_info(int code, const PeerInfoResponse* info, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    const char* pid = (ok == 0 && info && info->peerId.data) ? info->peerId.data : "";
    size_t pid_len = (ok == 0 && info && info->peerId.data) ? info->peerId.len : 0;
    ma_rs_on_peer_info_begin(ud, ok, pid, pid_len, message);
    if (ok == 0 && info && info->addrs.data) {
        for (size_t i = 0; i < info->addrs.len; ++i) {
            NimFfiStr s = info->addrs.data[i];
            ma_rs_on_peer_info_addr(ud, s.data ? s.data : "", s.data ? s.len : 0);
        }
    }
    ma_rs_on_peer_info_finish(ud);
}

static void cb_read(int code, const ReadResponse* read, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    const uint8_t* data = (ok == 0 && read && read->data.data) ? read->data.data : NULL;
    size_t len = (ok == 0 && read) ? read->data.len : 0;
    ma_rs_on_read(ud, ok, data, len, message);
}

static void cb_incoming_stream(const IncomingStreamEvent* evt, void* ud) {
    (void)ud;
    if (!evt) return;
    const char* proto = evt->proto.data ? evt->proto.data : "";
    size_t proto_len = evt->proto.data ? evt->proto.len : 0;
    const char* peer = evt->peerId.data ? evt->peerId.data : "";
    size_t peer_len = evt->peerId.data ? evt->peerId.len : 0;
    ma_rs_on_incoming_stream(proto, proto_len, evt->streamId, peer, peer_len);
}

static void cb_dialed(int code, const DialResponse* dialed, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    uint64_t sid = (ok == 0 && dialed) ? dialed->streamId : 0;
    ma_rs_on_dialed(ud, ok, sid, message);
}

static void cb_records(int code, const ExtendedRecordsResponse* found, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    ma_rs_on_records_begin(ud, ok, message);
    if (ok == 0 && found && found->records.data) {
        for (size_t i = 0; i < found->records.len; ++i) {
            const ExtendedPeerRecordEntry* rec = &found->records.data[i];
            ma_rs_on_records_peer(
                ud,
                rec->peerId.data ? rec->peerId.data : "",
                rec->peerId.data ? rec->peerId.len : 0,
                rec->seqNo
            );
            if (rec->addrs.data) {
                for (size_t j = 0; j < rec->addrs.len; ++j) {
                    NimFfiStr a = rec->addrs.data[j];
                    ma_rs_on_records_addr(ud, a.data ? a.data : "", a.data ? a.len : 0);
                }
            }
            if (rec->services.data) {
                for (size_t j = 0; j < rec->services.len; ++j) {
                    const ServiceInfoEntry* svc = &rec->services.data[j];
                    ma_rs_on_records_service(
                        ud,
                        svc->id.data ? svc->id.data : "",
                        svc->id.data ? svc->id.len : 0,
                        svc->data.data,
                        svc->data.len
                    );
                }
            }
        }
    }
    ma_rs_on_records_finish(ud);
}

typedef struct {
    const char* peer_id;
    const char* const* addrs;
    size_t addrs_len;
} MaBootstrapPeer;

typedef struct {
    const char* id;
    const uint8_t* data;
    size_t data_len;
} MaServiceInfo;

int ma_libp2p_create(
    const char* const* listen_addrs,
    size_t listen_addrs_len,
    const MaBootstrapPeer* peers,
    size_t peers_len,
    const uint8_t* priv_key,
    size_t priv_key_len,
    bool enable_discovery,
    bool server_mode,
    const char* nat_ext_ip,
    int64_t max_connections,
    int64_t log_level,
    void* ud
) {
    NimFfiStr* listen = NULL;
    size_t listen_count = listen_addrs_len > 0 ? listen_addrs_len : 1;
    listen = (NimFfiStr*)calloc(listen_count, sizeof(NimFfiStr));
    if (!listen) return -1;
    if (listen_addrs_len > 0) {
        for (size_t i = 0; i < listen_addrs_len; ++i) {
            listen[i] = nimffi_str(listen_addrs[i] ? listen_addrs[i] : "");
        }
    } else {
        listen[0] = nimffi_str("/ip4/127.0.0.1/tcp/0");
    }

    BootstrapNode* nodes = NULL;
    NimFfiStr** addr_arrays = NULL;
    if (peers_len > 0) {
        nodes = (BootstrapNode*)calloc(peers_len, sizeof(BootstrapNode));
        addr_arrays = (NimFfiStr**)calloc(peers_len, sizeof(NimFfiStr*));
        if (!nodes || !addr_arrays) {
            free(listen);
            free(nodes);
            free(addr_arrays);
            return -1;
        }
        for (size_t i = 0; i < peers_len; ++i) {
            nodes[i].peerId = nimffi_str(peers[i].peer_id ? peers[i].peer_id : "");
            if (peers[i].addrs_len > 0) {
                addr_arrays[i] = (NimFfiStr*)calloc(peers[i].addrs_len, sizeof(NimFfiStr));
                if (!addr_arrays[i]) {
                    for (size_t k = 0; k < i; ++k) free(addr_arrays[k]);
                    free(addr_arrays);
                    free(nodes);
                    free(listen);
                    return -1;
                }
                for (size_t j = 0; j < peers[i].addrs_len; ++j) {
                    addr_arrays[i][j] = nimffi_str(peers[i].addrs[j] ? peers[i].addrs[j] : "");
                }
            }
            nodes[i].multiaddrs.data = addr_arrays[i];
            nodes[i].multiaddrs.len = peers[i].addrs_len;
        }
    }

    Libp2pConfig cfg;
    memset(&cfg, 0, sizeof(cfg));
    cfg.logLevel = log_level;
    cfg.addrs.data = listen;
    cfg.addrs.len = listen_count;
    cfg.mountKad = enable_discovery;
    cfg.mountServiceDiscovery = enable_discovery;
    /* MA-C3: server mode enables XPR publishing so createXpr + discoStartAdvertising
       publish discoverable allocator records to Kademlia peers. */
    cfg.serviceDiscoveryMode = server_mode ? SERVICE_DISCOVERY_MODE_SERVER : SERVICE_DISCOVERY_MODE_CLIENT;
    cfg.serviceDiscoveryDisableXprPublishing = !server_mode;
    cfg.muxer = MUXER_TYPE_MPLEX;
    cfg.transport = TRANSPORT_TYPE_TCP;
    cfg.bootstrapNodes.data = nodes;
    cfg.bootstrapNodes.len = peers_len;
    cfg.privKey.data = (priv_key_len > 0) ? (uint8_t*)priv_key : NULL;
    cfg.privKey.len = priv_key_len;
    cfg.maxConnections = max_connections;
    cfg.maxConnsPerPeer = 2;
    cfg.natExplicitIp = nimffi_str(nat_ext_ip ? nat_ext_ip : "");

    int rc = libp2p_ctx_create(&cfg, &cb_created, ud);

    if (addr_arrays) {
        for (size_t i = 0; i < peers_len; ++i) free(addr_arrays[i]);
        free(addr_arrays);
    }
    free(nodes);
    free(listen);
    return rc;
}

uint64_t ma_libp2p_add_incoming_stream_listener(void* ctx) {
    return libp2p_ctx_add_on_incoming_stream_listener((LibP2PCtx*)ctx, &cb_incoming_stream, NULL);
}

int ma_libp2p_start(void* ctx, void* ud) {
    return libp2p_ctx_start((LibP2PCtx*)ctx, &cb_done, ud);
}

int ma_libp2p_destroy(void* ctx) {
    int rc = libp2p_ctx_destroy((LibP2PCtx*)ctx);
    return (rc == NIMFFI_RET_OK) ? 0 : (rc == 0 ? 1 : rc);
}

int ma_libp2p_peer_info(void* ctx, void* ud) {
    return libp2p_ctx_peer_info((LibP2PCtx*)ctx, &cb_peer_info, ud);
}

int ma_libp2p_valid_direction(int64_t direction) {
    return (direction == PEER_DIRECTION_INBOUND || direction == PEER_DIRECTION_OUTBOUND) ? 1 : 0;
}

int ma_libp2p_connected_peers(void* ctx, int64_t direction, void* ud) {
    return libp2p_ctx_connected_peers((LibP2PCtx*)ctx, (PeerDirection)direction, &cb_peers, ud);
}

int ma_libp2p_mount_protocol(void* ctx, const char* proto, void* ud) {
    return libp2p_ctx_mount_protocol((LibP2PCtx*)ctx, nimffi_str(proto ? proto : ""), &cb_done, ud);
}

int ma_libp2p_create_xpr(
    void* ctx,
    const char* const* addrs,
    size_t addrs_len,
    const MaServiceInfo* services,
    size_t services_len,
    uint64_t seq_no,
    void* ud
) {
    NimFfiStr* addr_views = NULL;
    if (addrs_len > 0) {
        addr_views = (NimFfiStr*)calloc(addrs_len, sizeof(NimFfiStr));
        if (!addr_views) return -1;
        for (size_t i = 0; i < addrs_len; ++i) {
            addr_views[i] = nimffi_str(addrs[i] ? addrs[i] : "");
        }
    }
    ServiceInfoEntry* svc_views = NULL;
    if (services_len > 0) {
        svc_views = (ServiceInfoEntry*)calloc(services_len, sizeof(ServiceInfoEntry));
        if (!svc_views) {
            free(addr_views);
            return -1;
        }
        for (size_t i = 0; i < services_len; ++i) {
            svc_views[i].id = nimffi_str(services[i].id ? services[i].id : "");
            svc_views[i].data.data = (services[i].data_len > 0) ? (uint8_t*)services[i].data : NULL;
            svc_views[i].data.len = services[i].data_len;
        }
    }
    CreateXprRequest req;
    memset(&req, 0, sizeof(req));
    req.addrs.data = addr_views;
    req.addrs.len = addrs_len;
    req.services.data = svc_views;
    req.services.len = services_len;
    req.seqNo = seq_no;

    int rc = libp2p_ctx_create_xpr((LibP2PCtx*)ctx, &req, &cb_bytes, ud);
    free(svc_views);
    free(addr_views);
    return rc;
}

int ma_libp2p_disco_start_advertising(
    void* ctx,
    const char* service_id,
    const uint8_t* service_data,
    size_t service_data_len,
    const uint8_t* advertisement,
    size_t advertisement_len,
    void* ud
) {
    StartAdvertisingRequest req;
    memset(&req, 0, sizeof(req));
    req.serviceId = nimffi_str(service_id ? service_id : "");
    req.serviceData.data = (service_data_len > 0) ? (uint8_t*)service_data : NULL;
    req.serviceData.len = service_data_len;
    req.advertisement.data = (advertisement_len > 0) ? (uint8_t*)advertisement : NULL;
    req.advertisement.len = advertisement_len;
    return libp2p_ctx_service_disco_start_advertising((LibP2PCtx*)ctx, &req, &cb_done, ud);
}

int ma_libp2p_disco_stop_advertising(void* ctx, const char* service_id, void* ud) {
    return libp2p_ctx_service_disco_stop_advertising(
        (LibP2PCtx*)ctx,
        nimffi_str(service_id ? service_id : ""),
        &cb_done,
        ud
    );
}

int ma_libp2p_stream_write_lp(
    void* ctx,
    uint64_t stream_id,
    const uint8_t* data,
    size_t data_len,
    void* ud
) {
    StreamWriteRequest req;
    memset(&req, 0, sizeof(req));
    req.streamId = stream_id;
    req.data.data = (data_len > 0) ? (uint8_t*)data : NULL;
    req.data.len = data_len;
    return libp2p_ctx_stream_write_lp((LibP2PCtx*)ctx, &req, &cb_done, ud);
}

int ma_libp2p_stream_read_lp(void* ctx, uint64_t stream_id, int64_t max_size, void* ud) {
    StreamReadLpRequest req;
    memset(&req, 0, sizeof(req));
    req.streamId = stream_id;
    req.maxSize = max_size;
    return libp2p_ctx_stream_read_lp((LibP2PCtx*)ctx, &req, &cb_read, ud);
}

int ma_libp2p_stream_close(void* ctx, uint64_t stream_id, void* ud) {
    return libp2p_ctx_stream_close((LibP2PCtx*)ctx, stream_id, &cb_done, ud);
}

int ma_libp2p_stream_release(void* ctx, uint64_t stream_id, void* ud) {
    return libp2p_ctx_stream_release((LibP2PCtx*)ctx, stream_id, &cb_done, ud);
}

int ma_libp2p_new_private_key(void* ud) {
    NewPrivateKeyRequest req;
    memset(&req, 0, sizeof(req));
    req.scheme = KEY_SCHEME_SECP256K1;
    return libp2p_static_new_private_key(&req, &cb_bytes, ud);
}

/* Additional client-side helpers used by the loopback integration probe binary. */
int ma_libp2p_dial(
    void* ctx,
    const char* peer_id,
    const char* proto,
    const char* const* addrs,
    size_t addrs_len,
    bool force_dial,
    int64_t timeout_ms,
    void* ud
) {
    NimFfiStr* addr_views = NULL;
    if (addrs_len > 0) {
        addr_views = (NimFfiStr*)calloc(addrs_len, sizeof(NimFfiStr));
        if (!addr_views) return -1;
        for (size_t i = 0; i < addrs_len; ++i) {
            addr_views[i] = nimffi_str(addrs[i] ? addrs[i] : "");
        }
    }
    DialRequest req;
    memset(&req, 0, sizeof(req));
    req.peerId = nimffi_str(peer_id ? peer_id : "");
    req.proto = nimffi_str(proto ? proto : "");
    req.multiaddrs.data = addr_views;
    req.multiaddrs.len = addrs_len;
    req.forceDial = force_dial;
    req.timeoutMs = timeout_ms;
    int rc = libp2p_ctx_dial((LibP2PCtx*)ctx, &req, &cb_dialed, ud);
    free(addr_views);
    return rc;
}

int ma_libp2p_lookup(
    void* ctx,
    const char* service_id,
    const uint8_t* service_data,
    size_t service_data_len,
    void* ud
) {
    LookupRequest query;
    memset(&query, 0, sizeof(query));
    query.serviceId = nimffi_str(service_id ? service_id : "");
    query.serviceData.data = (service_data_len > 0) ? (uint8_t*)service_data : NULL;
    query.serviceData.len = service_data_len;
    return libp2p_ctx_service_disco_lookup((LibP2PCtx*)ctx, &query, &cb_records, ud);
}
