# Integrated architecture boundaries

```text
DYID identity -> DyerGov policy authorization
                       |
                       v
          SubstrateOS / FabricOS scheduler
             |          |          |
             v          v          v
          failsafe  continuity  commercial
             |          |          |
             +-----+----+-----+----+
                   v          v
               operations  DyerState adapter
                   |          |
                   +-----+----+
                         v
             governed audit / signed evidence
```

This diagram expresses intended boundaries, not a claim that all adapters are implemented. The workspace contains four independent Rust libraries. It does not contain the scheduler, DYID, DyerGov, DyerState, DyBridge, or a running daemon.

## Authority rules
- Authentication and tenant identity belong to DYID.
- Policy decisions and privileged actions belong to DyerGov.
- Resource snapshots must carry a trusted generation and be enforced atomically by the scheduler.
- Metering and recovery records require transactional persistence before becoming authoritative.
- Receipt canonicalization is deterministic serialization only; signing and verification belong to a vetted cryptographic adapter.
