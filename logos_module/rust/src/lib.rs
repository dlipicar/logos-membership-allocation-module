//! `membership_allocation_module` as a native Logos Core Rust SDK (`logos-sdk`) cdylib.
//!
//! Reuses upstream `rust-lib/src/server.rs` unchanged and wires:
//! - `logos_module`: Logos Core confined async provider (`_MODULE_async_api`), configuration,
//!   typed CBOR contract (`serve`, `peer_id`, `status`), one-instance guard (`[G111]`), and
//!   blocking lane (`DestroyPolicy::Detach`).
//! - `own_node`: Embedded `vacp2p/nim-libp2p` `cbind` static library server shim with XPR
//!   publishing, explicit NAT IP, and bounded inbound stream queue + UAF-free teardown (`MA-C3`).
//! - `lp_bridge`: `extern "C"` `lp_*` hooks bridging `libp2p_module` to `own_node`,
//!   `rln_lez_module` to the pinned `lez_rln_module` contract (`06b28059...`, `MA-C1`), and
//!   external `auth_verifiers[].module` calls over `RouteSet` (`MA-C4`).

pub(crate) use paymaster_lp as lp;

#[path = "../../../rust-lib/src/server.rs"]
pub mod server;

pub mod logos_module;
pub mod lp_bridge;
pub mod own_node;
