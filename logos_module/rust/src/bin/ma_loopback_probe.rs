//! Loopback libp2p integration probe for `membership_allocation_module`'s hosted test suite.
//! Exercises real Kademlia service-discovery XPR lookup and real `/logos/paymaster/rln-membership/1.0.0`
//! protobuf `SponsorRequest` / `SponsorResponse` exchanges over loopback TCP + mplex.

use std::time::Duration;

use logos_membership_allocation_module::own_node;
use membership_allocation_action::{self as action, Grant, ACTION_KIND, CODEC, COMMITMENT_LEN};
use paymaster_wire::envelope::{SponsorRequest, SponsorResponse, Status};
use serde_json::{json, Value};

fn usage() -> ! {
    eprintln!(
        "usage:\n  \
         ma_loopback_probe discover <peer_id> <multiaddr> <service_id> [service_data]\n  \
         ma_loopback_probe allocate <peer_id> <multiaddr> <registry_hex> <commitment_hex> <auth_type> [rate]"
    );
    std::process::exit(2);
}

fn status_str(s: Status) -> &'static str {
    match s {
        Status::Granted => "granted",
        Status::Refused => "refused",
        Status::NotSubmitted => "not_submitted",
        Status::Unconfirmed => "unconfirmed",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
    }
    match args[1].as_str() {
        "discover" => {
            if args.len() < 5 {
                usage();
            }
            let peer_id = &args[2];
            let addr = &args[3];
            let service_id = &args[4];
            let service_data = args.get(5).map(|s| s.as_bytes()).unwrap_or(&[]);

            if let Err(e) = own_node::probe_client_start(peer_id, addr) {
                eprintln!("probe_client_start failed: {e}");
                std::process::exit(1);
            }
            let mut found: Option<Value> = None;
            for _ in 0..30 {
                if let Ok(Value::Array(recs)) = own_node::probe_lookup(service_id, service_data) {
                    if let Some(rec) = recs.into_iter().find(|r| {
                        r.get("peerId").and_then(Value::as_str) == Some(peer_id.as_str())
                    }) {
                        found = Some(rec);
                        break;
                    }
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            let _ = own_node::destroy();
            match found {
                Some(rec) => {
                    println!("{rec}");
                }
                None => {
                    eprintln!("discover: peer {peer_id} not found for {service_id}");
                    std::process::exit(1);
                }
            }
        }
        "allocate" => {
            if args.len() < 7 {
                usage();
            }
            let peer_id = &args[2];
            let addr = &args[3];
            let registry_hex = &args[4];
            let commitment_hex = &args[5];
            let auth_type = &args[6];
            let rate = args.get(7).and_then(|s| s.parse::<u64>().ok());

            let commitment_bytes = hex::decode(commitment_hex).unwrap_or_else(|e| {
                eprintln!("bad commitment hex: {e}");
                std::process::exit(2);
            });
            let commitment: [u8; COMMITMENT_LEN] = commitment_bytes.try_into().unwrap_or_else(|_| {
                eprintln!("commitment must be {COMMITMENT_LEN} bytes");
                std::process::exit(2);
            });

            if let Err(e) = own_node::probe_client_start(peer_id, addr) {
                eprintln!("probe_client_start failed: {e}");
                std::process::exit(1);
            }

            let req = SponsorRequest {
                request_id: "probe-req-1".into(),
                authentication_type: auth_type.as_bytes().to_vec(),
                authentication_payload: Vec::new(),
                action_kind: ACTION_KIND.into(),
                action: action::encode(&commitment, rate),
                scope: Some(registry_hex.clone()),
            };
            let resp_bytes = match own_node::probe_roundtrip(peer_id, addr, CODEC, &req.encode()) {
                Ok(b) => b,
                Err(e) => {
                    let _ = own_node::destroy();
                    eprintln!("probe_roundtrip failed: {e}");
                    std::process::exit(1);
                }
            };
            let _ = own_node::destroy();

            let resp = match SponsorResponse::decode(&resp_bytes) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("SponsorResponse::decode failed: {e}");
                    std::process::exit(1);
                }
            };
            let mut out = json!({
                "status": status_str(resp.status),
                "code": resp.code,
                "message": resp.message,
            });
            if resp.status == Status::Granted {
                if let Some(res_bytes) = resp.result.as_deref() {
                    if let Ok(grant) = Grant::decode(res_bytes) {
                        out["leaf_index"] = json!(grant.leaf_index);
                        out["tx_hash"] = json!(grant.tx_hash);
                        out["registry"] = json!(grant.registry);
                    }
                }
            }
            println!("{out}");
        }
        _ => usage(),
    }
}
