# PythOS Handover

## Current Kai checkpoint

Kai is the native work session PythOS is building toward.
The opt-in `kai-vault-boot` profile admits a task and pinned program from
an identity-bound NVMe vault root after the UEFI handoff. A protected
PythOS task evaluates a bounded pulse and PythCore commits its continuation
and receipt. The proof covers disk selection, interruption, restart,
duplicate delivery, and invalid root rejection. [ADR 0120](decisions/0120-kai-vault-boot-root.md)

The authored world has a separate editing and recovery proof. Its native
PythTIG presentation follows the validated scene and placement records.
[World editing](decisions/0114-native-editable-world.md) ·
[Graph presentation](decisions/0118-native-graph-window.md)

Run `python -B scripts/test-kai-vault-boot.py` from the repository root.
The QEMU handoff job also runs the earlier vault, boot display, NVMe target,
world, and graph-window proofs on disposable disks.
[QEMU acceptance workflow](../.github/workflows/qemu-acceptance.yml)

Physical Kai boot requires root provisioning and hardware acceptance.
The resident Kai session and firmware-stage graph need additional design
and verification. The next interaction candidate addresses a saved task
through an authored object's typed relationship and requires an explicit
capability for the effect. The owner must invoke that implementation slice.
[ADR 0121](decisions/0121-kai-native-interaction.md)

The owner-invoked terminal slice has a standalone UEFI boot profile.
PythCore owns the physical USB keyboard and display, and a protected
PythOS task answers the read-only `help` and `status` requests. The QEMU
keyboard and display proof passed. A target ISO is ready for the AMD
controller and receiver in ADR 0117, with physical acceptance pending.
[Native terminal proof](decisions/0122-native-terminal-usb-proof.md)

The following sections retain earlier phase boundaries and evidence.

## Current Phase 14 Boundary

Secure transport was the separately authorized Phase 14 boundary and is now the
accepted bounded Phase 14 stopping point.

Phase 14 bounded UDP datagram proof is accepted locally under
[ADR 0100](decisions/0100-phase-14-udp-datagram-consumer.md), building on the frozen
boot-local `NetworkPort` boundary in
[ADR 0095](decisions/0095-phase-14-network-port-capability-abi.md). The
Ethernet-II link-layer proof is accepted under ADR 0096, and the ARP proof is accepted under ADR 0097.
The IPv4 proof is accepted locally under ADR 0098, and the ICMP Echo proof is accepted locally under ADR 0099. At UDP Task 6 implementation commit `4dc5679`,
the serialized `py -3 scripts/test-udp.py` proof passed with
`UDP_QEMU_ACCEPTANCE_OK` and one `QEMU_OUTCOME success`. Its loopback peer
observed exactly ARP request, ARP reply, UDP request, and reversed UDP reply;
the UDP frames use local MAC `52:54:00:12:34:56`, peer MAC
`02:00:00:00:00:02`, local IPv4 `192.168.14.2`, peer IPv4 `192.168.14.1`,
protocol 17, total length 35, IDs/checksums `0x1405`/`0xC971` and
`0x1406`/`0xC970`, ports `0x1405 -> 0x1406` and reversed, data `PYTHUDP`,
length 15, and checksum `0xF08A`. The four software frames are 60 bytes
excluding FCS; the UDP frames have eleven zero Ethernet pad bytes and the odd
checksum pad is arithmetic only. The seven UDP markers appeared once in order;
the oracle rejected extra transmit, storage evidence, and error markers. The
run used `--no-virtio-blk`, a snapshot-backed ESP, no non-boot virtio data disk,
no PythOS storage-path writes, and clean process and temporary-state teardown.
This is a deterministic local acceptance proof; no hosted or remote UDP
evidence is claimed.

The accepted ICMP evidence remains unchanged. At Task 6 implementation commit `de0352f`,
the serialized `py -3 scripts/test-icmp.py` proof passed with
`ICMP_QEMU_ACCEPTANCE_OK` and `QEMU_OUTCOME success`. Its loopback peer
observed exactly one ARP request/reply and one ICMP Echo request/reply, exactly
four frames total. The seven ICMP markers appeared once in order; the oracle
rejected malformed or mismatched frames, storage evidence, duplicate or
reordered markers, and extra peer transmit. The run used `--no-virtio-blk`, a
snapshot-backed ESP, and clean process and temporary-state teardown. This is a
client-only deterministic acceptance proof; no hosted or remote ICMP evidence
is claimed.

The IPv4 proof remains accepted locally under ADR 0098. At Task 6
implementation commit `27b957b1ac384fa446a66dcbef3d58ea9b553e85`, `py -3
scripts/test-ipv4.py` rebuilt the opt-in profile and passed in 21.3 seconds
with `IPV4_QEMU_ACCEPTANCE_OK`. The loopback peer observed exactly one
private-address ARP request and sent one exact reply, then observed exactly one
60-byte IPv4 request and sent one exact 60-byte reply. The source timeline was
`COM2: IPV4:BOOTSTRAPPED, IPV4:DESCRIBE_OK, IPV4:ARP_SETUP_OK, IPV4:TX_OK,
IPV4:RX_OK`; then `COM1: IPV4:TEARDOWN_REVOKED, IPV4_READY`; then `RUNNER:
QEMU_OUTCOME success`. The live oracle rejected forbidden or storage-path
evidence, duplicate/reordered markers, and extra peer transmit; none occurred.
It used `--no-virtio-blk` and a snapshot-backed ESP. No hosted IPv4 acceptance
is claimed at this checkpoint.

The accepted ARP evidence remains unchanged. Phase 14 ARP is locally accepted
under [ADR 0097](decisions/0097-phase-14-arp-consumer.md).
At feature tip `63231415efbddbd5a5b683e32179ff754c6867d1`, the Task 8 local
QEMU proof used QEMU `11.0.50 (v11.0.0-12631-g54e84cdc7a)` and passed
`ARP_QEMU_ACCEPTANCE_OK`. Its loopback peer observed exactly one 60-byte
broadcast ARP request, sent exactly one 60-byte matching reply, and completed
cleanly. The one-time source timeline was `COM2: ARP:BOOTSTRAPPED,
ARP:DESCRIBE_OK, ARP:REQUEST_OK, ARP:REPLY_OK`; then `COM1:
ARP:TEARDOWN_REVOKED, ARP_READY`; then `RUNNER: QEMU_OUTCOME success`. The
oracle rejected error, panic, timeout, transport-error, duplicate/reordered
marker, storage-path, and additional-transmit evidence; none occurred. It used
`--no-virtio-blk`. Exact storage-topology evidence is no non-boot virtio data disk attached,
no storage-path markers observed, boot ESP is snapshot-backed,
no PythOS storage-path writes, and `QEMU_OUTCOME success`.

The final local gate passed `cargo fmt --all -- --check`, `cargo test
--workspace`, `py -m unittest discover -s tests` (237 tests), and fresh ARP
self-test (9 tests) plus QEMU proof. Serialized raw Virtio, `NetworkPort`, and
link-layer self-test/QEMU regressions also passed, as did default boot
(`PYTH_DEFAULT_RECOVERY_TEST_OK`, `PYTH_DEFAULT_BOOT_TEST_OK`) and normal
session (`NORMAL_SESSION_TWO_BOOT_ACCEPTANCE_OK`); default and normal-session
profiles did not launch ARP. Full frame bytes and the exact evidence commands
are recorded in ADR 0097. Default and normal-session boot remain unchanged.

Hosted evidence is recorded by [GitHub Actions run 35178259978](https://github.com/craigCODA/pythos/actions/runs/35178259978),
which completed successfully on 2026-09-17 at verified head
`45daf7a8070b59be0a3db1728f53bf8b56d46180`. The aggregate jobs
`qemu-milestones`, `qemu-handoff`, and `qemu-acceptance` all passed. The earlier
red run 35176094046 is superseded.

Raw bytes remain below `NetworkPort`; ARP, IPv4, ICMP, and UDP semantics live in
separate native consumers. The ICMP Echo proof does not claim a complete RFC 1122 host, a general Echo server, user interface, reusable ICMP service,
routing, sockets, physical networking or NIC/Wi-Fi support, modern/interrupt
Virtio, multiqueue/offloads, multiple consumers, zero-copy, persistent state,
or PythTIG changes. The accepted UDP proof has the RFC 768 fixed datagram and
RFC 1122 UDP-checksum basis, but does not claim a complete RFC 1122 host,
general UDP support, a UDP service, socket API, port namespace or multiplexing,
ICMP error delivery, retries, timers, routing, fragmentation, TCP, DNS, TLS,
physical hardware, modern/interrupt Virtio, interrupts/MSI-X, offloads,
zero-copy, multiple consumers, persistent state, or PythTIG changes. TCP is now accepted locally as the finite proof recorded in [ADR 0101](decisions/0101-phase-14-tcp-stream-consumer.md): Task 6 observed exactly 2 ARP + 10 TCP frames, 7 TX/5 RX, nine ordered markers, one `QEMU_OUTCOME success`, `--no-virtio-blk`, snapshot-backed ESP, and clean teardown. DNS is now accepted locally under [ADR 0102](decisions/0102-phase-14-dns-query-consumer.md): Task 4 observed exactly 2 TX + 2 RX / 4 Ethernet frames, 60-byte ARP request/reply frames, a 74-byte DNS query, a 90-byte DNS response, seven ordered markers, one `QEMU_OUTCOME success`, no non-boot Virtio block disk, snapshot-backed ESP, and clean teardown. Those finite protocol proofs do not claim a socket API, general protocol services, hosted/remote networking, or the excluded TCP/Phase 15 features. The finite native capability-gated socket proof is now accepted locally under [ADR 0103](decisions/0103-phase-14-capability-gated-socket-api.md): Task 4's denied profile had no `NetworkPort` capability, exactly four markers, zero TX/RX/frames, one `QEMU_OUTCOME success`, and clean teardown; its granted profile reused the existing `READ | SEND` capability and exact ADR 0101 oracle of 2 ARP + 10 TCP frames, 7 TX/5 RX and 12 total, with exactly eight socket markers, one `QEMU_OUTCOME success`, no storage evidence, and clean teardown. This local proof makes no hosted/remote claim and is not a general socket API or service; the host TCP socket carried only QEMU Virtio frames. The bounded secure-transport proof is accepted locally under [ADR 0104](decisions/0104-phase-14-secure-transport-proof.md). Granted used 21 frames and exactly nine markers. Tamper used 21 frames and exactly eight markers, preserved `REQUEST_ENCRYPTED > TAMPER_REJECTED`, and released no plaintext. Denied used zero frames and exactly four markers. Every case had one `QEMU_OUTCOME success` and clean serial/ESP artifact teardown. The private `secure-transport-tamper-probe` core profile selects the tamper terminal marker without adding public ABI. This accepted bounded proof is Phase 14's current stopping point; it does not claim production TLS, update authenticity, physical networking, or a generalized socket/TLS service. Phase 15 hardware expansion, including Lenovo Wi-Fi, remains separate. PR #28 is published; no merge, physical-media deployment,
physical Wi-Fi probe, or hosted/remote ICMP or UDP evidence is claimed.

## Current Phase 15 Opening Slice

Phase 15 has accepted the identity slice under [ADR 0105](decisions/0105-phase-15-network-hardware-identity-probe.md)
and the bounded BAR-layout slice under [ADR 0106](decisions/0106-phase-15-network-hardware-bar-layout-probe.md).
The separate `network-hardware-bar-probe` profile reads only the six standard
PCI configuration BAR fields after identity discovery. QEMU `e1000` and
`e1000e` pass the exact oracle. The Lenovo `81VS` observation recorded BDF
`02:00:00`, vendor/device `10EC:C82F`, BAR0 I/O base `0x1000`, and BAR2
`MEM64` base `0x00000000E8A00000`; the full photo and artifact hashes are in
[`docs/evidence/2026-09-24-phase-15-network-hardware-bar-layout.md`](evidence/2026-09-24-phase-15-network-hardware-bar-layout.md).
The probe remains configuration-read-only and does not alter `VirtioTransport`,
the transport adapter, `NetworkPort`, or the Phase 14 ABI. No BAR mapping or
dereference, MMIO, Ethernet/Wi-Fi datapath, firmware, DMA, interrupts,
controller ownership, or later hardware support is claimed.

The accepted bounded slice is governed by [ADR 0107](decisions/0107-phase-15-network-hardware-register-reachability.md)
and its [implementation plan](superpowers/plans/2026-09-24-phase-15-network-hardware-register-reachability.md).
The opt-in `network-hardware-register-probe` requires PCI Memory Space Enable
to be already set, maps one cache-disabled/NX 4 KiB memory-BAR window, and
performs one fixed 32-bit status read and renders the bounded result on the
framebuffer. QEMU `e1000` and `e1000e` passed. The Lenovo `81VS` boot found
`10EC:C82F` at BDF `02:00:00` with command/status `0x00100000`; Memory Space
Enable was clear, so the probe safely skipped the MMIO read. The prepared ISO is
`target/pythos-phase15-network-hardware-register-probe-20260924.iso` with
SHA-256 `9D2597044B4E120A375257A9F652BE836299F065DD6902310ACE56B06D262CE7`.
Copy it to `F:\iso` under that unique name and preserve the existing images.
No PCI/MMIO writes, device enablement, bus mastering, reset, firmware,
interrupts, DMA, queues, packets, or Ethernet/Wi-Fi operation are included.
See the [physical register-probe evidence](evidence/2026-09-24-phase-15-network-hardware-register-reachability.md).

ADR 0108 is accepted after the corrected Lenovo run. The physical framebuffer
recorded `0x00100000` → `0x00100002`, fixed register value `0x300034DB`,
restored `0x00100000`, and `no bus master`; the photo and hashes are in
[`docs/evidence/2026-09-25-phase-15-pci-memory-space-enable-lenovo.md`](evidence/2026-09-25-phase-15-pci-memory-space-enable-lenovo.md).
The first Lenovo attempt stayed violet because the initial enable path reused
ADR 0107's MSE-disabled skip policy; that correction and its verified QEMU
gates are recorded in the linked correction evidence. The tested ISO remains
at `F:\iso\pythos-phase15-pci-memory-space-enable-corrected-20260924.iso`
with SHA-256 `4DC6855E8EE14036EF40D1EC88442839EABA58D4F79C6F64A7A6DBC989A33332`.

[ADR 0109](decisions/0109-phase-15-pci-capability-metadata-snapshot.md) is
accepted with its bounded, read-only conventional PCI capability metadata
snapshot. QEMU `e1000` accepted a successful absent-list result; `e1000e`
accepted a successful four-entry PM/MSI/PCIe/MSI-X traversal. The owner-
authorized Lenovo `81VS` run recorded Realtek `10EC:C82F` at BDF `02:00:00`,
status `0x0010`, interrupt line/pin `0xFF`/`0x01`, PM `0x40`, PCIe `0x70`,
MSI `0x50`, and no MSI-X entry. This does not interpret capability control
fields or claim device readiness. See the [QEMU and Lenovo evidence record](evidence/2026-09-29-phase-15-pci-capability-metadata-snapshot.md).
`VirtioTransport`, the transport adapter, and `NetworkPort` remain unchanged.
No PCI writes, BAR mapping, MMIO/register access, MSI/MSI-X enablement, power
control, bus mastering, DMA, interrupts, reset, queues, packets, sockets,
Wi-Fi, or physical networking are authorized.

## Prior Phase 13.5 Slice 5 Normal Session Checkpoint (2026-09-14)

Local continuation: Phase 13.5 Slice 5 is implemented and locally QEMU-accepted
on `agent/phase13-5-normal-session`; PR #25 and the Slice 3-4 branch are
unchanged. [ADR 0093](decisions/0093-normal-session-wait-recovery.md) governs
normal-session waiting and one-way recovery without automatic restart; the
[Slice 5 map](superpowers/plans/2026-09-09-phase13-5-slice5-normal-session.md)
records the exact evidence. Fresh closeout passed 1,070 Rust tests, 195 Python
tests plus 229 subtests, all 16 predecessor QEMU gates, the ordinary two-boot
normal acceptance, and the separate native-fault acceptance. The actual normal
core strict Clippy profile still fails on 871 dead-code diagnostics versus 874
for the compatibility baseline; strict complete proof profiles and both normal
user binaries pass. Final controller whole-branch review of
`cb86242..69d304f` found no Critical or Important findings. Minor deferred
items are the isolated unknown-exit fixture, stale PS/2 commentary, and the
disclosed strict-normal lint debt. No remote, merge, publication, USB, or
physical write is claimed.

## Prior Phase 13.5 Slices 3-4 Viewing Checkpoint (2026-09-09)

Current authorized scope: Phase 13.5 Slices 3 and 4, explicitly invoked together
on 2026-09-09. Implementation and current verification live in the
[single map](superpowers/plans/2026-09-09-phase13-5-slices3-4.md), with new boundary
decisions in [ADR 0092](decisions/0092-retained-viewing-presentation.md).
Stop before Slice 5; no default boot cutover or new physical acceptance.
Slices 3 and 4 are accepted locally in the bounded QEMU profile, with all seven
predecessor regressions passing. They are not merged or published.
The merged baseline remains the accepted opt-in Slice 2 profile. ADR 0090
records Slice 1's capability-gated ring-3 input delivery. ADR 0091 records
Slice 2's bounded retained session-runtime lifecycle. ADR 0089 remains the
semantic authority for Viewing, and neither Slice 1 nor Slice 2 cuts Viewing
or the retained runtime into normal boot. Phase 12 `path-vs-graph-decision` is
recorded through ADR 0069 and `docs/semantic-checkpoint-contract.md`; Phase 12
`path-resolution` is recorded through ADR 0070 and
`PYTHOS:CORE:OBJECT_LOCATOR_RESOLUTION_READY`; ADR 0071 records the finite
loader read-bound increase required by the Slice 2 debug acceptance image; and
Phase 12 `path-adversarial-suite` is recorded through ADR 0072 and
`PYTHOS:CORE:PHASE_12_COMPLETE`. ADR 0073 records the Phase 13 package
lifecycle and schema-extensibility ABI, and the final independent package QEMU
proof reaches `PYTHOS:CORE:PHASE_13_COMPLETE`.

## Phase 13.5 Slice 2 Bounded Session Runtime (2026-09-07)

Merge and hosted acceptance verified on 2026-09-09:

- [PR #24](https://github.com/craigCODA/pythos/pull/24) was normally merged on
  2026-09-08T02:00:16Z at `8c2d3a83cef5388dd091f0acc1676bebfe8bbc44`.
  Local `main`, `origin/main`, and the live remote `main` match that commit.
- [PR QEMU Acceptance run 34174272240](https://github.com/craigCODA/pythos/actions/runs/34174272240)
  passed at exact feature tip `5f14d2ae2fe0638be41f05dd03683a71283f7185`.
- [Post-merge QEMU Acceptance run 34178544696](https://github.com/craigCODA/pythos/actions/runs/34178544696)
  passed at the exact merge commit. Both runs completed `qemu-milestones`,
  `qemu-handoff`, and the aggregate `qemu-acceptance` gate.
- The merged-main local verification record reports formatting, 1,008 Rust
  workspace tests, and Python discovery 155/155 passing. These are retained
  merge-time results; no build or QEMU suite was rerun for this documentation
  refresh.

The authoritative checkout is `D:\PythOS-Workspace\repo\pythos`. The completed
feature worktree remains at `.worktrees/phase13-5-session-runtime` on
`agent/phase13-5-session-runtime`; its ignored `.superpowers/sdd/` ledger and
`target/session-runtime-probe/` logs are retained evidence, not active Slice 3
work. At that Slice 2 checkpoint, no Slice 3 implementation had started.

The original bounded lifecycle evidence source is
`6109425047de86cf60e4367313811fc284c43bad`. Reviewed returnable-fault
containment is commit `6dc1b4cfa47391472a7540375bd80fe7d7f8dd0c`; the
reviewed fault harness and milestone-only CI gate are commit
`2441c6d442378609fb43a52c4e537c4cac1df740`.

The opt-in `session-runtime-probe` launches one separately named retained
ring-3 runtime under one stable `ServiceId`, binds ADR 0090 input once, and
consumes two contiguous normalized events. The separately scoped session
command resource is `0x5059_5345_5343_4D44` with exact `READ | APPEND` rights.
It executes the unchanged
`session-manager.tig` twice with fresh invocation-local interpreter/host state
while neutral session-lifetime state advances exactly `0 -> 1 -> 2`. Its exact
command capability admits two independent immutable `CREATE_NOTE` fixtures;
those commands are not derived from physical input. Shared lifecycle policy
reinvokes only after a clean graph exit and requests recovery on every
failure or unknown exit.

The bounded result page and one expected ring-3 `int3` return are
acceptance-only. They do not establish production waiting, wakeup, or return
semantics.

Returnable user entry now uses a dedicated transient fault context. A CPL3
fault records its principal, vector, RIP, RSP, and CR2, clears the caller and
normal expected-breakpoint state, restores the kernel root, and returns a
typed contained-fault result. The session probe validates the exact principal
after restoration and requests recovery without reaching normal readiness;
all transient returnable state is cleared on exit.

Fresh acceptance passed locally on QEMU 11.0.50 and independently on JacesPC
QEMU 11.1.0. Each machine completed two fresh boots with exactly one
`QEMU_OUTCOME success` per boot, `SESSION_RUNTIME_PROBE_OK`, both runner trees
reaped, and both COM2 transcripts beginning
`PYTHOS:SESSION_RUNTIME:BOOT_STATE_0`. The disposable 16 MiB storage image was
unchanged before, between, and after the boots at SHA-256
`080ACF35A507AC9849CFCBA47DC2AD83E01B75663A516279C8B9D243B719643E`.
Local COM1 logs were each 1,573 bytes at
`BD1566B684490F12DEAB50960EA90C6364FB323053F526F0D902333DA77BDFEC`;
local COM2 logs were each 1,102 bytes at
`0D185C2E936796449852BE48CB5B0EC5C104F0C6FD88CF31201EC5ACE507C66A`.

The local QEMU 11.0.50 fault probe executed a synthetic `UD2` runtime and
recorded vector 6, principal `50595352544D0001`, RIP
`0000000000400000`, RSP `FFFFFFFF80084FF0`, and CR2 zero, followed by
`PYTHOS:CORE:SESSION_RUNTIME:RECOVERY_REQUESTED`. That RSP is the recorded
live value, not a fixed-address contract. The fault boot produced no normal
return, `PYTHOS:CORE:SESSION_RUNTIME:READY`, or COM2 session-runtime evidence,
emitted exactly one `QEMU_OUTCOME success`, reaped its process tree, retained
the same 16 MiB storage size/hash, and ended
`SESSION_RUNTIME_FAULT_PROBE_OK`.

JacesPC verified the exact `2441c6d` Git bundle at SHA-256
`6A8604E5EE66CF66165E11F26F9CB7CC899CFF97C9500612C6404AF72B022FFC`.
On QEMU 11.1.0 it independently reproduced the fault containment/recovery
proof and the unchanged standard two-boot proof, including success outcomes,
complete process-tree reaping, and the same unchanged storage size/hash.

Fresh gates passed: `cargo fmt --check`, `cargo test --workspace`, both strict
session-runtime Clippy profiles, 54 focused Python tests, full Python discovery
at 155/155, both oracle self-tests, the live Slice 1 bridge, normal fast boot,
and persistent storage.
Those hosted runs used QEMU 11.1.1 and OVMF `2024.02-2ubuntu0.9`.
The successful hosted runs at the feature and merge commits are linked above;
their acceptance remains emulator evidence only.

Canonical artifacts:

```text
target/session-runtime-probe/session-runtime-boot-1-com1.log
target/session-runtime-probe/session-runtime-boot-1-com2.log
target/session-runtime-probe/session-runtime-boot-2-com1.log
target/session-runtime-probe/session-runtime-boot-2-com2.log
target/session-runtime-probe/session-runtime-store.img
target/session-runtime-probe/session-runtime-fault.elf
target/session-runtime-probe/session-runtime-fault-com1.log
target/session-runtime-probe/session-runtime-fault-com2.log
target/session-runtime-probe/session-runtime-fault-store.img
```

Next, and only after a separate invocation, Slice 3 may bind ADR 0089's
`SessionControlInterpreter` and session-lifetime `ViewingState` to this
retained owner. Slice 2 does not implement Viewing, default boot, durable
session persistence, production wait/wakeup, USB/xHCI integration, or any new
physical Lenovo claim. No USB media was written.

Recent merged decisions and fixes:

- PR #9 merged PythTIG Phase 7 cutover/cross-target evidence to `main`.
  Normal boot admits the Pyth-native session-manager/default-service graph
  packages before readiness; the Rust object shell is retained through
  `legacy-shell` and recovery after a contained default-service fault.
- PR #10 fixed PythTIG CI artifact isolation. One-shot PythTIG harnesses now
  package an isolated no-default PythCore ELF instead of relying on Cargo's
  shared final binary path. This is build orchestration only, not a PythTIG ABI
  or marker-contract change.
- PR #11 recorded Phase 12 slice 1: ADR 0069 plus
  `docs/semantic-checkpoint-contract.md`.
- Phase 12 slice 2 implemented capability-scoped object locator resolution:
  `ObjectKind::NameBinding = 11`, `RelationshipKind::NameBinding`,
  `RelationshipKind::BindingTarget`, and `object-locator 0.1` denial
  identities are recorded in ADR 0070.
- ADR 0071 raised the loader's finite `PYTHCORE.ELF` read cap from 4 MiB to
  8 MiB after the Slice 2 debug kernel crossed the ADR 0021 bound; the exact
  full-buffer rejection remains in place.
- Phase 12 slice 3 implemented the path adversarial suite over the ADR 0070
  resolver ABI. ADR 0072 records explicit denial proofs for empty segments,
  stale bindings, missing segments, missing traversal authority, missing final
  authority, name collisions, link confusion, and global-root fallback
  assumptions.
- Phase 13 implemented local package format validation, install/restore,
  launch through explicit retained-service capability validation,
  disable/uninstall policy, real ring-3 PythTIG package launch,
  `PackageDefinedObject` creation through `SYSCALL_OBJECT_REQUEST`, schema
  reference retention, and the independently authored package lifecycle proof.
- Phase 11 physical-hardware smoke-test findings remain recorded through ADR
  0046 and `docs/phase-11-real-hardware-findings.md`.

ADR 0063 physical evidence terminal is implemented on `main` and QEMU-accepted
through `scripts\test-evidence-terminal.py`. Main also carries the 2026-08-08
physical evidence-terminal validation record for the disposable O2 Micro
`1217:8620` target: five readable terminal-page photos and one continuous boot
video report `count 00000139`, `drop 00000000`, and CRC `176F4C6E`. The
`count` field is hexadecimal, so `00000139` is 313 decimal markers. COM1/QEMU
acceptance remains the automated oracle.

The earlier Phase 11 targeted SDHCI/eMMC backend panel validation remains
target-specific evidence for the disposable O2 Micro `1217:8620` laptop. Two
operator-supplied physical boot artifacts reached the final Phase 10 backend
panel: the JPG is the first run and the MP4 is the second run.

This file is a session-continuity aid, not the source of truth. Trust the live
repository, the current branch, and QEMU serial output over this file if they
ever disagree.

## PythTIG CI Artifact Isolation Hotfix (2026-08-20)

After the Phase 7 merge, the hosted one-shot PythTIG runtime job reported a
QEMU panic before `PYTHOS:PYTHTIG:RUNTIME_TERMINATED`. The pasted CI serial log
showed normal-init markers through
`PYTHOS:CORE:NORMAL_INIT:BLOCK_DEVICE_READY` followed by `PYTHOS:PANIC`.

The local reproducer built default-feature `pythos-core`, then built the
no-default `pythtig-phase2-test` core, then packaged
`scripts/build-image.py --with-pythtig`. That polluted-artifact sequence booted
a normal/default core path and timed out without PythTIG runtime markers,
proving the class of failure: the one-shot PythTIG harnesses were relying on
Cargo's shared final binary path `target/x86_64-unknown-none/debug/pythcore`.

The fix is build orchestration only. PythTIG one-shot harnesses build
`pythos-core --no-default-features --features pythtig-phase2-test` into
`target/pythtig-phase2-core` and package that exact ELF via
`scripts/build-image.py --kernel`. This does not change the PythTIG package ABI,
runtime ABI, marker contract, or boot semantics.

Required regression evidence:

```powershell
python -m unittest tests.test_build_orchestration
cargo build -p pythos-core --target x86_64-unknown-none
python scripts/test-pyth-graph-runtime.py
```

PR #10 follow-up: the first hosted run after this fix proved the original
runtime-panic signature was gone because `scripts/test-pyth-graph-runtime.py`
completed with `PYTH_GRAPH_RUNTIME_TEST_OK` and emitted
`PYTHOS:PYTHTIG:RUNTIME_TERMINATED`. That same run later showed a separate
`scripts/test-pyth-graph-object-flow.py` status-1 observation after
`PYTHOS:PYTHTIG:OBJECT_CREATED`; do not classify that later object-flow signal
as the shared-core-artifact collision. If it recurs, investigate retained object
checkpoint persistence after a successful create marker.

The PythTIG one-shot control sector is a test harness selector, not a package
ABI surface. `PYTHOS:PYTHTIG:CONTROL_READ_FAILED` remains fatal because the
selected launch mode was not measured. `PYTHOS:PYTHTIG:CONTROL_CLEAR_FAILED`
is nonfatal after a valid selector has already been read; it records that the
best-effort stale-selector clear did not persist. A pre-substrate
`PYTHOS:CORE:NORMAL_INIT:OBJECT_SERVICE_RESTORE_FAILED` marker identifies the
other failure point between block-device readiness and PythTIG launch.

## Interface Model Correction (2026-08-05)

ADR 0066 supersedes the desktop-shell authority portions of ADRs 0018, 0023,
0024, 0049, and 0053. PythOS must not adopt applications, windows, launchers,
desktops, settings panels, widgets, or conventional file navigation as its
authoritative user model.

Existing Phase 5 marker names, object-kind codes, test-contract names, and
checkpoint/replay formats remain compatibility evidence only. Retain useful
input, rendering, font, composition, pointer, diagnostic, console, and
object-inspection substrate, but do not extend launcher, widget, window-shell,
desktop, or first-party application work unless a later owner-approved phase
explicitly authorizes it.

## PythTIG Owner Adoption Status (2026-08-20)

The former branch `docs/pythtig-phase0-from-physical-evidence` imported the
proposed Pyth Native Typed Instruction Graph program as docs-only Phase 0
adoption material on top of `agent/physical-evidence-terminal`. That proposal
material is now merged into `main` after the ADR 0063 evidence-terminal
implementation merge.

Owner review accepted ADR 0064 as the PythTIG architecture direction. ADR 0065
is accepted, and the tested PythTIG version 1 package ABI is frozen as of
2026-08-08. PythTIG Phase 1 through Phase 7 were owner-invoked in order and
merged to `main` through PR #9. The current PythTIG stop boundary is Phase 7 ->
later PythTIG phases.

Phase 7 acceptance means:

- Pyth source compiles through `pythc` into canonical ADR 0065 graph packages.
- The same verified graph semantics run through the bounded ring-3 interpreter
  and custom x86-64 backend.
- PythCore supplies typed capabilities and services but does not parse Pyth
  source, command text, semantic prompts, or agent policy.
- Task Steward can emit explainable proposals but cannot approve, create, or
  mutate authoritative task state without user-held authority.
- Normal boot launches Pyth graph services by default.
- The Rust object shell remains a maintenance/recovery fallback.
- Cross-target claims require unchanged package bytes, matching runtime digest,
  matching normalized semantic markers, and target-specific evidence.

Imported proposal artifacts live under:

```text
docs/pyth-tig/
docs/superpowers/specs/2026-08-03-pyth-typed-instruction-graph-design.md
docs/superpowers/plans/2026-08-03-pyth-typed-instruction-graph-master-plan.md
docs/superpowers/plans/2026-08-03-pyth-tig-phase-*.md
```

The PythTIG ADRs are renumbered against the live repository:

```text
ADR 0064: Pyth Native Typed Instruction Graph
ADR 0065: Pyth Graph Package ABI
```

This merge keeps the ADR 0063 evidence-terminal implementation baseline intact
and records the full reconciliation in
`docs/pyth-tig/PHASE-0-RECONCILIATION-REPORT.md`. Do not implement later
PythTIG phases, hardware expansion, networking, later package work, updates,
AI, or SMP by momentum; each still requires explicit owner invocation.

## SDHCI/eMMC PIO Backend (2026-08-01, branch `feature/sdhci-emmc-backend`)

ADR 0062 adds an opt-in polling single-block PIO SDHCI/eMMC backend behind the
existing `BlockDeviceInfo` surface. The backend keeps virtio and AHCI intact,
uses recursive PCI discovery, maps SDHCI BAR0 into an uncacheable
supervisor-only MMIO window before the kernel CR3 switch, initializes/selects
the eMMC card once per boot, derives capacity from EXT_CSD, and dispatches
single-sector CMD17/CMD24 requests through bounded polling loops.

Supported and verified:

- legacy virtio-blk in QEMU
- polling AHCI in QEMU
- polling single-block PIO SDHCI/eMMC in QEMU
- polling single-block PIO SDHCI/eMMC reaching the final Phase 10 backend
  panel across two cold-boot runs on the one disposable O2 Micro `1217:8620`
  laptop

Physical evidence status:

- the ADR 0062 two-cold-boot physical panel gate is recorded for this one
  disposable O2 Micro `1217:8620` target only

Recorded physical evidence:

- `D:\Downloads\20260801_171744.jpg` (first run, SHA-256
  `9886EDD5D79A1BE50A887C38EB3CB9A90896D619D7B341AB098FFEB48D904122`)
  shows:

```text
PythOS
sdhci emmc backend
phase10 ok
disk writes
capacity 000000000747C000
```

- `D:\Downloads\20260801_171753.mp4` (second run, SHA-256
  `DC178998ECFE6F3349A29930C083A61545817421963EB8D265DC96D0604C900E`)
  shows:

```text
PythOS
sdhci emmc backend
phase10 ok
disk writes
capacity 000000000747C000
```

- Screen-only frame:
  `docs/evidence/2026-08-01-physical-sdhci-emmc-backend-boot1.jpg`
- Screen-only frame from the second run:
  `docs/evidence/2026-08-01-physical-sdhci-emmc-backend-boot2.jpg`
- Milestone evidence page:
  `docs/milestones/2026-08-01-physical-emmc-phase10.md`

Not implemented:

- interrupts, DMA/ADMA, multi-block I/O, hotplug
- generic SD/SDHCI support
- partitions or filesystems
- PythOS-native boot/storage format
- interactive physical shell pending built-in input support

Backend-specific QEMU acceptance:

```powershell
python scripts\test-sdhci-emmc-block-device.py
python scripts\test-object-shell.py --backend sdhci-emmc
```

The storage test boots from ISO with `--no-virtio-blk --sdhci --emmc`, rejects
virtio/AHCI selection markers, requires `DEVICE_SELECTED_SDHCI_EMMC`, runs the
Phase 7-10 storage proofs twice against the same disposable eMMC image, checks
host image signatures, and captures the verify-only framebuffer panel marker
`PYTHOS:CORE:BLOCK:SDHCI_EMMC_FRAMEBUFFER_ACCEPTANCE_READY`.

The USB ESP for physical validation was refreshed on 2026-08-01 by replacing
only `EFI` and `PYTHOS` on Disk 2 Partition 2, label `PYTHOS_ESP`, preserving
`NvVars` and system metadata. Expected physical panel after a successful
verify boot:

```text
PythOS
sdhci emmc backend
phase10 ok
disk writes
capacity <hex>
```

Do not infer physical backend support from QEMU. The physical panel gate is now
recorded for the disposable O2 Micro `1217:8620` target only; do not generalize
it to other SDHCI/eMMC controllers or to interactive physical shell use.

## Physical Evidence Terminal (2026-08-02)

ADR 0063 adds an opt-in framebuffer evidence terminal for serial-less physical
capture. The UEFI loader allocates a page-aligned 64 KiB `PYLOG001` evidence
buffer, mirrors loader markers into it, passes it through explicit
`PythBootInfo` ABI 0.3 fields, and PythCore validates, maps, appends to, and
renders the same accepted marker transcript after the Phase 10 storage proof.
COM1 remains the automated oracle; the framebuffer terminal is a visual mirror
for evidence capture.

QEMU acceptance originally recorded at implementation commit `5e73e73`:

```powershell
python scripts\test-evidence-terminal.py
```

Post-merge validation from `main` on 2026-08-04 also passed with the same
command after resolving the `docs/HANDOVER.md` conflict.

Successful output included:

```text
PYTHOS:CORE:EVIDENCE_TERMINAL_READY
QEMU_OUTCOME success
EVIDENCE_TERMINAL_TEST_OK
```

The acceptance boot uses:

```text
pythos-boot: evidence-terminal
pythos-core: verify,sdhci-emmc-backend,evidence-terminal
QEMU storage: --no-virtio-blk --sdhci --emmc
success marker: PYTHOS:CORE:EVIDENCE_TERMINAL_READY
screendump: target\evidence-terminal.ppm
```

The harness requires the PPM screendump to match the evidence-terminal frame
palette and expected title/status/body row glyph structure, not merely to be
non-empty or palette-colored.

The committed physical gallery artifact shows:

```text
PythOS Evidence Terminal
page 01/05 count 00000139 drop 00000000 crc 176F4C6E
...
page 05/05 count 00000139 drop 00000000 crc 176F4C6E
PYTHOS:CORE:PHASE_10_COMPLETE
PYTHOS:CORE:BLOCK:SDHCI_EMMC_FRAMEBUFFER_ACCEPTANCE_READY
PYTHOS:CORE:FRAMEBUFFER_READY
PYTHOS:CORE:MILESTONE_1_COMPLETE
```

Committed screen frames:

- `docs/evidence/2026-08-02-evidence-terminal-page-1.jpg`
- `docs/evidence/2026-08-02-evidence-terminal-page-2.jpg`
- `docs/evidence/2026-08-02-evidence-terminal-page-3.jpg`
- `docs/evidence/2026-08-02-evidence-terminal-page-4.jpg`
- `docs/evidence/2026-08-02-evidence-terminal-page-5.jpg`

After the ADR 0063 merge, `main` contains the evidence-log sources,
`evidence-terminal` Cargo feature, and `scripts/test-evidence-terminal.py`
harness needed to regenerate the automated QEMU evidence-terminal acceptance
path. The five JPG frames are retained as committed physical artifact evidence,
not as a bit-for-bit output that the QEMU harness is expected to reproduce.

Implementation notes:

- `PYTHOS:CORE:EVIDENCE_TERMINAL_READY` is emitted only after the terminal
  renders and the snapshot reports `dropped == 0`.
- After `PYTHOS:CORE:EVIDENCE_TERMINAL_READY`, PythCore waits one bounded
  evidence-terminal capture dwell before `qemu_exit::success()` so QEMU can
  take the screendump while the final frame is still guest-visible.
- `PYTHOS:CORE:EVIDENCE_TERMINAL_DROPPED` is a failing path, not success.
- The evidence buffer is mapped at fixed high kernel virtual window
  `0xFFFF_C000_1003_0000`, writable/NX in the kernel root, and supervisor-only
  in user roots so serial hooks can append while user CR3 roots are active
  without colliding with low or user ELF virtual ranges.
- Page dwell and ready-marker capture dwell use PIT ticks with a bounded spin
  fallback documented as verified only for the O2 Micro `1217:8620` evidence
  path.

This is evidence for the captured milestone path, not a claim that every named
subsystem marker is production-complete, portable, interrupt-driven, or broadly
supported across hardware. COM1 remains the automated QEMU oracle, and the
physical evidence-terminal claim remains scoped to the disposable O2 Micro
`1217:8620` target.

## First Ring-3 Object Shell (Historical Branch Note)

ADR 0051/0052's first ring-3 object shell (`shell.elf`) was originally verified
on branch `object-shell`; that old branch-only status is historical. The
current `main` tree contains the normal object-shell path, retained object
service, COM2 transport, reboot-durable persistence checks, and guarded-stack
hardening. The detailed implementation record remains
`docs/superpowers/plans/2026-07-26-first-ring3-object-shell.md`. Verify this
surface with `python scripts\test-object-shell.py`,
`python scripts\test-normal-fast-boot.py`, `python scripts\test-boot.py
--slice milestone-1`, `python scripts\test-com2-shell-transport.py`, and
`python scripts\test-persistent-storage.py`. For the ADR 0054 AHCI backend
extension, also run `python scripts\test-ahci-block-device.py`.

## Interactive Object-Shell Launcher (2026-07-28, branch `object-shell`)

ADR 0066 later supersedes ADR 0053's launcher authority model. Treat this
section as historical and transitional input-gate evidence only; do not extend
it into a conventional launcher, desktop, application, or window model without
a new owner-approved phase.

ADR 0053 (see `docs/decisions/0053-interactive-object-shell-launcher.md`)
closes the interactive-input gate ADR 0047 deferred. Normal boot now: plays
the existing boot cinematic + AC97 audio, renders an "Enter Shell" tile with
a real mouse cursor, and blocks until a real (or QMP-injected) left click
lands on that tile before launching `shell.elf` — same shell, same
persistence, same everything already verified in Tasks 1-12, just with the
front door open. QEMU-only in scope for input: when ADR 0053 was accepted,
real hardware still could not run this branch because of a separate
block-storage gap. ADR 0054 later partially closed the storage side of that
gap for QEMU AHCI, but physical SATA hardware validation remains separate.

New: `core/src/ps2.rs` (real PS/2 keyboard/mouse controller driver — the
first code in this tree touching real input hardware), `core/src/
launcher_screen.rs` (kernel-mode click-to-launch poll loop, runs strictly
before the existing one-shot ring-3 entry), `fill_rect`/cursor-sprite
primitives in `core/src/framebuffer.rs`, `scripts/launcher_click.py` (shared
QMP-injection helper), `scripts/test-normal-boot-interactive.py` (proves the
real IRQ1/IRQ12 hardware path fires, not just synthetic decode bytes).

To watch and click it yourself:
```powershell
python scripts\build-image.py
python scripts\run-qemu.py --display gtk --audio-backend dsound --serial-log target\manual-full-boot.log --timeout 120 --expect-outcome timeout
```
Watch the cinematic play with audio, then move the mouse and click "Enter
Shell" — QEMU's GTK window captures host input when focused.

Verify with everything in the section above, plus
`python scripts\test-normal-boot-interactive.py`. `test-normal-fast-boot.py`,
`test-com2-shell-transport.py`, and `test-object-shell.py` all now inject a
real click via `scripts/launcher_click.py` before waiting for the shell to
come up (`test-object-shell.py`'s reboot test injects it twice — once per
boot). `test-boot.py` and `test-persistent-storage.py` are unaffected
(verify-feature builds compile `normal_boot` out entirely).

Out of scope, unchanged: real-hardware (USB HID) input and HDA-in-normal-boot
(AC97 is the committed baseline). Physical SATA validation, NVMe, filesystems,
and partition discovery remain later work.

## Polling AHCI Storage Backend (2026-07-28, branch `object-shell`)

ADR 0054 (see `docs/decisions/0054-polling-ahci-block-backend.md`) adds a
second block backend behind the existing sector API. Default QEMU boots still
select legacy `virtio-blk`; AHCI is selected only when virtio is absent.
PythCore now discovers an AHCI controller by PCI class/subclass/prog-if, maps
BAR5/ABAR into a fixed uncacheable kernel MMIO window before the VM switch, and
uses one polling command slot for single-sector ATA `READ DMA EXT` /
`WRITE DMA EXT` requests. The legacy `PYTHOS:CORE:BLOCK:DEVICE_SELECTED`
marker remains, with backend-specific `_VIRTIO` / `_AHCI` markers added.

Verify AHCI specifically with:

```powershell
python scripts\test-ahci-block-device.py
```

That test boots with `--no-virtio-blk --ahci`, uses a separate
`target\ahci-store.img`, asserts `PYTHOS:CORE:BLOCK:DEVICE_SELECTED_AHCI`,
runs the Phase 7-10 storage proofs to `PYTHOS:CORE:MILESTONE_1_COMPLETE`, then
boots the same image a second time to prove persisted object/general-storage
state is restored over AHCI. The runner support is in `scripts/run-qemu.py` via
`--ahci`, `--ahci-storage-image`, and `--no-virtio-blk`.

Still out of scope for that backend slice: NVMe, interrupt-driven storage,
MSI/MSI-X, Local APIC/IOAPIC, multi-bus PCI enumeration, filesystems, partition
discovery, hotplug, IOMMU/DMA isolation, later package-distribution/session
work, networking, updates, SMP, and AI.

## Real-Hardware Boot Status (2026-07-25)

PythOS has target-specific real UEFI boot evidence, not only QEMU evidence. The
recorded Phase 11 laptop run booted a USB image to the milestone-1 cinematic
wake screen (`PythOS [HISS] We Are Woken`) on that named target only. See ADR
0046 and `docs/superpowers/{specs,plans}/2026-07-24-real-hardware-usb-boot*`.

- The loader identity-maps the low 512 GiB (1 GiB huge pages) so machines that
  load the loader / boot structures above 4 GiB survive the `CR3` handoff.
- Early loader/core milestones paint the framebuffer solid colors; PythCore's
  first instruction is a format-independent white "liveness" paint. On a serial-
  less machine the last color shown localizes how far boot reached.
- Known-deferred: one desktop still stops at the loader's magenta pre-handoff
  color; the 512 GiB map is the leading fix but is unverified on that box. The
  recorded laptop evidence is the working target-specific real-hardware oracle
  for that branch note, not a generic hardware-support claim.
- Secure Boot must stay disabled (loader is unsigned). Diagnostic paints fire on
  every boot, including successful ones; gating them to failures is a follow-up.

## Intel HDA Audio (Historical Branch Note)

An Intel HDA (Azalia) audio backend was originally developed on branch
`hda-audio` and now has code present in the current tree alongside AC97 (ADR
0048, `docs/phase-11-real-hardware-findings.md`, plan
`docs/superpowers/plans/2026-07-25-intel-hda-audio.md`). PythCore can discover
the controller, map MMIO, reset it, enumerate the codec output path, and play
boot audio through an output stream in the QEMU HDA path. Default milestone-1
is unaffected because HDA init is skipped when no controller is present. AMD
ACP/I2S laptop-speaker support remains parked, and real-hardware HDA audio is
not claimed until a physical headphone-jack boot records evidence.

## Foundation regression commands

Run these from the repository root to reproduce the earlier foundation
checks. Use the [Kai checkpoint](#current-kai-checkpoint) and its workflow
for current acceptance scope.

```powershell
git status --short --branch
git log --oneline -8
git ls-remote origin refs/heads/main
cargo fmt --check
cargo test --workspace
py -3 -m unittest discover -s tests -p "test_*.py"
py -3 scripts/test-session-input-bridge-probe.py --self-test
py -3 scripts/test-session-runtime-probe.py --self-test
py -3 scripts/test-session-input-bridge-probe.py
py -3 scripts/test-session-runtime-probe.py --fault-test
py -3 scripts/test-session-runtime-probe.py
py -3 scripts/test-viewing-input-probe.py
py -3 scripts/test-normal-fast-boot.py
python scripts\test-boot.py --slice object-browser
python scripts\test-boot.py --slice save-and-restore-across-reboot
python scripts\test-boot.py --slice ring-3-execution
python scripts\test-boot.py --slice separate-address-spaces
python scripts\test-boot.py --slice syscall-entry
python scripts\test-boot.py --slice user-stacks
python scripts\test-boot.py --slice service-local-python-runtimes
python scripts\test-boot.py --slice guarded-shared-memory
python scripts\test-boot.py --slice process-termination
python scripts\test-boot.py --slice memory-quotas
python scripts\test-boot.py --slice cpu-quotas
python scripts\test-boot.py --slice crash-containment
python scripts\test-boot.py --slice capability-enforcement-at-boundary
python scripts\test-persistent-storage.py
python scripts\test-boot.py --slice graceful-audio-fallback --no-audio-device
python scripts\test-boot.py --slice milestone-1
python scripts\test-boot.py --slice milestone-1 --media iso
```

The successful boot harness output must include `QEMU_OUTCOME success`.
Timeout termination is not success evidence.

## Historical Phase 13.5 branch and stop point

Expected branch:

```text
main
```

Expected state:

```text
Milestone 1.5 complete
Phase 2 complete
Phase 3 complete
Phase 4 complete
Phase 5 complete
Phase 6 complete
Phase 7 complete
Phase 8 complete through capability-enforcement-at-boundary
Phase 9 complete through process-model-adversarial-suite
Phase 10 complete through storage-adversarial-suite
ADR 0063 evidence-terminal implementation and QEMU harness present on main
PythTIG Phase 1 format/verifier proof path complete
PythTIG Phase 2 ring-3 runtime proof path complete
PythTIG Phase 3 object/capability proof path complete
PythTIG Phase 4 host compiler proof path complete
PythTIG Phase 5 Task Steward proof path complete
PythTIG Phase 6 native backend proof path complete
PythTIG Phase 7 cutover/cross-target proof path merged to main
PR #10 PythTIG one-shot CI artifact isolation fix merged
Phase 11 physical-hardware smoke-test findings recorded
Phase 12 path-vs-graph-decision recorded through ADR 0069
Phase 12 path-resolution recorded through ADR 0070; loader bound through ADR 0071
Phase 12 loader read-bound extension recorded through ADR 0071
Phase 12 path-adversarial-suite recorded through ADR 0072
Phase 13 package lifecycle and schema extensibility recorded through ADR 0073
Phase 13 independent package lifecycle proof reaches PYTHOS:CORE:PHASE_13_COMPLETE
Phase 13.5 Slice 1 session-input bridge accepted in QEMU through ADR 0090
Phase 13.5 Slice 2 retained runtime and fault containment accepted through ADR 0091
PR #24 normally merged; exact merge has passed hosted QEMU acceptance
Owner-invoked units: Slices 3 and 4, retained Viewing and bounded presentation.
Current verification is in the linked implementation map. No default-boot,
production wait/wakeup, durable session, USB/xHCI integration, or new physical
acceptance is implied. Later phases also retain their own invocation gates.
```

ADR 0022 records the on-disk typed-object format. ADR 0023 records the
workspace-session object kind. ADR 0024 records the object-browser inspection
boundary. ADR 0025 records the Phase 7 checkpoint/recovery sector contract. ADR
0026 records the Phase 8 ring-3 execution proof. ADR 0027 records the Phase 8
separate address-space proof. ADR 0028 records the Phase 8 syscall ABI. ADR
0029 records the Phase 8 guarded user-stack layout. ADR 0030 records the Phase
8 service-local runtime-instance proof. ADR 0031 records the Phase 8 guarded
shared-memory proof. ADR 0032 records the Phase 8 process-termination proof.
ADR 0033 records the Phase 8 memory-quota proof. ADR 0034 records the Phase 8
CPU-quota proof. ADR 0035 records the Phase 8 crash-containment proof. ADR
0036 records the Phase 8 capability-boundary proof. Do not start networking,
AI, SMP, later package work, updates, or hardware-expansion work before their
roadmap gates.

## Phase 6 Summary

Phase 6 replaced the diagnostic-only boot identity with a native cinematic boot
sequence. The wake phrase is:

```text
PythOS [HISS] We Are Woken
```

Reopened and enriched by ADR 0047 (2026-07-25): the native cinematic now renders
a glowing "Black/Violet/Electric-Blue" serpent that forms in, shimmers, ignites
an energy orb at the awakening beat, and resolves into the "PythOS / We Are
Woken" title — a native port of the authored reference (the `.mp4`/HTML is a
visual reference only, never embedded). It is a compact ~3.5 s (wall-clock
bounded via `cinematic_boot::CINEMATIC_TICKS`) so the whole boot stays inside the
20 s milestone-1 budget. Renderer primitives live in `core/src/framebuffer.rs`
(gradient, additive glow dots, serpent path, shimmer, orb, glow text). Not yet
ported from the reference: the "PYTHOS" code-rain intro and the embedded PCM
soundtrack (audio is still AC97/QEMU-only and silent on the AMD laptop). Plan:
`docs/superpowers/plans/2026-07-25-native-cinematic-enhancement.md`.

The implementation deliberately stays bounded:

* Audio target is QEMU AC97 only.
* Audio device choice is recorded in ADR 0020.
* Loader debug ELF file-size growth is recorded in ADR 0021.
* Visual, PCM, and sync assets are embedded in PythCore because Phase 7
  persistent storage does not exist yet.
* The no-audio path must still complete the visual sequence and milestone boot.

## Completed Phase 6 Slices

```text
audio-device-selection
audio-driver
audio-buffers
pcm-playback
audio-mixing
boot-asset-storage
audio-visual-sync
graceful-audio-fallback
```

## Completed Phase 7 Slices

```text
block-device-driver
storage-service
append-only-journal
checksums-and-commit-markers
crash-recovery
typed-object-format
object-relationships
revision-history
workspace-objects
object-browser
save-and-restore-across-reboot
```

## Completed Phase 8 Slices

```text
ring-3-execution
separate-address-spaces
syscall-entry
user-stacks
service-local-python-runtimes
guarded-shared-memory
process-termination
memory-quotas
cpu-quotas
crash-containment
capability-enforcement-at-boundary
```

The first storage slice attaches a bounded raw QEMU storage image as a non-boot
legacy `virtio-blk` PCI device. The ESP is now attached explicitly as an
`ide-hd` boot device so OVMF does not try to boot the empty storage disk. PythCore
selects vendor `0x1AF4` device `0x1001`, validates the legacy I/O BAR, enables
I/O and bus-master command bits, reads capacity and queue metadata, and emits
the block-device markers. This slice does not implement raw sector I/O,
storage-service mediation, journaling, object records, or crash recovery.

The storage-service slice makes the selected block device opaque outside
`block_device` and authorizes storage intents through Phase 3 capability
handles. It proves a valid holder can authorize bounded storage access and that
wrong-holder or missing-rights attempts are denied before block access. It does
not implement raw sector I/O, append-only journaling, object records, or crash
recovery.

The append-only-journal slice requires a storage-service-authorized write
intent to append a monotonic journal record before any write completion can be
considered. It proves read requests are not journaled as writes and a full
journal rejects new records without overwriting old ones. It does not implement
checksums, commit markers, crash recovery, raw sector I/O, or object records.

The checksums-and-commit-markers slice adds a stable checksum over committed
journal record fields plus an explicit commit marker. It proves missing commit
markers and checksum mismatches are detected as invalid records instead of
silently accepted. It does not implement crash recovery, raw sector I/O, or
object records.

The crash-recovery slice replays only the committed journal prefix and rolls
back the first invalid tail plus everything after it. It proves an interrupted
write without a commit marker recovers to the last committed sequence and that
checksum mismatch tails are also rolled back. It does not implement typed
objects, raw sector I/O, or object browser work.

The typed-object-format slice records ADR 0022 and implements the fixed
little-endian object record with magic, format version, record length, stable
`ObjectId`, `ObjectKind` code, object schema version, and bounded versioned
field slots. It rejects invalid format inputs and preserves ADR 0018's identity
versus presentation split. It does not implement relationships, revision
history, workspace objects, object browser work, or sector persistence.

The object-relationships slice records typed, queryable relationships between
known typed object records. It covers `blocks`, `created-by`, and `depends-on`,
rejects unknown endpoints and duplicate edges, and proves lookup by source and
relationship kind. It does not implement revision history, workspace objects,
object browser work, or sector persistence.

The revision-history slice keeps prior versions when an object is updated and
records a monotonic timestamp plus writer service identity for each retained
revision. It proves the current object advances while revision 1 and revision 2
remain queryable with their original metadata. It does not implement workspace
objects, object browser work, or sector persistence.

The workspace-objects slice records ADR 0023 and implements the
`WorkspaceSession` object kind. It captures Phase 5 compatibility projection
object ids plus bounded presentation geometry in ADR 0022 fields, then proves
the session survives through the current revision-history substrate. It does
not implement object browser work, reboot persistence, or sector persistence.

The object-browser slice records ADR 0024 and implements a minimal Phase 5
compatibility inspection surface over the current object-store substrate. It
creates a typed object-browser projection, lists stored typed objects, inspects
a typed relationship target, and inspects retained revision counts. It does
not implement reboot persistence or sector persistence.

The save-and-restore-across-reboot slice records ADR 0025 and implements the
Phase 7 end-to-end persistence proof. PythCore writes the typed workspace
snapshot through virtio-blk sector I/O into a committed checkpoint sector,
restores the same object, relationship, revision count, and writer identity on
the next boot, and clears a deliberately torn tail sector after the harness
kills QEMU during the commit window. It does not implement a filesystem,
dynamic object database, Causal Lens UI, Patch, networking, or multi-user
access control.

The ring-3-execution slice records ADR 0026 and implements the first Phase 8
hardware-isolation proof. PythCore installs CPL3 GDT selectors, sets
`TSS.RSP0`, maps fixed user code and stack proof pages in the current address
space, enters ring 3 with `iretq`, accepts a user-originated breakpoint trap,
verifies the ring-3 `CS`/`SS` trap frame, returns to a saved kernel stack, and
emits `PYTHOS:CORE:RING3_EXECUTION_READY`. It does not implement separate
address spaces, syscall entry, user process stacks, service-local runtimes, or
hostile-code containment.

The separate-address-spaces slice records ADR 0027 and implements the first
distinct user CR3 proof. PythCore builds a second PML4 root before the first
kernel CR3 switch, validates it is distinct from the kernel root, validates the
fixed proof code and stack are user-accessible while kernel text and data remain
supervisor-only, switches to that root, reruns the CPL3 breakpoint proof,
restores the kernel root, and emits
`PYTHOS:CORE:SEPARATE_ADDRESS_SPACES_READY`. It does not implement syscall
entry, user process stacks, service-local runtimes, guarded shared memory,
process termination, quotas, crash containment, or hostile-code capability
enforcement.

The syscall-entry slice records ADR 0028 and implements the first defined
syscall ABI. PythCore configures `syscall`/`sysret` MSRs, enters the gate from
the fixed CPL3 proof while running under the distinct user CR3 root, switches to
a fixed kernel syscall stack, dispatches syscall number `0x5059_0001`, proves a
capability-gated Phase 3 IPC send, invokes the Phase 4 `system.log` surface with
`PythOS [HISS] We Are Woken`, returns through `sysretq`, and emits
`PYTHOS:CORE:SYSCALL_ENTRY_READY`. It does not implement user process stacks,
user pointer copy-in/copy-out, service-local runtimes, guarded shared memory,
process termination, quotas, crash containment, or hostile-code capability
enforcement.

The user-stacks slice records ADR 0029 and implements a fixed guarded
user-stack pool. PythCore reserves page-aligned stack slots with a
supervisor-only guard page below each usable non-executable user stack page,
maps only the usable pages into the distinct user CR3 root, validates both the
stack and guard permissions under that root, reruns the CPL3 proof on the
guarded stack pool, and emits `PYTHOS:CORE:USER_STACKS_READY`. It does not
implement dynamic user processes, user pointer copy-in/copy-out,
service-local runtimes, guarded shared memory, process termination, quotas,
crash containment, or hostile-code capability enforcement.

The service-local-python-runtimes slice records ADR 0030 and implements the
first service-local runtime-instance proof. PythCore boots two runtime
instances from the validated Phase 4 source through a shared service-identity
table, assigns distinct service identities, task ids, user CR3 roots, and local
runtime state slots, rejects cross-service state mutation, and emits
`PYTHOS:CORE:SERVICE_LOCAL_RUNTIMES_READY`. It does not implement guarded
shared memory, user pointer copy-in/copy-out, process termination, quotas,
crash containment, or hostile-code capability enforcement.

The guarded-shared-memory slice records ADR 0031 and revalidates Phase 3
shared-memory capability semantics under distinct Phase 8 user roots. PythCore
binds reader and writer service identities to different user CR3 roots, proves
a read-only shared-memory handle can still read the fixed region, denies a
cross-space write attempt through the wrong holder, verifies the region bytes
remain unchanged, and emits `PYTHOS:CORE:GUARDED_SHARED_MEMORY_READY`. It does
not implement user pointer copy-in/copy-out, process termination, quotas, crash
containment, or hostile-code capability enforcement.

The process-termination slice records ADR 0032 and proves a fixed user process
can be forcibly terminated without cooperation. PythCore tracks the process by
task id and user CR3 root, marks it terminated, proves it is no longer returned
as runnable, reclaims the terminated user address-space page-table frames,
verifies the physical allocator free-page count increases by the exact
reclaimed frame count, and emits
`PYTHOS:CORE:PROCESS_TERMINATION_READY`. It does not implement memory quotas,
CPU quotas, crash containment, or hostile-code capability enforcement.

The memory-quotas slice records ADR 0033 and proves kernel-owned memory
accounting keyed by service identity. PythCore grants an in-quota page charge,
denies an over-quota page charge, verifies the denied charge does not mutate
recorded usage, and emits `PYTHOS:CORE:MEMORY_QUOTAS_READY`. It does not
implement CPU quotas, crash containment, or hostile-code capability
enforcement.

The cpu-quotas slice records ADR 0034 and proves kernel-owned CPU accounting
keyed by service identity. PythCore records an in-quota tick charge, denies an
over-quota tick charge, verifies the denied charge does not mutate recorded
usage, and emits `PYTHOS:CORE:CPU_QUOTAS_READY`. It does not implement crash
containment or hostile-code capability enforcement.

The crash-containment slice records ADR 0035 and proves a fixed user-mode crash
is contained as a service failure. PythCore runs a CPL3 illegal-instruction
probe, diagnoses it through the exception path as a user fault, terminates only
the faulting service process, preserves a peer service process, and emits
`PYTHOS:CORE:CRASH_CONTAINMENT_READY`. It does not implement capability
forgery resistance at the syscall boundary.

The capability-enforcement-at-boundary slice records ADR 0036 and closes Phase
8. PythCore contains a fixed CPL3 bad-pointer page fault, validates legitimate
syscall-gated capability use before IPC mutation, denies a copied handle value
from the wrong service identity, denies hardware-resource repurposing, and
emits `PYTHOS:CORE:CAPABILITY_BOUNDARY_READY`. It does not implement a
general-purpose userspace ABI, copy-in/copy-out, networking, package
management, SMP, or hardware expansion.

## Phase 8 Marker Tail

The normal AC97-enabled milestone path includes this ordered tail after
`PYTHOS:CORE:PHASE_5_COMPLETE`:

```text
PYTHOS:CORE:AUDIO:DEVICE_SELECTED
PYTHOS:CORE:AUDIO_DEVICE_SELECTION_READY
PYTHOS:CORE:AUDIO:DRIVER
PYTHOS:CORE:AUDIO_DRIVER_READY
PYTHOS:CORE:AUDIO:BUFFER
PYTHOS:CORE:AUDIO_BUFFERS_READY
PYTHOS:CORE:AUDIO:PCM_PLAYBACK
PYTHOS:CORE:PCM_PLAYBACK_READY
PYTHOS:CORE:AUDIO:MIX:HISS
PYTHOS:CORE:AUDIO:MIX:SUB_BASS
PYTHOS:CORE:AUDIO:MIX:TREMOLO
PYTHOS:CORE:AUDIO_MIXING_READY
PYTHOS:CORE:BOOT_ASSET:VISUAL
PYTHOS:CORE:BOOT_ASSET:PCM
PYTHOS:CORE:BOOT_ASSET:SYNC
PYTHOS:CORE:BOOT_ASSETS_READY
PYTHOS:CORE:BOOT_VISUAL:FRAME
PYTHOS:CORE:BOOT_SYNC:AUDIO
PYTHOS:CORE:AUDIO_VISUAL_SYNC_READY
PYTHOS:CORE:AUDIO:FALLBACK_ARMED
PYTHOS:CORE:GRACEFUL_AUDIO_FALLBACK_READY
PYTHOS:CORE:PHASE_6_COMPLETE
PYTHOS:CORE:BLOCK:DEVICE_SELECTED
PYTHOS:CORE:BLOCK_DEVICE_READY
PYTHOS:CORE:STORAGE:ACCESS_GRANTED
PYTHOS:CORE:STORAGE:ACCESS_DENIED
PYTHOS:CORE:STORAGE_SERVICE_READY
PYTHOS:CORE:STORAGE:JOURNAL_APPEND
PYTHOS:CORE:APPEND_ONLY_JOURNAL_READY
PYTHOS:CORE:STORAGE:CHECKSUM_VALID
PYTHOS:CORE:STORAGE:COMMIT_MARKER
PYTHOS:CORE:CHECKSUM_COMMIT_MARKERS_READY
PYTHOS:CORE:STORAGE:RECOVERY_REPLAY
PYTHOS:CORE:STORAGE:RECOVERY_ROLLBACK
PYTHOS:CORE:CRASH_RECOVERY_READY
PYTHOS:CORE:OBJECT:STABLE_ID
PYTHOS:CORE:OBJECT:VERSIONED_FIELDS
PYTHOS:CORE:TYPED_OBJECT_FORMAT_READY
PYTHOS:CORE:OBJECT:RELATIONSHIP
PYTHOS:CORE:OBJECT:RELATIONSHIP_QUERY
PYTHOS:CORE:OBJECT_RELATIONSHIPS_READY
PYTHOS:CORE:OBJECT:REVISION_RETAINED
PYTHOS:CORE:OBJECT:REVISION_PROVENANCE
PYTHOS:CORE:REVISION_HISTORY_READY
PYTHOS:CORE:WORKSPACE:SESSION_OBJECT
PYTHOS:CORE:WORKSPACE:WINDOW_LAYOUT
PYTHOS:CORE:WORKSPACE_OBJECTS_READY
PYTHOS:CORE:OBJECT_BROWSER:LIST
PYTHOS:CORE:OBJECT_BROWSER:DETAIL
PYTHOS:CORE:OBJECT_BROWSER_READY
PYTHOS:CORE:OBJECT_STORE:PERSISTED
PYTHOS:CORE:OBJECT_STORE:RESTORED
PYTHOS:CORE:PHASE_7_COMPLETE
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:RING3_EXECUTION_READY
PYTHOS:CORE:ADDRESS_SPACE:CREATED
PYTHOS:CORE:ADDRESS_SPACE:ISOLATED
PYTHOS:CORE:ADDRESS_SPACE:SWITCHED
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:ADDRESS_SPACE:RESTORED
PYTHOS:CORE:SEPARATE_ADDRESS_SPACES_READY
PYTHOS:CORE:SYSCALL:MSRS_READY
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:SYSCALL:ENTER
PYTHOS:CORE:SYSCALL:CAPABILITY_CHECK
PYTHOS:CORE:SYSTEM:LOG
PYTHOS:CORE:SYSCALL:SYSTEM_LOG
PYTHOS:CORE:SYSCALL:RETURN
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:SYSCALL_ENTRY_READY
PYTHOS:CORE:USER_STACK:ALLOCATED
PYTHOS:CORE:USER_STACK:GUARD_PAGE
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:USER_STACKS_READY
PYTHOS:CORE:RUNTIME:LOCAL_INSTANCE
PYTHOS:CORE:RUNTIME:ADDRESS_SPACE
PYTHOS:CORE:RUNTIME:STATE_ISOLATED
PYTHOS:CORE:SERVICE_LOCAL_RUNTIMES_READY
PYTHOS:CORE:SHM:RING3_READ
PYTHOS:CORE:SHM:CROSS_SPACE_WRITE_DENIED
PYTHOS:CORE:GUARDED_SHARED_MEMORY_READY
PYTHOS:CORE:PROCESS:TERMINATED
PYTHOS:CORE:PROCESS:UNSCHEDULABLE
PYTHOS:CORE:PROCESS:ADDRESS_SPACE_RECLAIMED
PYTHOS:CORE:PROCESS_TERMINATION_READY
PYTHOS:CORE:QUOTA:MEMORY_GRANTED
PYTHOS:CORE:QUOTA:MEMORY_DENIED
PYTHOS:CORE:MEMORY_QUOTAS_READY
PYTHOS:CORE:QUOTA:CPU_TICK
PYTHOS:CORE:QUOTA:CPU_THROTTLED
PYTHOS:CORE:CPU_QUOTAS_READY
PYTHOS:CORE:CRASH:USER_FAULT
PYTHOS:CORE:CRASH:SERVICE_TERMINATED
PYTHOS:CORE:CRASH:PEER_ALIVE
PYTHOS:CORE:CRASH_CONTAINMENT_READY
PYTHOS:CORE:BOUNDARY:BAD_POINTER_CONTAINED
PYTHOS:CORE:BOUNDARY:CAPABILITY_ALLOWED
PYTHOS:CORE:BOUNDARY:FORGERY_DENIED
PYTHOS:CORE:BOUNDARY:HARDWARE_DENIED
PYTHOS:CORE:CAPABILITY_BOUNDARY_READY
PYTHOS:CORE:FRAMEBUFFER_READY
PYTHOS:CORE:MILESTONE_1_COMPLETE
```

The no-audio fallback path replaces the present-device markers with:

```text
PYTHOS:CORE:AUDIO:DEVICE_ABSENT
PYTHOS:CORE:AUDIO_DEVICE_SELECTION_READY
PYTHOS:CORE:AUDIO:DRIVER_SKIPPED
PYTHOS:CORE:AUDIO_DRIVER_READY
PYTHOS:CORE:AUDIO:BUFFER_SKIPPED
PYTHOS:CORE:AUDIO_BUFFERS_READY
PYTHOS:CORE:AUDIO:PCM_SKIPPED
PYTHOS:CORE:PCM_PLAYBACK_READY
PYTHOS:CORE:AUDIO:FALLBACK
PYTHOS:CORE:GRACEFUL_AUDIO_FALLBACK_READY
PYTHOS:CORE:PHASE_6_COMPLETE
PYTHOS:CORE:BLOCK:DEVICE_SELECTED
PYTHOS:CORE:BLOCK_DEVICE_READY
PYTHOS:CORE:STORAGE:ACCESS_GRANTED
PYTHOS:CORE:STORAGE:ACCESS_DENIED
PYTHOS:CORE:STORAGE_SERVICE_READY
PYTHOS:CORE:STORAGE:JOURNAL_APPEND
PYTHOS:CORE:APPEND_ONLY_JOURNAL_READY
PYTHOS:CORE:STORAGE:CHECKSUM_VALID
PYTHOS:CORE:STORAGE:COMMIT_MARKER
PYTHOS:CORE:CHECKSUM_COMMIT_MARKERS_READY
PYTHOS:CORE:STORAGE:RECOVERY_REPLAY
PYTHOS:CORE:STORAGE:RECOVERY_ROLLBACK
PYTHOS:CORE:CRASH_RECOVERY_READY
PYTHOS:CORE:OBJECT:STABLE_ID
PYTHOS:CORE:OBJECT:VERSIONED_FIELDS
PYTHOS:CORE:TYPED_OBJECT_FORMAT_READY
PYTHOS:CORE:OBJECT:RELATIONSHIP
PYTHOS:CORE:OBJECT:RELATIONSHIP_QUERY
PYTHOS:CORE:OBJECT_RELATIONSHIPS_READY
PYTHOS:CORE:OBJECT:REVISION_RETAINED
PYTHOS:CORE:OBJECT:REVISION_PROVENANCE
PYTHOS:CORE:REVISION_HISTORY_READY
PYTHOS:CORE:WORKSPACE:SESSION_OBJECT
PYTHOS:CORE:WORKSPACE:WINDOW_LAYOUT
PYTHOS:CORE:WORKSPACE_OBJECTS_READY
PYTHOS:CORE:OBJECT_BROWSER:LIST
PYTHOS:CORE:OBJECT_BROWSER:DETAIL
PYTHOS:CORE:OBJECT_BROWSER_READY
PYTHOS:CORE:OBJECT_STORE:PERSISTED
PYTHOS:CORE:OBJECT_STORE:RESTORED
PYTHOS:CORE:PHASE_7_COMPLETE
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:RING3_EXECUTION_READY
PYTHOS:CORE:ADDRESS_SPACE:CREATED
PYTHOS:CORE:ADDRESS_SPACE:ISOLATED
PYTHOS:CORE:ADDRESS_SPACE:SWITCHED
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:ADDRESS_SPACE:RESTORED
PYTHOS:CORE:SEPARATE_ADDRESS_SPACES_READY
PYTHOS:CORE:SYSCALL:MSRS_READY
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:SYSCALL:ENTER
PYTHOS:CORE:SYSCALL:CAPABILITY_CHECK
PYTHOS:CORE:SYSTEM:LOG
PYTHOS:CORE:SYSCALL:SYSTEM_LOG
PYTHOS:CORE:SYSCALL:RETURN
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:SYSCALL_ENTRY_READY
PYTHOS:CORE:USER_STACK:ALLOCATED
PYTHOS:CORE:USER_STACK:GUARD_PAGE
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:USER_STACKS_READY
PYTHOS:CORE:RUNTIME:LOCAL_INSTANCE
PYTHOS:CORE:RUNTIME:ADDRESS_SPACE
PYTHOS:CORE:RUNTIME:STATE_ISOLATED
PYTHOS:CORE:SERVICE_LOCAL_RUNTIMES_READY
PYTHOS:CORE:SHM:RING3_READ
PYTHOS:CORE:SHM:CROSS_SPACE_WRITE_DENIED
PYTHOS:CORE:GUARDED_SHARED_MEMORY_READY
PYTHOS:CORE:PROCESS:TERMINATED
PYTHOS:CORE:PROCESS:UNSCHEDULABLE
PYTHOS:CORE:PROCESS:ADDRESS_SPACE_RECLAIMED
PYTHOS:CORE:PROCESS_TERMINATION_READY
PYTHOS:CORE:QUOTA:MEMORY_GRANTED
PYTHOS:CORE:QUOTA:MEMORY_DENIED
PYTHOS:CORE:MEMORY_QUOTAS_READY
PYTHOS:CORE:QUOTA:CPU_TICK
PYTHOS:CORE:QUOTA:CPU_THROTTLED
PYTHOS:CORE:CPU_QUOTAS_READY
PYTHOS:CORE:CRASH:USER_FAULT
PYTHOS:CORE:CRASH:SERVICE_TERMINATED
PYTHOS:CORE:CRASH:PEER_ALIVE
PYTHOS:CORE:CRASH_CONTAINMENT_READY
PYTHOS:CORE:BOUNDARY:BAD_POINTER_CONTAINED
PYTHOS:CORE:BOUNDARY:CAPABILITY_ALLOWED
PYTHOS:CORE:BOUNDARY:FORGERY_DENIED
PYTHOS:CORE:BOUNDARY:HARDWARE_DENIED
PYTHOS:CORE:CAPABILITY_BOUNDARY_READY
PYTHOS:CORE:FRAMEBUFFER_READY
PYTHOS:CORE:MILESTONE_1_COMPLETE
```

## Important Files

Phase 6, Phase 7, and Phase 8 code:

```text
core/src/architecture/x86_64/gdt.rs
core/src/architecture/x86_64/idt.rs
core/src/architecture/x86_64/tss.rs
core/src/audio.rs
core/src/block_device.rs
core/src/boot_assets.rs
core/src/cinematic_boot.rs
core/src/framebuffer.rs
core/src/font.rs
core/src/main.rs
core/src/object_browser.rs
core/src/persistent_objects.rs
core/src/object_relationships.rs
core/src/revision_history.rs
core/src/service_runtimes.rs
core/src/shell_objects.rs
core/src/storage_journal.rs
core/src/storage_service.rs
core/src/syscall.rs
core/src/typed_object_format.rs
core/src/user_mode.rs
core/src/user_stacks.rs
core/src/workspace_objects.rs
```

Test and harness code:

```text
.github/workflows/qemu-acceptance.yml
scripts/run-qemu.py
scripts/test-ahci-block-device.py
scripts/test-boot.py
scripts/test-persistent-storage.py
tests/boot_core_handoff.py
tests/test_boot_marker_contract.py
tests/test_ci_workflow.py
tests/test_persistent_object_storage.py
tests/test_qemu_exit.py
```

Docs and ADRs:

```text
AGENTS.md
docs/ROADMAP.md
docs/PythOS-SAS-001.md
docs/PythOS-TDD-001.md
docs/decisions/0020-phase-6-ac97-audio-target.md
docs/decisions/0021-loader-kernel-file-bound.md
docs/decisions/0022-on-disk-typed-object-format.md
docs/decisions/0023-workspace-session-object-kind.md
docs/decisions/0024-object-browser-inspection-app.md
docs/decisions/0025-phase-7-object-store-checkpoint-recovery.md
docs/decisions/0026-phase-8-ring3-execution.md
docs/decisions/0027-phase-8-separate-address-spaces.md
docs/decisions/0028-phase-8-syscall-abi.md
docs/decisions/0029-phase-8-user-stacks.md
docs/decisions/0030-phase-8-service-local-runtimes.md
docs/decisions/0031-phase-8-guarded-shared-memory.md
docs/decisions/0032-phase-8-process-termination.md
docs/decisions/0033-phase-8-memory-quotas.md
docs/decisions/0034-phase-8-cpu-quotas.md
docs/decisions/0035-phase-8-crash-containment.md
docs/decisions/0036-phase-8-capability-boundary.md
docs/decisions/0051-first-ring3-object-shell.md
docs/decisions/0052-object-shell-service-abi.md
docs/decisions/0053-interactive-object-shell-launcher.md
docs/decisions/0054-polling-ahci-block-backend.md
```

Boot artifacts:

```text
target\esp
target\pythos.iso
target\boot-serial.log
target\pythos-store.img
```

The ISO path is:

```text
C:\Users\NeverAMoment\pythos\target\pythos.iso
```

## Historical Phase 13.5 implementation limits

The Phase 13.5 checkpoint recorded these limits:

```text
filesystem
general-purpose file allocation
user-configurable boot themes
physical audio hardware support beyond QEMU AC97
networking
AI inside the trusted core
SMP
remote package registry, dependency solving, or package updates
production session runtime with accepted wait/wakeup and default-boot integration
durable session state restored after reboot
production USB/xHCI-to-session input integration
WakeContext, First Waking, or Kai
Open Surface
Patch
```

Phase 8's isolation proofs were extended by Phase 9's dynamic ELF process
model, versioned syscall ABI, copy-in/copy-out validation, capability grants,
and fault-isolation adversarial suite. Phase 10 adds dynamic object allocation
and recovery, Phase 13 adds local package lifecycle, and Phase 13.5 Slices 1
and 2 add bounded input delivery and a retained runtime with fault containment.
ADRs 0089/0092 now add session-owned Viewing across that retained lifetime and
bounded synchronous snapshot presentation in the opt-in QEMU profile.
These accepted surfaces do not establish unrestricted hostile-code security,
a production persistent Session Manager, or generic physical hardware support.

## Prior phase boundaries

Phase 10 is complete, and Phase 11 physical-hardware smoke-test findings are
recorded through ADR 0046 and `docs/phase-11-real-hardware-findings.md`. The
Phase 12 `path-vs-graph-decision` slice is recorded through ADR 0069 and
`docs/semantic-checkpoint-contract.md`. The Phase 12 `path-resolution` slice is
recorded through ADR 0070 and `PYTHOS:CORE:OBJECT_LOCATOR_RESOLUTION_READY`.
ADR 0071 records the finite loader read-bound increase required by the Slice 2
debug acceptance image. The Phase 12 `path-adversarial-suite` slice is recorded
through ADR 0072 and `PYTHOS:CORE:PHASE_12_COMPLETE`. Phase 13 package
lifecycle and package-defined schema extensibility are recorded through
ADR 0073 and `PYTHOS:CORE:PHASE_13_COMPLETE`.
The accepted Phase 14 stopping point remains the bounded secure-transport
proof recorded under ADR 0104. It does not establish production TLS, update
authenticity, physical networking, or a generalized socket/TLS service. The
accepted Phase 15 opening boundary now includes the read-only PCI
network-identity, BAR-layout, register-reachability, bounded MSE, and
capability-metadata observations under ADRs 0105-0109. The
Lenovo evidence is target-specific configuration metadata; it does not
establish physical networking, Lenovo Wi-Fi, controller operation beyond the
bounded observation, or later hardware support. Subsequent Phase 15 expansion
remains separately authorized.
The current PythTIG stop
boundary is Phase 7 -> later PythTIG phases.
`docs/ROADMAP.md`, `docs/ROADMAP-LATER-PHASES.md`, and
`docs/pyth-tig/ACCEPTANCE.md` describe the corresponding gates.

Before starting later-phase work, re-read:

```text
AGENTS.md
docs/PythOS-SAS-001.md
docs/PythOS-TDD-001.md
docs/ROADMAP.md
```

The Phase 13.5 implementation binds ADR 0089's `SessionControlInterpreter`
and session-lifetime `ViewingState` to the ADR 0091 retained owner. Preserve
one-way, idempotent `Space Space Backspace Backspace` activation, exclusive
Traversal/FocusMark motion routing, non-durable state, and presentation that
only renders a supplied snapshot. Prove the integrated behavior and regressions
under QEMU before accepting Slices 3 and 4; see the implementation map above.

This boundary does not authorize default normal-boot cutover, production
wait/wakeup, durable sessions, USB/xHCI integration, physical Lenovo acceptance,
WakeContext/Waking, Kai, updates, AI, SMP, hardware expansion, or later PythTIG
work. Keep implementation details in the invoked slice's existing map and
tests; add an ADR only for a new architectural decision.
