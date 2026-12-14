# Benchmarking os-turn engines (coturn vs turn-rs)

Goal: measure relay throughput per unit CPU on the target firewall hardware.
Methodology identical for both engines — switch engine in the UI, run the same
client load, compare.

## Tooling

coturn ships benchmark utilities (install with the coturn engine):
- `turnutils_stunclient` — STUN binding latency/throughput
- `turnutils_uclient` — full TURN allocation + relay load generator

## Procedure

```sh
# on a LAN client (not the firewall itself)
# 1. baseline STUN (control plane)
for i in $(seq 1 200); do turnutils_stunclient -p 3478 <fw-ip>; done

# 2. relay load: 10 concurrent clients, 60s each
turnutils_uclient -u <user> -w <pass> -p 3478 -n 10 -y <fw-ip>

# 3. engine CPU while step 2 runs (on the firewall)
top -b -o cpu | grep -E 'turnserver|turn-rs'
ps -o pid,rss,vsz,command -p $(pgrep -f 'turnserver|turn-rs')
```

Pass `-e` to `turnutils_uclient` to exercise TLS once certificates are set
(coturn and turn-rs both serve `turns:`; coturn additionally supports TCP-peer
relays and TURN-over-TLS via tcp).

## What to record per engine

- relayed Mbps at fixed client load (client-side `netstat -I` delta)
- firewall CPU% (top) and RSS (ps) under that load
- allocations/sec during setup phase (uclient -n ramp)

## Acceptance for turn-rs

- Control plane (STUN binding): parity expected — both are event loops.
- Relay: within ~2x CPU-per-Mbps of coturn is acceptable for the home/lab tier;
  better wins. If turn-rs is worse beyond that, keep coturn default.
