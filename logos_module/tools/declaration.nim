## membership_allocation_module's configuration declaration, as a host
## configuration carries it (`configuration.declaration`), for the Nix package
## (`nix/module.nix`): recomputed from the schema's text (pins as data).
##
## Usage, from logos_module/:
##
##     nim c -r -d:release tools/declaration.nim \
##       membership_allocation_module_configuration.cddl <output.cbor>

import std/os

import logos_sdk_common/commitment
import logos_sdk_common/iface/accept
import logos_sdk_common/contracts/rc_types

const ConfigRoot = "membership_allocation.configuration"

proc declaration(document: string): seq[byte] =
  let set = acceptContractSet(document).valueOr:
    quit("the configuration schema: " & error, 1)
  let m = set.primary.model
  let d = m.find(ConfigRoot)
  if d.isNone:
    quit(ConfigRoot & " is not in the configuration schema", 1)
  let
    schema = @(schemaRoot(m))
    subtree = @(declarationRoot(m, d.get))
  encode(
    LogosNSModuleConfigurationConfigurationDeclaration(
      schema: LogosNSModuleConfigurationSchemaBinding(
        document: document,
        root: ConfigRoot,
        schema_commitment: LogosNSModuleConfigurationSchemaCommitment(
          schema_root: schema, schema_subtree_root: subtree
        ),
      )
    )
  ).valueOr:
    quit("the configuration declaration does not encode: " & $error, 1)

proc main() =
  if paramCount() != 2:
    quit("usage: declaration <configuration schema> <output>", 2)
  let text =
    try:
      readFile(paramStr(1))
    except IOError as e:
      quit("cannot read " & paramStr(1) & ": " & e.msg, 1)
  let bytes = declaration(text)
  try:
    writeFile(paramStr(2), cast[string](bytes))
  except IOError as e:
    quit("cannot write " & paramStr(2) & ": " & e.msg, 1)

main()
