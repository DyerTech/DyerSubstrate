# DyerSubstrateOS architecture boundaries

```text
DYID identity authority -> DyerGov policy authority
                              |
                              v
                FabricOS scheduler / dispatcher
                     |          |          |
                     v          v          v
                 core/graph  continuity  commercial
                     |          |          |
                     +---- protocol/service ----+
                                  |
                         operations / metering
                                  |
                      DyerState durable transaction
                                  |
                      governed audit / evidence

DyBridge: controlled external ingress/egress boundary.
DyerMesh: authenticated node transport and membership.
```

The diagram describes target authority boundaries. Only the core, protocol codec, fail-safe, operations, commercial, and continuity libraries are implemented in this workspace.

## Non-duplication rules

- DYID owns identity and authentication decisions.
- DyerGov owns policy and privileged-action authorization.
- DyerState owns durable state and transactional records.
- DyBridge owns controlled external boundary crossings.
- DyerMesh owns authenticated peer transport and membership.
- FabricOS owns placement, scheduling and dispatch.
- SubstrateOS core owns compute representations and execution primitives.

No library may silently impersonate an authority owned by one of these systems.
