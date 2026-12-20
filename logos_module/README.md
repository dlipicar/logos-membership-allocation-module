# membership_allocation_module for Logos Core

The Logos Core port of the RLN membership allocation server. It mounts
`/logos/paymaster/rln-membership/1.0.0` on an embedded `nim-libp2p` node, advertises served
`(registry, auth_type)` pairs over Kademlia service discovery, authenticates inbound requests,
enforces persistent nullifier replay protection inside `<state_dir>`, and registers memberships
through `lez_rln_module` over a pinned Logos Core route.

It is built with the Rust SDK (`placement = "process"`). Upstream's `../rust-lib/src/server.rs` is
compiled in unchanged; [`../README.md`](../README.md) describes the allocator engine and built-in
auth vectors.

## Build and test

```sh
nix build 'git+file:///path/to/logos-membership-allocation-module?dir=logos_module'
nix flake check 'git+file:///path/to/logos-membership-allocation-module?dir=logos_module'
```

| Output | What |
|---|---|
| `membership-allocation-module` (default) | `lib/liblogos_membership_allocation_module.{dylib,so}`, the contract, the configuration schema, its declaration and the export lists |
| `membership-allocation-crate` | The crate's library and loopback test probe; Rust unit tests run during the build |
| `libp2p-cbind` | `nim-libp2p`'s C binding, linked statically into the library |

| Check | What |
|---|---|
| `membership-allocation-hosted` | Hosted integration test in `logos-module-host` under `logos-core-nim`: key/peer ID persistence across restart, reserved auth-verifier rejection, Kademlia XPR discovery, loopback allocation through pinned `lez_rln_module`, refusal code propagation, external verifier + nullifier replay rejection, and clean destroy |
| `membership-allocation-conform` | `lcn-conform` against the built shared library |
| `membership-allocation-binary-check` | `logos-module-check --lang rust --placement process`: canonical exports and linked runtime |

## Contract

`membership_allocation_module.cddl`:

| Method | What it does |
|---|---|
| `serve` | Configures served registries and `auth_verifiers`, mounts `/logos/paymaster/rln-membership/1.0.0`, and optionally advertises over libp2p service discovery |
| `peer_id` | Returns the embedded libp2p node's peer ID and bound listen multiaddrs |
| `status` | Returns current `mounted`, `peer_id`, `listen_addrs`, `registries`, and `advertised` state |

`consumedNullifiersPath` is intentionally absent from the wire schema. Nullifier persistence is
unconditionally pinned to `<state_dir>/consumed_nullifiers.json` (mode `0600`).

> **Security note on `auth_verifiers[].config_json`:** `config_json` carries public verifier
> configuration (allowlists, public keys, thresholds) and is not marked `_sensitive` in the
> contract. Operators must **never** place secret material (private keys, API secrets, bearer
> tokens) in `auth_verifiers[].config_json`.

Reserved module names (`lez_rln_module`, `rln_lez_module`, `membership_allocation_module`,
`libp2p_module`) are rejected in `auth_verifiers[].module`.

## Configuration

`membership_allocation_module_configuration.cddl`. All fields are optional:

| Field | Meaning | Default |
|---|---|---|
| `listen_addrs` | Multiaddrs the embedded libp2p server listens on | `["/ip4/127.0.0.1/tcp/0"]` |
| `bootstrap_peers` | `/…/p2p/<peerId>` multiaddrs for Kademlia / service discovery | `[]` |
| `enable_discovery` | Mount Kademlia DHT and server-mode service discovery (XPR publishing enabled) | `true` |
| `nat_ext_ip` | Explicit external IP (`cfg.natExplicitIp`) advertised when binding `0.0.0.0` behind NAT/LAN/WAN | none |
| `log_level` | `error`, `warn`, `info`, or `debug` on standard error | `warn` |

The module requires a state directory (`init.state_dir`, mode `0700`). Inside it, the module
persists:

- `node.key` (mode `0600`): secp256k1 libp2p identity key so `peer_id` stays stable across restarts. Treat as a secret.
- `consumed_nullifiers.json` (mode `0600`): consumed auth-vector nullifiers for replay protection.

## Permissions

- **Registry access (`lez_rln_module`, pinned contract `06b28059383fcdde7c2984b945eb73f7639e7e2efe6f7f7055f6ce0fe973b86c`):**
  Requires Runtime Control `establish_route` plus `establish-route` and `call` on `lez_rln_module`
  (`register_member`, `get_membership`, and optionally `get_registry_bounds`, `check_registry`,
  `wallet_status`). No `list_modules` or `describe_provider` grant is required unless an external
  `auth_verifiers[].module` is configured.
- **Optional external `auth_verifiers[].module`:**
  Requires Runtime Control `list_modules`, `describe_provider`, and `establish_route`, plus
  `establish-route` and `call` (`verify_auth`) on the external verifier's contract. If Capability
  Authority denies the route, verification fails closed.

## Limits

- **A panic ends the process.** The crate is built with `panic = "abort"`. Always run this module
  in its own host process (`hosted_dynamic`, `placement = "process"`). `init` installs the SDK's
  `HookScope::WholeLibrary` panic hook before and after `nim-libp2p` initialization so no panic on
  any thread prints its message.
- **One instance per process (`[G111]`).** The embedded libp2p node, `paymaster_lp` registry, and
  log level are process-wide; a second concurrent `_init` in the same process fails with a module
  error.
- **Bounded inbound stream queue.** Inbound `/logos/paymaster/rln-membership/1.0.0` streams are
  bounded; overflow or shutdown immediately closes and releases rejected streams off the nim-ffi
  dispatch thread.
- **Detached blocking lane.** `_destroy` tears down the embedded libp2p node (waking accept waiters
  and closing/releasing queued streams before `libp2p_ctx_destroy`) and detaches any stuck blocking
  workers (`DestroyPolicy::Detach`).
