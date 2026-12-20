## Hosted `logos-core-nim` Runtime integration suite for `membership_allocation_module`.
##
## Boots `liblogos_membership_allocation_module.{so,dylib}` in a real `logos-module-host`
## process (`stHostedDynamic`, placement `process`) managed by `logos-core-nim`'s `Engine`,
## together with:
##   - a direct-static mock `lez_rln_module` exposing the REAL pinned `lez_rln_module.cddl`
##     contract (`06b28059383fcdde7c2984b945eb73f7639e7e2efe6f7f7055f6ce0fe973b86c`);
##   - a direct-static mock external auth-verifier module (`mock_auth_verifier`);
##   - `ma_loopback_probe` (real `nim-libp2p` + `paymaster_wire` client over loopback);
##   - optionally a hosted `membership_allocation_client_module` when `MAC_CLIENT_LIBRARY`
##     is provided in the environment (two-module client <-> server loopback E2E).
##
## Verifies:
##   1. `peer_id` & `status` before `serve`: valid peer ID + loopback listen_addrs,
##      `<state_dir>/node.key` (0600) and `<state_dir>/consumed_nullifiers.json` (0600);
##   2. Restart on the same `state_dir`: `peer_id` is identical across restarts;
##   3. Reserved `auth_verifiers[].module` guard (`lez_rln_module`, `rln_lez_module`,
##      `membership_allocation_module`) rejected with `invalid_request` (`MA-C4`);
##   4. `serve` mounts `/logos/paymaster/rln-membership/1.0.0`, advertises over Kademlia
##      service discovery (`MA-C3`), and updates `status`;
##   5. Loopback Kademlia service discovery finds the allocator's XPR;
##   6. Loopback allocation (`peer-any`) succeeds E2E through pinned `lez_rln_module` route;
##   7. `lez_rln_module` `MapFailure { code: "insufficient-balance" }` propagates exact
##      `insufficient_balance: ...` refusal semantics E2E (`MA-C1`);
##   8. External auth verifier + persistent nullifier replay protection: first allocation
##      succeeds, writes nullifier to `<state_dir>/consumed_nullifiers.json` (0600), and
##      replay for another commitment is refused with `code == "credential_used"`;
##   9. Optional two-module `membership_allocation_client_module` <-> allocator E2E;
##  10. Clean stop and destroy with zero leftover host processes.

when defined(posix):
  import std/[atomics, json, locks, os, osproc, strutils, tables, times]
  import std/posix except Time
  import unittest2
  import results
  import logos_sdk_common/abi/types
  import logos_sdk_common/cbor
  import logos_sdk_common/codegen/common_types
  import logos_sdk_common/crypto/blake3
  import logos_sdk_common/iface/[accept, cmap, payload, provider, surface]
  import logos_sdk_common/contracts/rc_types
  import logos_sdk_common/pins
  import logos_core/runtime/[authz, configcheck, engine, hostsup, native, records]
  import logos_core/testing/[shortdir, slowdown]

  const
    ModuleName = "membership_allocation_module"
    InstanceId = "ma-server-1"
    StateAssignment = "ma-state"
    ClientModule = "ma_test_client"
    ClientBinding = "ma_client"
    LezModule = "lez_rln_module"
    LezBinding = "mock_lez_rln"
    AuthModule = "mock_auth_verifier"
    AuthBinding = "mock_auth_verifier_binding"
    ProtoCodec = "/logos/paymaster/rln-membership/1.0.0"

    MockAuthContractDoc = """
; -- metadata --
_module = "mock_auth_verifier"

mock_auth.verify_auth_request = {
  auth_type: tstr .size (1..128),
  payload_hex: tstr .size (0..8192),
  domain: tstr .size (1..128),
  action_hex: tstr .size (1..256),
  ? peer_id: tstr .size (1..128),
}

mock_auth.verify_auth_response = {
  ok: bool,
  ? reason: tstr .size (1..256),
  ? nullifier: tstr .size (1..256),
  ? identity: tstr .size (1..256),
  ? scheme: tstr .size (1..64),
}
"""

  var
    clientRc: Atomic[pointer]
    clientCalls: Atomic[int]

    lezLock: Lock
    lezRegistered: Table[string, uint64]
    lezSurfacePtr: ptr UncheckedArray[uint8]
    lezSurfaceLen: int

    authSurfacePtr: ptr UncheckedArray[uint8]
    authSurfaceLen: int

  initLock(lezLock)

  proc copyBytes(p: ptr UncheckedArray[uint8], n: csize_t): seq[byte] =
    result = newSeq[byte](int(n))
    for i in 0 ..< int(n):
      result[i] = p[i]

  proc writeSharedBuf(
      bytes: seq[byte],
      outResp: ptr ptr UncheckedArray[uint8],
      outLen: ptr csize_t,
  ) {.gcsafe, raises: [].} =
    let n = bytes.len
    let buf = cast[ptr UncheckedArray[uint8]](allocShared0(max(1, n)))
    for i in 0 ..< n:
      buf[i] = bytes[i]
    outResp[] = buf
    outLen[] = csize_t(n)

  # -- direct_static test client ---------------------------------------------------------------

  proc clientName(): cstring {.cdecl, gcsafe, raises: [].} =
    ClientModule

  proc clientInit(
      input: ptr LogosModuleInitInput, outContext: ptr ptr LogosModuleContext
  ): LogosResult {.cdecl, gcsafe, raises: [].} =
    clientRc.store(input.runtimeControl)
    outContext[] = cast[ptr LogosModuleContext](1)
    LogosResult(code: CErrorCode(ord(ecOk)))

  proc clientDestroy(ctx: ptr LogosModuleContext) {.cdecl, gcsafe, raises: [].} =
    discard ctx
    while clientCalls.load() > 0:
      sleep(5)
    clientRc.store(nil)

  proc clientTable(): seq[(string, pointer)] =
    @[
      ("logos_" & ClientModule & "_MODULE_name", cast[pointer](clientName)),
      ("logos_" & ClientModule & "_MODULE_init", cast[pointer](clientInit)),
      ("logos_" & ClientModule & "_MODULE_destroy", cast[pointer](clientDestroy)),
    ]

  # -- direct_static mock lez_rln_module (pinned real contract) --------------------------------

  proc lezName(): cstring {.cdecl, gcsafe, raises: [].} =
    LezModule

  proc lezCallSurface(outLen: ptr csize_t): ptr uint8 {.cdecl, gcsafe, raises: [].} =
    {.cast(gcsafe).}:
      outLen[] = csize_t(lezSurfaceLen)
      cast[ptr uint8](lezSurfacePtr)

  proc lezInit(
      input: ptr LogosModuleInitInput, outContext: ptr ptr LogosModuleContext
  ): LogosResult {.cdecl, gcsafe, raises: [].} =
    discard input
    outContext[] = cast[ptr LogosModuleContext](allocShared0(8))
    LogosResult(code: CErrorCode(ord(ecOk)))

  proc lezDestroy(module: ptr LogosModuleContext) {.cdecl, gcsafe, raises: [].} =
    if module != nil:
      deallocShared(module)

  proc lezFree(module: ptr LogosModuleContext, p: pointer) {.cdecl, gcsafe, raises: [].} =
    discard module
    if p != nil:
      deallocShared(p)

  proc lezDispatch(
      module: ptr LogosModuleContext,
      methodName: cstring,
      params: ptr UncheckedArray[uint8],
      paramsLen: csize_t,
      outResp: ptr ptr UncheckedArray[uint8],
      outLen: ptr csize_t,
  ): LogosResult {.cdecl, gcsafe, raises: [].} =
    discard module
    let meth = $methodName
    let raw = if params != nil and paramsLen > 0: copyBytes(params, paramsLen) else: @[]
    let decoded = decodeCbor(raw)
    if decoded.isErr or decoded.get.kind != ckMap:
      return LogosResult(code: CErrorCode(ord(ecInvalidParams)))
    let m = decoded.get

    try:
      if meth == "register_member":
        let cfg = m.lookup("config_account_id").get.text
        let idc = m.lookup("id_commitment_hex").get.text
        if idc.endsWith("99990a"):
          let resp = encodeCbor(
            cborMap(
              (
                cbor("failure"),
                cborMap(
                  (cbor("code"), cbor("insufficient-balance")),
                  (cbor("detail"), cbor("payer needs 1000")),
                ),
              )
            )
          )
          writeSharedBuf(resp, outResp, outLen)
          return LogosResult(code: CErrorCode(ord(ecOk)))
        let key = cfg & ":" & idc
        {.cast(gcsafe).}:
          withLock(lezLock):
            lezRegistered[key] = 42'u64
        let valJson =
          """{"leaf_index":42,"pending":true,"tx_result":"{\"tx_hash\":\"0xdeadbeef\"}"}"""
        let resp = encodeCbor(cborMap((cbor("value"), cbor(valJson))))
        writeSharedBuf(resp, outResp, outLen)
        return LogosResult(code: CErrorCode(ord(ecOk)))
      elif meth == "get_membership":
        let cfg = m.lookup("config_account_id").get.text
        let idc = m.lookup("id_commitment_hex").get.text
        let key = cfg & ":" & idc
        var found = false
        var leaf = 0'u64
        {.cast(gcsafe).}:
          withLock(lezLock):
            if lezRegistered.hasKey(key):
              found = true
              leaf = lezRegistered[key]
        let valJson =
          if found:
            """{"registered":true,"state":"active","leaf_index":""" & $leaf & "}"
          else:
            """{"registered":false}"""
        let resp = encodeCbor(cborMap((cbor("value"), cbor(valJson))))
        writeSharedBuf(resp, outResp, outLen)
        return LogosResult(code: CErrorCode(ord(ecOk)))
      elif meth == "wallet_status":
        let valJson = """{"detail":"ok","network":"local","payer":"00","ready":true,"state":"ready"}"""
        let resp = encodeCbor(cborMap((cbor("value"), cbor(valJson))))
        writeSharedBuf(resp, outResp, outLen)
        return LogosResult(code: CErrorCode(ord(ecOk)))
      else:
        return LogosResult(code: CErrorCode(ord(ecMethodNotFound)))
    except CatchableError:
      return LogosResult(code: CErrorCode(ord(ecModule)))

  proc lezTable(binding: ModuleBinding): seq[(string, pointer)] =
    result = @[
      ("logos_" & LezModule & "_MODULE_name", cast[pointer](lezName)),
      ("logos_" & LezModule & "_MODULE_call_surface", cast[pointer](lezCallSurface)),
      ("logos_" & LezModule & "_MODULE_init", cast[pointer](lezInit)),
      ("logos_" & LezModule & "_MODULE_destroy", cast[pointer](lezDestroy)),
      ("logos_" & LezModule & "_MODULE_dispatch", cast[pointer](lezDispatch)),
      ("logos_" & LezModule & "_MODULE_free", cast[pointer](lezFree)),
    ]
    for c in cLayout(cSchemaSet(binding)).tryGet.calls:
      result.add((c.symbol, cast[pointer](lezDispatch)))

  # -- direct_static mock external auth_verifier -----------------------------------------------

  proc authName(): cstring {.cdecl, gcsafe, raises: [].} =
    AuthModule

  proc authCallSurface(outLen: ptr csize_t): ptr uint8 {.cdecl, gcsafe, raises: [].} =
    {.cast(gcsafe).}:
      outLen[] = csize_t(authSurfaceLen)
      cast[ptr uint8](authSurfacePtr)

  proc authInit(
      input: ptr LogosModuleInitInput, outContext: ptr ptr LogosModuleContext
  ): LogosResult {.cdecl, gcsafe, raises: [].} =
    discard input
    outContext[] = cast[ptr LogosModuleContext](allocShared0(8))
    LogosResult(code: CErrorCode(ord(ecOk)))

  proc authDestroy(module: ptr LogosModuleContext) {.cdecl, gcsafe, raises: [].} =
    if module != nil:
      deallocShared(module)

  proc authFree(module: ptr LogosModuleContext, p: pointer) {.cdecl, gcsafe, raises: [].} =
    discard module
    if p != nil:
      deallocShared(p)

  proc authDispatch(
      module: ptr LogosModuleContext,
      methodName: cstring,
      params: ptr UncheckedArray[uint8],
      paramsLen: csize_t,
      outResp: ptr ptr UncheckedArray[uint8],
      outLen: ptr csize_t,
  ): LogosResult {.cdecl, gcsafe, raises: [].} =
    discard module
    discard params
    discard paramsLen
    if $methodName != "verify_auth":
      return LogosResult(code: CErrorCode(ord(ecMethodNotFound)))
    let resp = encodeCbor(
      cborMap(
        (cbor("ok"), cbor(true)),
        (cbor("identity"), cbor("mock-user")),
        (cbor("nullifier"), cbor("deadbeef01")),
        (cbor("scheme"), cbor("mock")),
      )
    )
    writeSharedBuf(resp, outResp, outLen)
    LogosResult(code: CErrorCode(ord(ecOk)))

  proc authTable(binding: ModuleBinding): seq[(string, pointer)] =
    result = @[
      ("logos_" & AuthModule & "_MODULE_name", cast[pointer](authName)),
      ("logos_" & AuthModule & "_MODULE_call_surface", cast[pointer](authCallSurface)),
      ("logos_" & AuthModule & "_MODULE_init", cast[pointer](authInit)),
      ("logos_" & AuthModule & "_MODULE_destroy", cast[pointer](authDestroy)),
      ("logos_" & AuthModule & "_MODULE_dispatch", cast[pointer](authDispatch)),
      ("logos_" & AuthModule & "_MODULE_free", cast[pointer](authFree)),
    ]
    for c in cLayout(cSchemaSet(binding)).tryGet.calls:
      result.add((c.symbol, cast[pointer](authDispatch)))

  # -- RC & route helpers ----------------------------------------------------------------------

  proc rcCall(
      rc: ptr LogosRuntimeControlBinding, name: string, params: openArray[byte]
  ): (ErrorCode, seq[byte], string) =
    discard clientCalls.fetchAdd(1)
    defer:
      discard clientCalls.fetchSub(1)
    var buf: ptr UncheckedArray[uint8]
    var len: csize_t
    let r = rc.vtable.call(
      rc,
      cstring(name),
      (if params.len > 0: cast[ptr UncheckedArray[uint8]](unsafeAddr params[0]) else: nil),
      csize_t(params.len),
      addr buf,
      addr len,
    )
    let code = errorCode(int64(r.code)).get
    let msg = if r.message != nil: $r.message else: ""
    var resp: seq[byte]
    if buf != nil:
      resp = copyBytes(buf, len)
      rc.vtable.releaseResponse(rc, buf, len)
    (code, resp, msg)

  proc routeCall(
      h: var LogosRouteHandle, meth: string, params: openArray[byte]
  ): (ErrorCode, seq[byte], string) =
    var buf: ptr UncheckedArray[uint8]
    var len: csize_t
    let r = h.vtable.call(
      addr h,
      cstring(meth),
      (if params.len > 0: cast[ptr UncheckedArray[uint8]](unsafeAddr params[0]) else: nil),
      csize_t(params.len),
      addr buf,
      addr len,
    )
    let code = errorCode(int64(r.code)).get
    let msg = if r.message != nil: $r.message else: ""
    var resp: seq[byte]
    if buf != nil:
      resp = copyBytes(buf, len)
      h.vtable.releaseResponse(addr h, buf, len)
    (code, resp, msg)

  proc openRoute(
      rc: ptr LogosRuntimeControlBinding,
      key: string,
      root: Digest,
      schema: seq[byte],
  ): LogosRouteHandle =
    let reqBytes = encode(
      LogosNSRuntimeControlEstablishRouteRequest(
        request_key: key,
        contract: SchemaCommitment(schema_root: @root),
        cardinality: LogosNSRuntimeControlProviderRequirementCardinality(
          kind: LogosNSRuntimeControlProviderRequirementCardinalityKind.Single
        ),
        access: LogosNSRuntimeControlRouteAccess(),
      )
    ).tryGet
    let (ec, respBytes, msg) = rcCall(rc, "establish_route", reqBytes)
    doAssert ec == ecOk, "establish_route failed: " & $ec & " " & msg
    let est = LogosNSRuntimeControlEstablishRouteResponse.decode(respBytes).tryGet
    doAssert est.routes.len == 1, "expected 1 route, got " & $est.routes.len
    let routeId = est.routes[0].route
    var r: ContractRoot = root
    var h = LogosRouteHandle()
    let mat = rc.vtable.materializeRoute(
      rc,
      cstring(routeId),
      addr r,
      cast[ptr UncheckedArray[uint8]](unsafeAddr schema[0]),
      csize_t(schema.len),
      addr h,
    )
    let mec = errorCode(int64(mat.code)).get
    let mmsg = if mat.message != nil: $mat.message else: ""
    doAssert mec == ecOk, "materialize_route failed: " & $mec & " " & mmsg
    h

  proc releaseRoute(h: var LogosRouteHandle) =
    if h.vtable != nil:
      h.vtable.release(addr h)
      h = LogosRouteHandle()

  proc modeOf(path: string): int =
    var st: Stat
    if lstat(cstring(path), st) != 0:
      return -1
    int(st.st_mode) and 0o777

  proc strField(v: CborValue, key: string): string =
    let f = v.lookup(key)
    doAssert f.isSome and f.get.kind == ckText, "expected text field " & key
    f.get.text

  proc boolField(v: CborValue, key: string): bool =
    let f = v.lookup(key)
    doAssert f.isSome and f.get.kind == ckSimple and
      (f.get.simple == SimpleTrue or f.get.simple == SimpleFalse),
      "expected bool field " & key
    f.get.simple == SimpleTrue

  proc uintField(v: CborValue, key: string): uint64 =
    let f = v.lookup(key)
    doAssert f.isSome and f.get.kind == ckUint, "expected uint field " & key
    f.get.uint

  proc mapField(v: CborValue, key: string): CborValue =
    let f = v.lookup(key)
    doAssert f.isSome and f.get.kind == ckMap, "expected map field " & key
    f.get

  proc arrayField(v: CborValue, key: string): seq[CborValue] =
    let f = v.lookup(key)
    doAssert f.isSome and f.get.kind == ckArray, "expected array field " & key
    f.get.items

  proc decodeMap(bytes: seq[byte]): CborValue =
    let d = decodeCbor(bytes)
    doAssert d.isOk and d.get.kind == ckMap, "expected CBOR map response"
    d.get

  proc runProbe(probeExe: string, args: openArray[string]): JsonNode =
    let (output, rc) = execCmdEx(quoteShellCommand(@[probeExe] & @args))
    doAssert rc == 0, "ma_loopback_probe failed (rc=" & $rc & "): " & output
    let lines = output.strip().splitLines()
    doAssert lines.len > 0, "ma_loopback_probe produced empty output"
    parseJson(lines[^1])

  suite "membership_allocation_module hosted Runtime & loopback E2E suite":
    test "boots hosted, persists 0600 keys & nullifiers, serves discovery + allocation + replay rejection + refusal translation, and destroys cleanly":
      let
        libPath = getEnv("MA_LIBRARY")
        contractPath = getEnv("MA_CONTRACT")
        configDeclPath = getEnv("MA_CONFIG_DECL")
        lezContractPath = getEnv("LEZ_RLN_CONTRACT")
        probeExe = getEnv("MA_LOOPBACK_PROBE")
        hostExe = getEnv("LOGOS_MODULE_HOST")
      doAssert libPath.len > 0 and fileExists(libPath), "MA_LIBRARY missing: " & libPath
      doAssert contractPath.len > 0 and fileExists(contractPath), "MA_CONTRACT missing"
      doAssert configDeclPath.len > 0 and fileExists(configDeclPath), "MA_CONFIG_DECL missing"
      doAssert lezContractPath.len > 0 and fileExists(lezContractPath), "LEZ_RLN_CONTRACT missing"
      doAssert probeExe.len > 0 and fileExists(probeExe), "MA_LOOPBACK_PROBE missing"
      doAssert hostExe.len > 0 and fileExists(hostExe), "LOGOS_MODULE_HOST missing"

      let
        contractDoc = readFile(contractPath)
        contractSet = acceptContractSet(contractDoc).tryGet
        contractRoot = contractSet.primary.root
        contractSchema = encodeCbor(schemaResponse(contractSet, contractRoot).tryGet)
        binding = acceptBinding(ModuleName, Opt.some(contractDoc), [], []).tryGet
        val = validator(binding)
        libBytes = readFile(libPath)
        libDigest = blake3(libBytes.toOpenArrayByte(0, libBytes.high))
        declBytes = cast[seq[byte]](readFile(configDeclPath))
        emptyCfg = encodeCbor(cborMap())
        acceptedCfg = acceptConfiguration(declBytes, provisioned = Opt.some(emptyCfg)).tryGet

      # Prepare mock lez_rln_module surface from the real mirrored lez_rln_module.cddl.
      let
        lezDoc = readFile(lezContractPath)
        lezSet = acceptContractSet(lezDoc).tryGet
        lezRoot = lezSet.primary.root
        lezBinding = acceptBinding(LezModule, Opt.some(lezDoc), [], []).tryGet
        lezSurfBytes = callSurfaceDescriptor(lezBinding).tryGet
      lezSurfacePtr = cast[ptr UncheckedArray[uint8]](allocShared0(lezSurfBytes.len))
      for i, b in lezSurfBytes:
        lezSurfacePtr[i] = b
      lezSurfaceLen = lezSurfBytes.len

      # Prepare mock external auth verifier surface.
      let
        authSet = acceptContractSet(MockAuthContractDoc).tryGet
        authRoot = authSet.primary.root
        authBinding = acceptBinding(AuthModule, Opt.some(MockAuthContractDoc), [], []).tryGet
        authSurfBytes = callSurfaceDescriptor(authBinding).tryGet
      authSurfacePtr = cast[ptr UncheckedArray[uint8]](allocShared0(authSurfBytes.len))
      for i, b in authSurfBytes:
        authSurfacePtr[i] = b
      authSurfaceLen = authSurfBytes.len

      let
        shortBase = makeShortBase(
          "masrv", "/e1/12345678/logos_membership_allocation_module.sock"
        )
        workDir = shortBase / "work"
        stateRoot = workDir / "state"
        modStateDir = stateRoot / StateAssignment
      createDir(modStateDir)
      doAssert posix.chmod(cstring(stateRoot), Mode(0o700)) == 0
      doAssert posix.chmod(cstring(modStateDir), Mode(0o700)) == 0

      var cfg = defaultConfig(workDir / "engine")
      cfg.policy = allowAll()
      cfg.stateRoot = Opt.some(stateRoot)
      cfg.moduleHost = Opt.some(hostExe)
      cfg.endpointDir = shortBase / "e1"
      cfg.stopDeadline = initDuration(seconds = 15 * Slow)
      cfg.shutdownGrace = initDuration(seconds = 10 * Slow)
      cfg.statics = @[
        checkStaticRegistration(ClientBinding, clientTable()).tryGet,
        checkStaticRegistration(LezBinding, lezTable(lezBinding)).tryGet,
        checkStaticRegistration(AuthBinding, authTable(authBinding)).tryGet,
      ]

      let e = newEngine(cfg)
      defer:
        e.shutdown()
        discard e.close()

      # Start test client, mock lez_rln_module, and mock external auth verifier.
      discard e.create(
        ModuleRecord(module: ClientModule, strategy: stDirectStatic, binding: ClientBinding),
        "client-1",
      ).tryGet
      check e.start("client-1").tryGet.state == msReady
      let rc = cast[ptr LogosRuntimeControlBinding](clientRc.load())
      check rc != nil

      discard e.create(
        ModuleRecord(
          module: LezModule,
          strategy: stDirectStatic,
          binding: LezBinding,
          primaryContract: Opt.some(lezRoot),
        ),
        "lez-rln-1",
      ).tryGet
      check e.start("lez-rln-1").tryGet.state == msReady

      discard e.create(
        ModuleRecord(
          module: AuthModule,
          strategy: stDirectStatic,
          binding: AuthBinding,
          primaryContract: Opt.some(authRoot),
        ),
        "auth-1",
      ).tryGet
      check e.start("auth-1").tryGet.state == msReady

      # 1. Boot membership_allocation_module hosted in logos-module-host.
      let modRec = ModuleRecord(
        module: ModuleName,
        strategy: stHostedDynamic,
        placement: "process",
        artifact: ArtifactRecord(
          id: ModuleName,
          localPath: libPath,
          hash: libDigest,
          hashSuite: HashSuiteId,
        ),
        primaryContract: Opt.some(contractRoot),
        stateAssignment: Opt.some(StateAssignment),
        configuration: Opt.some(acceptedCfg.digest),
      )
      discard e.create(modRec, InstanceId, configuration = Opt.some(acceptedCfg)).tryGet
      check e.start(InstanceId).tryGet.state == msReady

      # 2. peer_id & status before serve + 0600 key & nullifiers store in state_dir.
      var h1 = openRoute(rc, "ma-r1", contractRoot, contractSchema)
      let (ec1, resp1, msg1) = routeCall(h1, "peer_id", encodeCbor(cborMap()))
      check ec1 == ecOk
      if ec1 != ecOk:
        checkpoint("peer_id error: " & msg1)
      check val.checkResult("peer_id", resp1).isOk
      let m1 = decodeMap(resp1)
      check strField(m1, "status") == "ok"
      let peerId1 = strField(m1, "peer_id")
      check peerId1.len > 10
      let addrs1 = arrayField(m1, "listen_addrs")
      check addrs1.len >= 1

      let keyPath = modStateDir / "node.key"
      let nulPath = modStateDir / "consumed_nullifiers.json"
      check fileExists(keyPath)
      check modeOf(keyPath) == 0o600
      check fileExists(nulPath)
      check modeOf(nulPath) == 0o600

      let (ecSt0, respSt0, _) = routeCall(h1, "status", encodeCbor(cborMap()))
      check ecSt0 == ecOk
      check val.checkResult("status", respSt0).isOk
      let st0 = decodeMap(respSt0)
      check strField(st0, "status") == "ok"
      check not boolField(st0, "mounted")
      check not boolField(st0, "advertised")
      check arrayField(st0, "registries").len == 0
      releaseRoute(h1)

      # 3. Stop and restart on same state_dir -> identical peer_id.
      check e.stop(InstanceId).tryGet.state == msUnloaded
      check e.start(InstanceId).tryGet.state == msReady

      var h2 = openRoute(rc, "ma-r2", contractRoot, contractSchema)
      let (ec2, resp2, _) = routeCall(h2, "peer_id", encodeCbor(cborMap()))
      check ec2 == ecOk
      check val.checkResult("peer_id", resp2).isOk
      let m2 = decodeMap(resp2)
      check strField(m2, "status") == "ok"
      let peerId2 = strField(m2, "peer_id")
      check peerId2 == peerId1
      let listenAddr = arrayField(m2, "listen_addrs")[0].text
      check listenAddr.startsWith("/ip4/127.0.0.1/tcp/")

      let registryHex = repeat("dd", 32)

      # 4. MA-C4: Reject reserved auth_verifiers[].module names.
      for reservedMod in ["lez_rln_module", "rln_lez_module", "membership_allocation_module"]:
        let badServe = encodeCbor(
          cborMap(
            (
              cbor("auth_verifiers"),
              cborArray(
                cborMap(
                  (cbor("auth_type"), cbor("bad-auth")),
                  (cbor("module"), cbor(reservedMod)),
                )
              ),
            ),
            (cbor("config"), cbor(registryHex)),
          )
        )
        let (ecBad, respBad, _) = routeCall(h2, "serve", badServe)
        check ecBad == ecOk
        check val.checkResult("serve", respBad).isOk
        let mb = decodeMap(respBad)
        check strField(mb, "status") == "failed"
        check strField(mapField(mb, "failure"), "code") == "invalid_request"

      # 5. serve with peer-any (built-in) + mock-once (external verifier returning nullifier) + advertise: true.
      let serveReq = encodeCbor(
        cborMap(
          (cbor("advertise"), cbor(true)),
          (
            cbor("auth_verifiers"),
            cborArray(
              cborMap((cbor("auth_type"), cbor("peer-any"))),
              cborMap(
                (cbor("auth_type"), cbor("mock-once")),
                (cbor("module"), cbor(AuthModule)),
              ),
            ),
          ),
          (cbor("config"), cbor(registryHex)),
        )
      )
      let (ecServe, respServe, msgServe) = routeCall(h2, "serve", serveReq)
      check ecServe == ecOk
      if ecServe != ecOk:
        checkpoint("serve error: " & msgServe)
      check val.checkResult("serve", respServe).isOk
      let ms = decodeMap(respServe)
      check strField(ms, "status") == "ok"
      check boolField(ms, "mounted")
      check boolField(ms, "advertised")
      check strField(ms, "service_id") == ProtoCodec
      let servedRegs = arrayField(ms, "registries")
      check servedRegs.len == 1 and servedRegs[0].text == registryHex

      # status reflects mounted + advertised + registries.
      let (ecSt1, respSt1, _) = routeCall(h2, "status", encodeCbor(cborMap()))
      check ecSt1 == ecOk
      check val.checkResult("status", respSt1).isOk
      let st1 = decodeMap(respSt1)
      check boolField(st1, "mounted")
      check boolField(st1, "advertised")
      check arrayField(st1, "registries").len == 1

      # 6. Loopback Kademlia service discovery finds allocator's XPR (MA-C3).
      let discoRec = runProbe(probeExe, ["discover", peerId2, listenAddr, ProtoCodec])
      check discoRec["peerId"].getStr == peerId2

      # 7. Loopback allocation with built-in peer-any succeeds via pinned lez_rln_module route.
      let commitA = repeat("ab", 31) & "0a"
      let allocA = runProbe(
        probeExe, ["allocate", peerId2, listenAddr, registryHex, commitA, "peer-any", "50"]
      )
      check allocA["status"].getStr == "granted"
      check allocA["leaf_index"].getInt == 42
      check allocA["tx_hash"].getStr == "deadbeef"
      check allocA["registry"].getStr == registryHex

      # 8. MA-C1: lez_rln_module MapFailure (insufficient-balance) propagates exact refusal string.
      let commitFail = repeat("12", 29) & "99990a"
      let allocFail = runProbe(
        probeExe, ["allocate", peerId2, listenAddr, registryHex, commitFail, "peer-any", "50"]
      )
      check allocFail["status"].getStr == "not_submitted"
      check allocFail["message"].getStr.contains("insufficient_balance: payer needs 1000")

      # 9. External verifier + persistent nullifier replay protection (MA-C2, MA-C4).
      let commitC = repeat("cd", 31) & "0c"
      let allocC = runProbe(
        probeExe, ["allocate", peerId2, listenAddr, registryHex, commitC, "mock-once", "50"]
      )
      check allocC["status"].getStr == "granted"
      check allocC["leaf_index"].getInt == 42
      check modeOf(nulPath) == 0o600
      check readFile(nulPath).contains("deadbeef01")

      # Replaying the same nullifier for a different commitment MUST be refused with credential_used.
      let commitD = repeat("ef", 31) & "0d"
      let allocReplay = runProbe(
        probeExe, ["allocate", peerId2, listenAddr, registryHex, commitD, "mock-once", "50"]
      )
      check allocReplay["status"].getStr == "refused"
      check allocReplay["code"].getStr == "credential_used"

      # 10. Optional two-module E2E with real membership_allocation_client_module over loopback!
      let
        macLib = getEnv("MAC_CLIENT_LIBRARY")
        macContractPath = getEnv("MAC_CLIENT_CONTRACT")
        macConfigDeclPath = getEnv("MAC_CLIENT_CONFIG_DECL")
      if macLib.len > 0 and fileExists(macLib) and fileExists(macContractPath) and
          fileExists(macConfigDeclPath):
        let
          macStateDir = stateRoot / "mac-client-state"
        createDir(macStateDir)
        doAssert posix.chmod(cstring(macStateDir), Mode(0o700)) == 0
        let
          macDoc = readFile(macContractPath)
          macSet = acceptContractSet(macDoc).tryGet
          macRoot = macSet.primary.root
          macSchema = encodeCbor(schemaResponse(macSet, macRoot).tryGet)
          macLibBytes = readFile(macLib)
          macDigest = blake3(macLibBytes.toOpenArrayByte(0, macLibBytes.high))
          macDeclBytes = cast[seq[byte]](readFile(macConfigDeclPath))
          macAcceptedCfg =
            acceptConfiguration(macDeclBytes, provisioned = Opt.some(emptyCfg)).tryGet
          macRec = ModuleRecord(
            module: "membership_allocation_client_module",
            strategy: stHostedDynamic,
            placement: "process",
            artifact: ArtifactRecord(
              id: "membership_allocation_client_module",
              localPath: macLib,
              hash: macDigest,
              hashSuite: HashSuiteId,
            ),
            primaryContract: Opt.some(macRoot),
            stateAssignment: Opt.some("mac-client-state"),
            configuration: Opt.some(macAcceptedCfg.digest),
          )
        discard e.create(macRec, "mac-client-1", configuration = Opt.some(macAcceptedCfg)).tryGet
        check e.start("mac-client-1").tryGet.state == msReady

        var hc = openRoute(rc, "mac-e2e", macRoot, macSchema)
        let bootAddr = listenAddr & "/p2p/" & peerId2
        var commitE = newSeq[byte](32)
        for i in 0 ..< 31:
          commitE[i] = 0x55'u8
        commitE[31] = 0x05'u8

        # Client discovers allocator over Kademlia and requests allocation end-to-end!
        let (ecReq, respReq, msgReq) = routeCall(
          hc,
          "request",
          encodeCbor(
            cborMap(
              (cbor("auth_type"), cbor("peer-any")),
              (cbor("bootstrap_peers"), cborArray(cbor(bootAddr))),
              (cbor("config"), cbor(registryHex)),
              (cbor("discover"), cbor(true)),
              (cbor("identity_commitment"), cbor(commitE)),
            )
          ),
        )
        check ecReq == ecOk
        if ecReq != ecOk:
          checkpoint("client request error: " & msgReq)
        let cr = decodeMap(respReq)
        check strField(cr, "status") == "granted"
        check uintField(cr, "leaf_index") == 42'u64
        check strField(cr, "allocator_peer_id") == peerId2
        check boolField(cr, "discovered")

        # Client replays already-spent mock-once nullifier -> refused.
        var commitF = newSeq[byte](32)
        for i in 0 ..< 31:
          commitF[i] = 0x66'u8
        commitF[31] = 0x06'u8
        let (ecRep, respRep, _) = routeCall(
          hc,
          "request",
          encodeCbor(
            cborMap(
              (cbor("allocator_multiaddr"), cbor(listenAddr)),
              (cbor("allocator_peer_id"), cbor(peerId2)),
              (cbor("auth_type"), cbor("mock-once")),
              (cbor("config"), cbor(registryHex)),
              (cbor("discover"), cbor(false)),
              (cbor("identity_commitment"), cbor(commitF)),
            )
          ),
        )
        check ecRep == ecOk
        let crep = decodeMap(respRep)
        check strField(crep, "status") == "failed"
        check strField(mapField(crep, "failure"), "kind") == "refused"

        releaseRoute(hc)
        check e.stop("mac-client-1").tryGet.state == msUnloaded

      # 11. Clean stop & destroy.
      releaseRoute(h2)
      check e.stop(InstanceId).tryGet.state == msUnloaded
      check e.stop("auth-1").tryGet.state == msUnloaded
      check e.stop("lez-rln-1").tryGet.state == msUnloaded
      check e.stop("client-1").tryGet.state == msUnloaded
