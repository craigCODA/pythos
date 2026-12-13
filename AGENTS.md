# PythOS Agent Instructions

Start with the [current Kai checkpoint](docs/HANDOVER.md#current-kai-checkpoint)
and the [roadmap](docs/ROADMAP.md#current-kai-workstream). Apply the owner
direction in [ADR 0121](docs/decisions/0121-kai-native-interaction.md).

In the permanent PythOS workspace, also read its `CURRENT-STATE.md` and
workspace instructions. Update that checkpoint and the active evidence
ledger when the decision, verified status, or stopping point changes.

Read `docs/PythOS-SAS-001.md` and `docs/PythOS-TDD-001.md` before editing.

Implement only the active milestone.

At a phase boundary, halt and report after the final slice passes. Do not begin
the next phase's first slice without explicit re-invocation.

Do not invent or silently change an ABI.

Do not add future features to the active milestone.

Every unsafe block requires a documented invariant.

Every milestone requires an automated QEMU acceptance test.

Serial output is the test oracle for early boot.

A successful compile is not a successful boot.

A screenshot is not sufficient evidence.

Record architecture changes as ADRs.

Do not claim full security where only logical isolation exists.

AI remains outside the trusted core.

## Interface Model Guardrails

ADR 0121 records the owner's binding anti-desktop direction for Kai.
Reject POSIX or Unix derivation in the interaction, runtime, authority,
or relational model. Begin with native task and object identities,
versioned relationships, and capability-scoped effects. Stop and
reassess any slice that requires inherited OS semantics, including when
those semantics are renamed or presented through a graph.

ADR 0066 supersedes the desktop-shell authority portions of ADRs 0018, 0023,
0024, 0049, and 0053.

PythOS must not adopt applications, windows, launchers, desktops, settings
panels, widgets, or conventional file navigation as its authoritative user
model.

Rendering primitives may visually resemble familiar controls, but they must
project typed objects, task state, semantic relationships, executable tool
objects, and capability-permitted actions.

Semantic relevance never grants authority. Visible controls never bypass the
object service or capability system.

No further launcher, widget, window-shell, desktop, or first-party application
development is authorized until the owner explicitly accepts a post-ADR-0066
implementation phase. Existing Phase 5 marker names and object-kind codes are
compatibility evidence, not authorization to extend the superseded model.

## PythTIG / Convergent Architecture Guardrails

ADR 0064 is accepted as the PythTIG architecture direction. ADR 0065 is
accepted, and the tested PythTIG version 1 record layouts, numeric IDs, opcode
set, limits, version behavior, canonicalization, checksum behavior, and
verifier error identities are frozen. An incompatible change requires a new
accepted ADR and a new major package version.

PythTIG Phase 1 through Phase 7 have been owner-invoked and merged to `main`.
That does not authorize later PythTIG work by momentum. Do not extend the
PythTIG verifier, runtime, compiler, Task Steward, native backend,
marker-contract scripts, CI behavior, session cutover, or production boot
behavior beyond the accepted Phase 7 contracts until the owner explicitly
invokes the corresponding next phase.

- PythCore may accept typed graph packages and typed syscalls only; it must not
  parse Pyth source, human command text, semantic prompts, or agent policy.
- Graph programs must not contain raw pointers, direct hardware instructions,
  or fabricated capability values.
- Semantic relevance must never grant authority.
- Invalid packages must fail before ring-3 entry.
- The existing Rust object shell and proof runtime remain fallback paths until
  a future cutover gate passes with fresh evidence.
- Hardware-specific behavior stays behind PythCore typed service contracts and
  must not alter PythTIG package bytes or graph semantics.

ADR 0051/0052 additionally authorize creating `user/shell` and `user/probes`
for the first ring-3 object/capability shell slice only. This does not
authorize general ring-3 applications, package management, networking, AI, or
universal-device work.

## Active Milestone

The current Kai checkpoint is the bounded
[NVMe vault boot and recovery proof](docs/decisions/0120-kai-vault-boot-root.md).
Native world editing and PythTIG presentation have their own QEMU proofs.
ADR 0121 governs the next interaction design. The proposed authored-object
action still requires explicit invocation and its own acceptance contract.

The owner invoked the [native terminal proof](docs/decisions/0122-native-terminal-usb-proof.md).
Its PythCore USB keyboard and protected request task passed QEMU acceptance.
The hardware ISO is built for the ADR 0117 target. A physical boot and
visible replies are the remaining acceptance check.

### Historical hardware observation baseline

Phase 15 established bounded network-hardware observation through ADR 0109.
The opening read-only PCI network-identity slice is merged through
PR #30 at `b89b406bbcab3bd2a48e0ef27935dc3656ad71d2`, with target-specific
Lenovo `81VS` evidence recorded in
`docs/evidence/2026-09-24-phase-15-lenovo-network-identity.md`.

The Phase 15 continuation includes the accepted read-only BAR-layout
observation under ADR 0106, the fixed-register
reachability probe under ADR 0107, and the bounded PCI Memory Space Enable
experiment under ADR 0108. The register slice may map one validated 4 KiB
window with cache-disabled, NX pages. The enable experiment may temporarily
set only PCI Memory Space Enable, perform the approved one-register read, and
restore the original command word. It never sets bus mastering, resets,
uses firmware, enables interrupts, allocates DMA, configures queues, moves
packets, or claims Ethernet/Wi-Fi operation.

The Lenovo evidence records the accepted safe-skip and corrected
enable/read/restore results. Preserve the PythOS architectural names
`VirtioTransport`, transport adapter, and `NetworkPort`; these slices do not
alter the Phase 14 ABI or PythTIG. Any later controller operation or network
behavior requires a separate owner-invoked ADR.

The following is a completed historical Slice 3-4 checkpoint, not the active
invocation:

The owner invoked Phase 13.5 Slices 3 and 4 together on 2026-09-09. This branch
binds ADR 0089 session controls and Viewing state to the retained owner and
delivers read-only snapshots through ADR 0092's bounded presentation bridge.
The single implementation map is
`docs/superpowers/plans/2026-09-09-phase13-5-slices3-4.md`; consult its verification
state before claiming completion. Preserve the merged ADR 0090/0091 profiles.
That invocation stopped before Slice 5; Slice 5 and the Phase 15 opening
identity slice have since been completed. This historical checkpoint does not
expand durable-state or physical-input authority.

Milestone 1.5 and Phases 2 through 10 are complete through
`PYTHOS:CORE:PHASE_10_COMPLETE`. Phase 11 physical-hardware smoke-test findings
are recorded through ADR 0046 and `docs/phase-11-real-hardware-findings.md`.
Phase 12 `path-vs-graph-decision` is recorded through ADR 0069 and
`docs/semantic-checkpoint-contract.md`. Phase 12 `path-resolution` is recorded
through ADR 0070 and `PYTHOS:CORE:OBJECT_LOCATOR_RESOLUTION_READY`; ADR 0071
records the finite loader read-bound increase required for the Slice 2 debug
acceptance image. Phase 12 `path-adversarial-suite` is recorded through ADR
0072 and `PYTHOS:CORE:PHASE_12_COMPLETE`. Phase 13 package lifecycle and schema
extensibility are recorded through ADR 0073 and
`PYTHOS:CORE:PHASE_13_COMPLETE`. Further implementation requires an
explicitly invoked slice. Treat the older
`milestone/phase8-real-hardware-isolation` and
`milestone/phase11-real-hardware-boot` branch names as historical context, not
the current branch target.

Verified vertical slices currently include:

```text
OVMF
-> BOOTX64.EFI
-> COM1 initialized
-> PYTHOS:LOADER:ENTER
-> PYTHOS:LOADER:GOP_READY
-> PYTHOS:LOADER:KERNEL_LOADED
-> PYTHOS:LOADER:MEMORY_MAP_READY
-> PYTHOS:LOADER:EXIT_BOOT_SERVICES_OK
-> PYTHOS:CORE:ENTER
-> PYTHOS:CORE:BOOTINFO_VALID
-> PYTHOS:CORE:MEMORY_READY
-> PYTHOS:CORE:GDT_READY
-> PYTHOS:CORE:IDT_READY
-> PYTHOS:CORE:EXCEPTIONS_DIAGNOSTIC_READY
-> PYTHOS:CORE:EXCEPTION_ENTRY_HARDENED
-> PYTHOS:CORE:INTERRUPTS_READY
-> PYTHOS:CORE:VM_READY
-> PYTHOS:CORE:EXPECTED_PAGE_FAULT
-> PYTHOS:CORE:IDENTITY_MAP_REMOVED
-> PYTHOS:CORE:BOOTINFO_COMPLETE
-> PYTHOS:CORE:TIMER_READY
-> PYTHOS:CORE:CLOCK_READY
-> PYTHOS:CORE:TASKS_READY
-> PYTHOS:CORE:EXPECTED_PAGE_FAULT
-> PYTHOS:CORE:KERNEL_STACKS_READY
-> PYTHOS:CORE:CONTEXT_SWITCH:TASK_A
-> PYTHOS:CORE:CONTEXT_SWITCH:TASK_B
-> PYTHOS:CORE:CONTEXT_SWITCH:TASK_A
-> PYTHOS:CORE:CONTEXT_SWITCH:TASK_B
-> PYTHOS:CORE:CONTEXT_SWITCH_READY
-> PYTHOS:CORE:SCHEDULER:TASK_A
-> PYTHOS:CORE:SCHEDULER:TASK_B
-> PYTHOS:CORE:SCHEDULER:TASK_A
-> PYTHOS:CORE:SCHEDULER:TASK_B
-> PYTHOS:CORE:SCHEDULER_READY
-> PYTHOS:CORE:IDLE_TASK
-> PYTHOS:CORE:IDLE_TASK_READY
-> PYTHOS:CORE:PREEMPT:TASK_A
-> PYTHOS:CORE:PREEMPT:TASK_B
-> PYTHOS:CORE:PREEMPT:TASK_A
-> PYTHOS:CORE:PREEMPT:TASK_B
-> PYTHOS:CORE:PREEMPT_READY
-> PYTHOS:CORE:TASK_TERMINATED
-> PYTHOS:CORE:TASK_TERMINATION_READY
-> PYTHOS:CORE:SCHEDTEST:TASK_A
-> PYTHOS:CORE:SCHEDTEST:TASK_B
-> PYTHOS:CORE:SCHEDTEST:TASK_C
-> PYTHOS:CORE:SCHEDTEST:TASK_A
-> PYTHOS:CORE:SCHEDTEST:TASK_B
-> PYTHOS:CORE:SCHEDTEST:TASK_C
-> PYTHOS:CORE:SCHEDULER_TESTS_READY
-> PYTHOS:CORE:SERVICE_IDENTITY_READY
-> PYTHOS:CORE:IPC:SEND
-> PYTHOS:CORE:IPC:RECV
-> PYTHOS:CORE:IPC_CHANNELS_READY
-> PYTHOS:CORE:IPC:QUEUE_FULL
-> PYTHOS:CORE:BOUNDED_QUEUES_READY
-> PYTHOS:CORE:IPC:REQUEST
-> PYTHOS:CORE:IPC:REPLY
-> PYTHOS:CORE:IPC:REPLY_TIMEOUT
-> PYTHOS:CORE:REQUEST_REPLY_READY
-> PYTHOS:CORE:CAPABILITY:GRANT
-> PYTHOS:CORE:CAPABILITY:USE
-> PYTHOS:CORE:CAPABILITY_HANDLES_READY
-> PYTHOS:CORE:SHM:READ_ONLY
-> PYTHOS:CORE:SHM:WRITE_DENIED
-> PYTHOS:CORE:SHARED_MEMORY_HANDLES_READY
-> PYTHOS:CORE:PERMISSION:IPC_ALLOWED
-> PYTHOS:CORE:PERMISSION:IPC_DENIED
-> PYTHOS:CORE:PERMISSION_VALIDATION_READY
-> PYTHOS:CORE:CAPABILITY:REVOKE
-> PYTHOS:CORE:CAPABILITY:STALE_DENIED
-> PYTHOS:CORE:REVOCATION_READY
-> PYTHOS:CORE:CAPABILITY:KNOWN_TARGET_DENIED
-> PYTHOS:CORE:NEGATIVE_AUTHORIZATION_READY
-> PYTHOS:CORE:AUDIT:GRANT
-> PYTHOS:CORE:AUDIT:USE
-> PYTHOS:CORE:AUDIT:DENIAL
-> PYTHOS:CORE:AUDIT:REVOCATION
-> PYTHOS:CORE:AUDIT_LOGGING_READY
-> PYTHOS:CORE:PHASE_3_COMPLETE
-> PYTHOS:CORE:RUNTIME_SELECTED
-> PYTHOS:CORE:INIT_PAK_LOADED
-> PYTHOS:CORE:INTERPRETER_BOOTED
-> PYTHOS:CORE:SYSTEM:LOG
-> PYTHOS:CORE:SYSTEM_API_READY
-> PYTHOS:CORE:VALUE_VALIDATION_READY
-> PYTHOS:CORE:SERVICE:READY
-> PYTHOS:CORE:SERVICE_MANAGER_READY
-> PYTHOS:CORE:SERVICE:EXCEPTION
-> PYTHOS:CORE:SERVICE_EXCEPTION_CONTAINED
-> PYTHOS:CORE:SERVICE:RESTART
-> PYTHOS:CORE:SERVICE_RESTART_READY
-> PYTHOS:CORE:SERVICE:EVENT
-> PYTHOS:CORE:ASYNC_EVENTS_READY
-> PYTHOS:CORE:INPUT:KEYBOARD
-> PYTHOS:CORE:INPUT:MOUSE
-> PYTHOS:CORE:INPUT_DRIVERS_READY
-> PYTHOS:CORE:INPUT:EVENT
-> PYTHOS:CORE:INPUT_EVENT_SERVICE_READY
-> PYTHOS:CORE:RENDER:RECT
-> PYTHOS:CORE:SOFTWARE_RENDERER_READY
-> PYTHOS:CORE:FONT:PSF_LOADED
-> PYTHOS:CORE:FONT_SYSTEM_READY
-> PYTHOS:CORE:COMPOSITOR:SURFACE
-> PYTHOS:CORE:COMPOSITOR:CLIP
-> PYTHOS:CORE:COMPOSITOR_READY
-> PYTHOS:CORE:POINTER_CURSOR_READY
-> PYTHOS:CORE:WINDOW_FOCUS_READY
-> PYTHOS:CORE:MOVABLE_WINDOWS_READY
-> PYTHOS:CORE:WIDGET:BUTTON
-> PYTHOS:CORE:WIDGET:TEXT_FIELD
-> PYTHOS:CORE:WIDGETS_READY
-> PYTHOS:CORE:APP:LAUNCHER
-> PYTHOS:CORE:APP:SERVICE_MONITOR
-> PYTHOS:CORE:APP:PYTHON_CONSOLE
-> PYTHOS:CORE:APP:SETTINGS_PANEL
-> PYTHOS:CORE:PHASE_5_COMPLETE
-> PYTHOS:CORE:AUDIO:DEVICE_SELECTED
-> PYTHOS:CORE:AUDIO_DEVICE_SELECTION_READY
-> PYTHOS:CORE:AUDIO:DRIVER
-> PYTHOS:CORE:AUDIO_DRIVER_READY
-> PYTHOS:CORE:AUDIO:BUFFER
-> PYTHOS:CORE:AUDIO_BUFFERS_READY
-> PYTHOS:CORE:AUDIO:PCM_PLAYBACK
-> PYTHOS:CORE:PCM_PLAYBACK_READY
-> PYTHOS:CORE:AUDIO:MIX:HISS
-> PYTHOS:CORE:AUDIO:MIX:SUB_BASS
-> PYTHOS:CORE:AUDIO:MIX:TREMOLO
-> PYTHOS:CORE:AUDIO_MIXING_READY
-> PYTHOS:CORE:BOOT_ASSET:VISUAL
-> PYTHOS:CORE:BOOT_ASSET:PCM
-> PYTHOS:CORE:BOOT_ASSET:SYNC
-> PYTHOS:CORE:BOOT_ASSETS_READY
-> PYTHOS:CORE:BOOT_VISUAL:FRAME
-> PYTHOS:CORE:BOOT_SYNC:AUDIO
-> PYTHOS:CORE:AUDIO_VISUAL_SYNC_READY
-> PYTHOS:CORE:AUDIO:FALLBACK_ARMED
-> PYTHOS:CORE:GRACEFUL_AUDIO_FALLBACK_READY
-> PYTHOS:CORE:PHASE_6_COMPLETE
-> PYTHOS:CORE:BLOCK:DEVICE_SELECTED
-> PYTHOS:CORE:BLOCK_DEVICE_READY
-> PYTHOS:CORE:STORAGE:ACCESS_GRANTED
-> PYTHOS:CORE:STORAGE:ACCESS_DENIED
-> PYTHOS:CORE:STORAGE_SERVICE_READY
-> PYTHOS:CORE:STORAGE:JOURNAL_APPEND
-> PYTHOS:CORE:APPEND_ONLY_JOURNAL_READY
-> PYTHOS:CORE:STORAGE:CHECKSUM_VALID
-> PYTHOS:CORE:STORAGE:COMMIT_MARKER
-> PYTHOS:CORE:CHECKSUM_COMMIT_MARKERS_READY
-> PYTHOS:CORE:STORAGE:RECOVERY_REPLAY
-> PYTHOS:CORE:STORAGE:RECOVERY_ROLLBACK
-> PYTHOS:CORE:CRASH_RECOVERY_READY
-> PYTHOS:CORE:OBJECT:STABLE_ID
-> PYTHOS:CORE:OBJECT:VERSIONED_FIELDS
-> PYTHOS:CORE:TYPED_OBJECT_FORMAT_READY
-> PYTHOS:CORE:OBJECT:RELATIONSHIP
-> PYTHOS:CORE:OBJECT:RELATIONSHIP_QUERY
-> PYTHOS:CORE:OBJECT_RELATIONSHIPS_READY
-> PYTHOS:CORE:OBJECT:REVISION_RETAINED
-> PYTHOS:CORE:OBJECT:REVISION_PROVENANCE
-> PYTHOS:CORE:REVISION_HISTORY_READY
-> PYTHOS:CORE:WORKSPACE:SESSION_OBJECT
-> PYTHOS:CORE:WORKSPACE:WINDOW_LAYOUT
-> PYTHOS:CORE:WORKSPACE_OBJECTS_READY
-> PYTHOS:CORE:OBJECT_BROWSER:LIST
-> PYTHOS:CORE:OBJECT_BROWSER:DETAIL
-> PYTHOS:CORE:OBJECT_BROWSER_READY
-> PYTHOS:CORE:OBJECT_STORE:PERSISTED
-> PYTHOS:CORE:OBJECT_STORE:RESTORED
-> PYTHOS:CORE:PHASE_7_COMPLETE
-> PYTHOS:CORE:USER_MODE:ENTER
-> PYTHOS:CORE:USER_MODE:RETURN
-> PYTHOS:CORE:RING3_EXECUTION_READY
-> PYTHOS:CORE:ADDRESS_SPACE:CREATED
-> PYTHOS:CORE:ADDRESS_SPACE:ISOLATED
-> PYTHOS:CORE:ADDRESS_SPACE:SWITCHED
-> PYTHOS:CORE:USER_MODE:ENTER
-> PYTHOS:CORE:USER_MODE:RETURN
-> PYTHOS:CORE:ADDRESS_SPACE:RESTORED
-> PYTHOS:CORE:SEPARATE_ADDRESS_SPACES_READY
-> PYTHOS:CORE:SYSCALL:MSRS_READY
-> PYTHOS:CORE:USER_MODE:ENTER
-> PYTHOS:CORE:SYSCALL:ENTER
-> PYTHOS:CORE:SYSCALL:CAPABILITY_CHECK
-> PYTHOS:CORE:SYSTEM:LOG
-> PYTHOS:CORE:SYSCALL:SYSTEM_LOG
-> PYTHOS:CORE:SYSCALL:RETURN
-> PYTHOS:CORE:USER_MODE:RETURN
-> PYTHOS:CORE:SYSCALL_ENTRY_READY
-> PYTHOS:CORE:USER_STACK:ALLOCATED
-> PYTHOS:CORE:USER_STACK:GUARD_PAGE
-> PYTHOS:CORE:USER_MODE:ENTER
-> PYTHOS:CORE:USER_MODE:RETURN
-> PYTHOS:CORE:USER_STACKS_READY
-> PYTHOS:CORE:RUNTIME:LOCAL_INSTANCE
-> PYTHOS:CORE:RUNTIME:ADDRESS_SPACE
-> PYTHOS:CORE:RUNTIME:STATE_ISOLATED
-> PYTHOS:CORE:SERVICE_LOCAL_RUNTIMES_READY
-> PYTHOS:CORE:SHM:RING3_READ
-> PYTHOS:CORE:SHM:CROSS_SPACE_WRITE_DENIED
-> PYTHOS:CORE:GUARDED_SHARED_MEMORY_READY
-> PYTHOS:CORE:PROCESS:TERMINATED
-> PYTHOS:CORE:PROCESS:UNSCHEDULABLE
-> PYTHOS:CORE:PROCESS:ADDRESS_SPACE_RECLAIMED
-> PYTHOS:CORE:PROCESS_TERMINATION_READY
-> PYTHOS:CORE:QUOTA:MEMORY_GRANTED
-> PYTHOS:CORE:QUOTA:MEMORY_DENIED
-> PYTHOS:CORE:MEMORY_QUOTAS_READY
-> PYTHOS:CORE:QUOTA:CPU_TICK
-> PYTHOS:CORE:QUOTA:CPU_THROTTLED
-> PYTHOS:CORE:CPU_QUOTAS_READY
-> PYTHOS:CORE:CRASH:USER_FAULT
-> PYTHOS:CORE:CRASH:SERVICE_TERMINATED
-> PYTHOS:CORE:CRASH:PEER_ALIVE
-> PYTHOS:CORE:CRASH_CONTAINMENT_READY
-> PYTHOS:CORE:BOUNDARY:BAD_POINTER_CONTAINED
-> PYTHOS:CORE:BOUNDARY:CAPABILITY_ALLOWED
-> PYTHOS:CORE:BOUNDARY:FORGERY_DENIED
-> PYTHOS:CORE:BOUNDARY:HARDWARE_DENIED
-> PYTHOS:CORE:CAPABILITY_BOUNDARY_READY
-> PYTHOS:CORE:USER_ELF:REJECTED:BUFFER_RANGE
-> PYTHOS:CORE:USER_ELF:REJECTED:WX_SEGMENT
-> PYTHOS:CORE:USER_ELF:REJECTED:KERNEL_RANGE
-> PYTHOS:CORE:USER_ELF:LOADED
-> PYTHOS:CORE:USER_ELF:SEGMENTS_MAPPED
-> PYTHOS:CORE:DYNAMIC_ELF_LOADING_READY
-> PYTHOS:CORE:SYSCALL_ABI:VERSIONED
-> PYTHOS:CORE:SYSCALL_ABI:KNOWN_DISPATCH
-> PYTHOS:CORE:SYSCALL_ABI:UNKNOWN_DENIED
-> PYTHOS:CORE:GENERAL_SYSCALL_ABI_READY
-> PYTHOS:CORE:COPY:VALIDATED
-> PYTHOS:CORE:COPY:OUT_OF_RANGE_DENIED
-> PYTHOS:CORE:COPY:LENGTH_OVERFLOW_DENIED
-> PYTHOS:CORE:COPY:CROSS_MAPPING_DENIED
-> PYTHOS:CORE:COPY_IN_COPY_OUT_READY
-> PYTHOS:CORE:DYNAMIC_CAPABILITY:PROCESS_CREATED
-> PYTHOS:CORE:DYNAMIC_CAPABILITY:ZERO_DEFAULT
-> PYTHOS:CORE:DYNAMIC_CAPABILITY:NO_GRANT_DENIED
-> PYTHOS:CORE:DYNAMIC_CAPABILITY:GRANT
-> PYTHOS:CORE:DYNAMIC_CAPABILITY:USE
-> PYTHOS:CORE:DYNAMIC_CAPABILITY_GRANTS_READY
-> PYTHOS:CORE:PROCESS_ARGV:DELIVERED
-> PYTHOS:CORE:PROCESS_ENV:CAPABILITY_ALLOWED
-> PYTHOS:CORE:PROCESS_ENV:UNGRANTED_DENIED
-> PYTHOS:CORE:PROCESS_ARGV_ENV_READY
-> PYTHOS:CORE:CRASH:USER_FAULT
-> PYTHOS:CORE:DYNAMIC_FAULT:ELF_LOADED
-> PYTHOS:CORE:DYNAMIC_FAULT:USER_FAULT
-> PYTHOS:CORE:DYNAMIC_FAULT:SERVICE_TERMINATED
-> PYTHOS:CORE:DYNAMIC_FAULT:PEER_ALIVE
-> PYTHOS:CORE:GENERAL_FAULT_ISOLATION_READY
-> PYTHOS:CORE:USER_MODE:ENTER
-> PYTHOS:CORE:USER_MODE:RETURN
-> PYTHOS:CORE:CRASH:USER_FAULT
-> PYTHOS:CORE:CRASH:USER_FAULT
-> PYTHOS:CORE:PROCESS_MODEL:PROGRAM_RAN
-> PYTHOS:CORE:PROCESS_MODEL:ELF_VARIANTS_LOADED
-> PYTHOS:CORE:PROCESS_MODEL:FORGED_CAPABILITY_DENIED
-> PYTHOS:CORE:PROCESS_MODEL:BAD_SYSCALL_POINTER_DENIED
-> PYTHOS:CORE:PROCESS_MODEL:HARDWARE_ACCESS_DENIED
-> PYTHOS:CORE:PROCESS_MODEL_ADVERSARIAL_READY
-> PYTHOS:CORE:PHASE_9_COMPLETE
-> PYTHOS:CORE:ALLOCATOR:BITMAP_READY
-> PYTHOS:CORE:ALLOCATOR:METADATA_JOURNALED
-> PYTHOS:CORE:ALLOCATOR:TORN_METADATA_ROLLED_BACK
-> PYTHOS:CORE:BLOCK_ALLOCATOR_READY
-> PYTHOS:CORE:DYNAMIC_OBJECT:CREATED
-> PYTHOS:CORE:DYNAMIC_OBJECT:DELETED
-> PYTHOS:CORE:DYNAMIC_OBJECT_COUNT_READY
-> PYTHOS:CORE:FRAGMENTATION:POLICY_RECORDED
-> PYTHOS:CORE:FRAGMENTATION:FREED_BLOCK_REUSED
-> PYTHOS:CORE:FRAGMENTATION_COMPACTION_POLICY_READY
-> PYTHOS:CORE:STORAGE_QUOTA:GRANTED
-> PYTHOS:CORE:STORAGE_QUOTA:DENIED
-> PYTHOS:CORE:STORAGE_QUOTA_PER_SERVICE_READY
-> PYTHOS:CORE:CONCURRENT_WRITE:SERIALIZED
-> PYTHOS:CORE:CONCURRENT_WRITE:CORRUPTION_DENIED
-> PYTHOS:CORE:CONCURRENT_WRITE_SAFETY_READY
-> PYTHOS:CORE:STORAGE_ADVERSARIAL:CREATE_DELETE_CYCLE
-> PYTHOS:CORE:STORAGE_ADVERSARIAL:OUT_OF_QUOTA_DENIED
-> PYTHOS:CORE:STORAGE_ADVERSARIAL:DYNAMIC_TORN_WRITE_RECOVERED
-> PYTHOS:CORE:STORAGE_ADVERSARIAL_SUITE_READY
-> PYTHOS:CORE:PHASE_10_COMPLETE
-> PYTHOS:CORE:LOCATOR:RESOLVED
-> PYTHOS:CORE:LOCATOR:INVALID_NAVIGATION_DENIED
-> PYTHOS:CORE:LOCATOR:TRAVERSAL_AUTH_DENIED
-> PYTHOS:CORE:LOCATOR:FINAL_AUTH_DENIED
-> PYTHOS:CORE:OBJECT_LOCATOR_RESOLUTION_READY
-> PYTHOS:CORE:LOCATOR:EMPTY_SEGMENT_DENIED
-> PYTHOS:CORE:LOCATOR:STALE_BINDING_DENIED
-> PYTHOS:CORE:LOCATOR:MISSING_SEGMENT_DENIED
-> PYTHOS:CORE:LOCATOR:MISSING_TRAVERSAL_DENIED
-> PYTHOS:CORE:LOCATOR:MISSING_FINAL_AUTH_DENIED
-> PYTHOS:CORE:LOCATOR:NAME_COLLISION_DENIED
-> PYTHOS:CORE:LOCATOR:LINK_CONFUSION_DENIED
-> PYTHOS:CORE:LOCATOR:GLOBAL_ROOT_DENIED
-> PYTHOS:CORE:PATH_ADVERSARIAL_SUITE_READY
-> PYTHOS:CORE:PHASE_12_COMPLETE
-> PYTHOS:CORE:FRAMEBUFFER_READY
-> PYTHOS:CORE:MILESTONE_1_COMPLETE
```

The loader builds temporary page tables, switches to the bootstrap stack, and jumps to `pythcore_entry` with `PythBootInfo` in `RDI`. PythCore validates the boot ABI, owns physical page classification, installs GDT/TSS/IDT structures, installs allocation-free exception diagnostics, verifies full-register exception-entry preservation through a controlled `INT3`, remaps and masks the legacy PIC interrupt controller, builds replacement kernel-owned page tables, switches `CR3` a second time, proves an address from the old broad loader identity range now faults, revalidates ACPI/SMBIOS/INIT.PAK boot metadata, configures a PIT-backed tick source, exposes a read-only monotonic tick clock, initializes a fixed native task table with the bootstrap task recorded as running, proves the active bootstrap kernel stack has an unmapped guard page through an expected page fault, performs a cooperative context-switch self-test with two alternating native contexts, runs a cooperative round-robin scheduler proof over fixed ready tasks, switches through a fixed idle context only after the ready set is empty, proves IRQ0-forced preemption between spin-only native contexts, exits a fixed native task and proves its terminated slot is no longer selectable, proves three native tasks interleave under timer-forced preemption, assigns service identities independently from task/slot identity and rejects stale identity reuse, sends and receives a fixed typed IPC message between known service identities with exact payload validation, proves a full fixed IPC queue returns an explicit error without dropping queued messages, proves request/reply correlation and explicit reply timeout behavior, grants and validates a kernel-owned capability handle, gates a shared memory region through a read-only capability and denies writes, validates capability rights before privileged IPC send, revokes one capability without affecting another handle, denies a known target/operation without a valid handle, records grant/use/denial/revocation audit events, emits `PYTHOS:CORE:PHASE_3_COMPLETE`, records the Phase 4 custom minimal interpreter decision through `PYTHOS:CORE:RUNTIME_SELECTED`, validates the ADR 0014 runtime source payload inside `INIT.PAK`, boots the ADR 0015 custom-minimal interpreter as a capability-scoped runtime task, executes the ADR 0016 `system.log` host call through a `LOG` capability, validates the ADR 0017 runtime value boundary, completes Phase 5 presentation-substrate proofs, chooses and drives the ADR 0020 QEMU AC97 target, mixes the Phase 6 boot audio layers, embeds the visual/audio/sync assets, synchronizes the compositor-driven wake phrase with the audio timeline, proves no-audio fallback, emits `PYTHOS:CORE:PHASE_6_COMPLETE`, selects the Phase 7 QEMU legacy `virtio-blk` target, gates storage requests through a Phase 3 capability-checked storage service, appends a journal-first write intent, validates committed-record checksums and explicit commit markers, replays the committed journal prefix while rolling back torn or corrupt tails, encodes ADR 0022 typed object records with stable id, kind, schema version, and versioned fields, records typed and queryable object relationships, retains prior object versions with timestamp and writer service identity, saves a Phase 5 compatibility projection-layout workspace session object, exposes a minimal ADR 0024 compatibility object-projection inspection surface over typed objects, relationships, and revision history, persists the typed workspace snapshot through the ADR 0025 checkpoint sector, restores it across reboot, detects and clears a deliberately torn tail sector, emits `PYTHOS:CORE:OBJECT_STORE:PERSISTED`, `PYTHOS:CORE:OBJECT_STORE:RESTORED`, and `PYTHOS:CORE:PHASE_7_COMPLETE`, enters a fixed ADR 0026 CPL3 proof page, recovers through a user-originated breakpoint trap, emits `PYTHOS:CORE:RING3_EXECUTION_READY`, builds and validates the ADR 0027 distinct user CR3 root, switches to it, reruns the CPL3 proof under that root, restores the kernel root, emits `PYTHOS:CORE:SEPARATE_ADDRESS_SPACES_READY`, configures the ADR 0028 syscall ABI, enters `syscall` from CPL3 under the user root, proves a capability-gated IPC send and the `system.log` host-call surface through the syscall dispatcher, returns through `sysretq`, emits `PYTHOS:CORE:SYSCALL_ENTRY_READY`, reserves ADR 0029 guarded user stack slots, validates usable user stack pages and supervisor-only guard pages under the user root, reruns the CPL3 proof on the guarded stack pool, emits `PYTHOS:CORE:USER_STACKS_READY`, boots two ADR 0030 service-local runtime instances with distinct service identities, task ids, user CR3 roots, and local state slots, rejects cross-service state mutation, emits `PYTHOS:CORE:SERVICE_LOCAL_RUNTIMES_READY`, revalidates ADR 0031 shared-memory capability semantics across distinct user roots, denies a cross-space write, emits `PYTHOS:CORE:GUARDED_SHARED_MEMORY_READY`, records ADR 0032 process termination by marking a fixed user process terminated, proving it is unschedulable, reclaiming its user address-space table frames, emits `PYTHOS:CORE:PROCESS_TERMINATION_READY`, records ADR 0033 memory quotas by granting an in-budget page charge and denying an over-budget charge, records ADR 0034 CPU quotas by charging an in-budget tick and denying an over-budget tick, emits `PYTHOS:CORE:CPU_QUOTAS_READY`, records ADR 0035 crash containment by diagnosing a fixed CPL3 illegal-instruction fault through the exception path, terminates only the faulting service process, preserves a peer service process, emits `PYTHOS:CORE:CRASH_CONTAINMENT_READY`, records ADR 0036 capability enforcement at the syscall boundary, emits `PYTHOS:CORE:CAPABILITY_BOUNDARY_READY`, records ADR 0037 dynamic ELF loading through the inner `INIT.PAK` bundle, emits `PYTHOS:CORE:DYNAMIC_ELF_LOADING_READY`, records ADR 0038 general syscall ABI versioning, records ADR 0039 copy-in/copy-out pointer validation, records ADR 0040 dynamic process capability grants, emits `PYTHOS:CORE:DYNAMIC_CAPABILITY_GRANTS_READY`, records ADR 0041 process argv/environment launch data, emits `PYTHOS:CORE:PROCESS_ARGV_ENV_READY`, records ADR 0042 dynamic general fault isolation, emits `PYTHOS:CORE:GENERAL_FAULT_ISOLATION_READY`, records ADR 0043 process-model adversarial proofs, emits `PYTHOS:CORE:PROCESS_MODEL_ADVERSARIAL_READY` and `PYTHOS:CORE:PHASE_9_COMPLETE`, emits `PYTHOS:CORE:MILESTONE_1_COMPLETE`, and reaches deterministic QEMU termination.

The Phase 8 `memory-quotas` slice records ADR 0033, grants an in-quota kernel-owned page charge, denies an over-quota page charge, verifies the denied charge does not mutate recorded usage, and emits `PYTHOS:CORE:MEMORY_QUOTAS_READY`.

The Phase 8 `cpu-quotas` slice records ADR 0034, records an in-quota kernel-owned tick charge, denies an over-quota tick charge, verifies the denied charge does not mutate recorded usage, and emits `PYTHOS:CORE:CPU_QUOTAS_READY`.

The Phase 8 `crash-containment` slice records ADR 0035, diagnoses a fixed CPL3 illegal-instruction fault as a user fault, terminates only the faulting service process, preserves a peer service process, and emits `PYTHOS:CORE:CRASH_CONTAINMENT_READY`.

The Phase 8 `capability-enforcement-at-boundary` slice records ADR 0036, contains a fixed CPL3 bad-pointer fault, validates a legitimate syscall-gated capability before IPC mutation, denies a copied handle value from the wrong service identity, denies hardware-resource repurposing, and emits `PYTHOS:CORE:CAPABILITY_BOUNDARY_READY`.

The Phase 9 `dynamic-elf-loading` slice records ADR 0037, preserves legacy direct ADR 0014 runtime payload loading, validates an ADR 0037 inner `INIT.PAK` bundle carrying runtime and user ELF records, validates an ELF64 `ET_EXEC` x86-64 user payload with overflow, W^X, user/kernel range, overlap, unsupported-segment, entry-point, and BSS zero-fill checks, maps its loadable segments into a distinct user address-space root without executing it, proves malformed buffer-range, writable-executable, and kernel-range segments are denied, emits `PYTHOS:CORE:USER_ELF:REJECTED:BUFFER_RANGE`, `PYTHOS:CORE:USER_ELF:REJECTED:WX_SEGMENT`, `PYTHOS:CORE:USER_ELF:REJECTED:KERNEL_RANGE`, `PYTHOS:CORE:USER_ELF:LOADED`, `PYTHOS:CORE:USER_ELF:SEGMENTS_MAPPED`, and completes with `PYTHOS:CORE:DYNAMIC_ELF_LOADING_READY`.

The Phase 9 `general-syscall-abi` slice records ADR 0038, preserves `0x5059_0001` as the permanent Phase 8 system-log proof syscall, adds side-effect-free ABI metadata syscall `0x5059_0000`, validates a fixed sorted syscall registry, denies unsupported numbers without running privileged bridges, emits `PYTHOS:CORE:SYSCALL_ABI:VERSIONED`, `PYTHOS:CORE:SYSCALL_ABI:KNOWN_DISPATCH`, `PYTHOS:CORE:SYSCALL_ABI:UNKNOWN_DENIED`, and completes with `PYTHOS:CORE:GENERAL_SYSCALL_ABI_READY`.

The Phase 9 `copy-in-copy-out-policy` slice records ADR 0039, validates user pointer/length pairs as checked half-open ranges contained inside one mapped user region with requested read/write access, denies out-of-range, length-overflow, and cross-mapping buffers before any raw dereference, emits `PYTHOS:CORE:COPY:VALIDATED`, `PYTHOS:CORE:COPY:OUT_OF_RANGE_DENIED`, `PYTHOS:CORE:COPY:LENGTH_OVERFLOW_DENIED`, `PYTHOS:CORE:COPY:CROSS_MAPPING_DENIED`, and completes with `PYTHOS:CORE:COPY_IN_COPY_OUT_READY`.

The Phase 9 `dynamic-capability-grants` slice records ADR 0040, creates a dynamic process record with a fresh service identity and zero capabilities by default, denies known-resource use without an initial grant, applies an explicit creator-supplied grant policy, validates granted use through the existing kernel-owned capability table, emits `PYTHOS:CORE:DYNAMIC_CAPABILITY:PROCESS_CREATED`, `PYTHOS:CORE:DYNAMIC_CAPABILITY:ZERO_DEFAULT`, `PYTHOS:CORE:DYNAMIC_CAPABILITY:NO_GRANT_DENIED`, `PYTHOS:CORE:DYNAMIC_CAPABILITY:GRANT`, `PYTHOS:CORE:DYNAMIC_CAPABILITY:USE`, and completes with `PYTHOS:CORE:DYNAMIC_CAPABILITY_GRANTS_READY`.

The Phase 9 `process-argv-and-environment` slice records ADR 0041, validates bounded immutable launch strings, delivers a fixed argv vector into a dynamic process launch context, stores environment entries behind explicit resource capabilities, proves a granted environment read succeeds, proves an ungranted process cannot read the same environment entry, emits `PYTHOS:CORE:PROCESS_ARGV:DELIVERED`, `PYTHOS:CORE:PROCESS_ENV:CAPABILITY_ALLOWED`, `PYTHOS:CORE:PROCESS_ENV:UNGRANTED_DENIED`, and completes with `PYTHOS:CORE:PROCESS_ARGV_ENV_READY`.

The Phase 9 `general-fault-isolation` slice records ADR 0042, loads an additional dynamic user ELF from the inner `INIT.PAK` bundle, maps it into a distinct user address-space root with guarded user stack pages, enters it at CPL3, recovers from its invalid-instruction user fault through the existing trap path, proves only the faulting dynamic service terminates while a peer remains alive, emits `PYTHOS:CORE:DYNAMIC_FAULT:ELF_LOADED`, `PYTHOS:CORE:DYNAMIC_FAULT:USER_FAULT`, `PYTHOS:CORE:DYNAMIC_FAULT:SERVICE_TERMINATED`, `PYTHOS:CORE:DYNAMIC_FAULT:PEER_ALIVE`, and completes with `PYTHOS:CORE:GENERAL_FAULT_ISOLATION_READY`.

The Phase 9 `process-model-adversarial-suite` slice records ADR 0043, loads four dynamic user ELF variants from the inner `INIT.PAK` bundle, runs one through the normal user-mode return path, contains dynamically attempted bad-pointer and direct-hardware-access faults, proves forged capability denial through the syscall-boundary capability model, proves bad pointer denial through copy-in/copy-out policy, proves hardware access denial through CPU privilege and capability checks, emits `PYTHOS:CORE:PROCESS_MODEL:PROGRAM_RAN`, `PYTHOS:CORE:PROCESS_MODEL:ELF_VARIANTS_LOADED`, `PYTHOS:CORE:PROCESS_MODEL:FORGED_CAPABILITY_DENIED`, `PYTHOS:CORE:PROCESS_MODEL:BAD_SYSCALL_POINTER_DENIED`, `PYTHOS:CORE:PROCESS_MODEL:HARDWARE_ACCESS_DENIED`, completes with `PYTHOS:CORE:PROCESS_MODEL_ADVERSARIAL_READY`, and completes Phase 9 with `PYTHOS:CORE:PHASE_9_COMPLETE`.

The cumulative narrative paragraph above covers the Phase 1.5 through Phase 9
foundation. The current Phase 10 extension inserts the following generalized
storage proofs after `PYTHOS:CORE:PHASE_9_COMPLETE` and before
`PYTHOS:CORE:FRAMEBUFFER_READY` / `PYTHOS:CORE:MILESTONE_1_COMPLETE`.

The Phase 10 `block-allocator` slice records ADR 0044, uses a first-fit bitmap allocator, journals allocator metadata before treating bitmap changes as authoritative, rolls back torn allocator metadata, and emits `PYTHOS:CORE:BLOCK_ALLOCATOR_READY`.

The Phase 10 `dynamic-object-count` slice creates and deletes multiple typed objects over allocator-owned extents and emits `PYTHOS:CORE:DYNAMIC_OBJECT_COUNT_READY`.

The Phase 10 `fragmentation-and-compaction-policy` slice records ADR 0045, proves freed dynamic-object extents are reused, explicitly defers live-object compaction, and emits `PYTHOS:CORE:FRAGMENTATION_COMPACTION_POLICY_READY`.

The Phase 10 `storage-quota-per-service` slice extends quota accounting to storage blocks, proves an over-quota write is denied without mutating usage, and emits `PYTHOS:CORE:STORAGE_QUOTA_PER_SERVICE_READY`.

The Phase 10 `concurrent-write-safety` slice serializes capability-gated storage writers with service-owned write tokens, rejects stale tokens from releasing another writer's gate, and emits `PYTHOS:CORE:CONCURRENT_WRITE_SAFETY_READY`.

The Phase 10 `storage-adversarial-suite` slice proves repeated dynamic create/delete cycles, an out-of-quota write denial, in-boot dynamic torn-write rollback, and a separate `scripts/test-persistent-storage.py` killed-mid-commit QEMU recovery path for Phase 10 dynamic allocation. It emits `PYTHOS:CORE:STORAGE_ADVERSARIAL_SUITE_READY` and completes Phase 10 with `PYTHOS:CORE:PHASE_10_COMPLETE`.

The Phase 12 `path-resolution` slice records ADR 0070, adds the internal `object-locator 0.1` resolver ABI, resolves bounded locator segments through typed name-binding relationships, rejects `.`/`..` navigation syntax during grammar validation, validates traversal authority separately from final-object authority, returns typed object identity/revision/relationship path, and emits `PYTHOS:CORE:OBJECT_LOCATOR_RESOLUTION_READY`. ADR 0071 records the finite loader read-bound increase required by the Slice 2 debug acceptance image.

The Phase 12 `path-adversarial-suite` slice records ADR 0072, reuses the ADR 0070 resolver ABI and denial identities, proves denied empty segments, stale bindings, missing segments, missing traversal authority, missing final authority, name collisions, link confusion, and global-root fallback assumptions, emits `PYTHOS:CORE:PATH_ADVERSARIAL_SUITE_READY`, and completes Phase 12 with `PYTHOS:CORE:PHASE_12_COMPLETE`.

Milestone 1.5, Phase 2, Phase 3, Phase 4, Phase 5, Phase 6, Phase 7, Phase 8, Phase 9, Phase 10, Phase 12, and Phase 13 are complete through `PYTHOS:CORE:PHASE_13_COMPLETE`. ADR 0044 records the Phase 10 journaled allocator format and ADR 0045 records the fragmentation/compaction policy. Phase 11 physical-hardware smoke-test findings are recorded through ADR 0046 and `docs/phase-11-real-hardware-findings.md`; that is target-specific evidence, not generic hardware support. Phase 12 `path-vs-graph-decision` is recorded through ADR 0069 and `docs/semantic-checkpoint-contract.md`; Phase 12 `path-resolution` is recorded through ADR 0070 and `PYTHOS:CORE:OBJECT_LOCATOR_RESOLUTION_READY`; ADR 0071 records the finite loader read-bound increase required by the Slice 2 debug acceptance image; Phase 12 `path-adversarial-suite` is recorded through ADR 0072 and `PYTHOS:CORE:PHASE_12_COMPLETE`; Phase 13 package lifecycle and schema extensibility are recorded through ADR 0073 and `PYTHOS:CORE:PHASE_13_COMPLETE`.

Phase 13.5 Slices 1 through 5 are historical accepted work under ADRs
0090-0093. Phase 14 is accepted through ADR 0104. Phase 15 identity is merged
under ADR 0105; the active continuation records bounded BAR layout, register
reachability, and PCI Memory Space Enable observations under ADRs 0106-0108.
These records do not authorize Wi-Fi, controller operation, networking
datapaths, updates, AI, SMP, or later PythTIG work.

For `vm-ready`, PythCore builds and owns replacement page tables, switches `CR3` a second time, removes the broad loader identity mapping from active translation, keeps the first 2 MiB unmapped, preserves W^X kernel mappings, retains framebuffer and COM1 access, keeps boot information and the memory map accessible, retains a guarded active kernel stack, and emits `PYTHOS:CORE:VM_READY` only after post-switch validation. The follow-up `identity-map-removed` proof deliberately reads from an address that should only have been reachable through the old broad identity map, recovers from the expected page fault, and emits `PYTHOS:CORE:IDENTITY_MAP_REMOVED`. Loader page-table frames are not reclaimed in this slice.

The required Milestone 1.5 marker order extends the existing sequence with:

```text
PYTHOS:CORE:IDT_READY
PYTHOS:CORE:EXCEPTIONS_DIAGNOSTIC_READY
PYTHOS:CORE:EXCEPTION_ENTRY_HARDENED
PYTHOS:CORE:INTERRUPTS_READY
PYTHOS:CORE:VM_READY
PYTHOS:CORE:EXPECTED_PAGE_FAULT
PYTHOS:CORE:IDENTITY_MAP_REMOVED
PYTHOS:CORE:BOOTINFO_COMPLETE
PYTHOS:CORE:TIMER_READY
PYTHOS:CORE:CLOCK_READY
PYTHOS:CORE:TASKS_READY
PYTHOS:CORE:EXPECTED_PAGE_FAULT
PYTHOS:CORE:KERNEL_STACKS_READY
PYTHOS:CORE:CONTEXT_SWITCH:TASK_A
PYTHOS:CORE:CONTEXT_SWITCH:TASK_B
PYTHOS:CORE:CONTEXT_SWITCH:TASK_A
PYTHOS:CORE:CONTEXT_SWITCH:TASK_B
PYTHOS:CORE:CONTEXT_SWITCH_READY
PYTHOS:CORE:SCHEDULER:TASK_A
PYTHOS:CORE:SCHEDULER:TASK_B
PYTHOS:CORE:SCHEDULER:TASK_A
PYTHOS:CORE:SCHEDULER:TASK_B
PYTHOS:CORE:SCHEDULER_READY
PYTHOS:CORE:IDLE_TASK
PYTHOS:CORE:IDLE_TASK_READY
PYTHOS:CORE:PREEMPT:TASK_A
PYTHOS:CORE:PREEMPT:TASK_B
PYTHOS:CORE:PREEMPT:TASK_A
PYTHOS:CORE:PREEMPT:TASK_B
PYTHOS:CORE:PREEMPT_READY
PYTHOS:CORE:TASK_TERMINATED
PYTHOS:CORE:TASK_TERMINATION_READY
PYTHOS:CORE:SCHEDTEST:TASK_A
PYTHOS:CORE:SCHEDTEST:TASK_B
PYTHOS:CORE:SCHEDTEST:TASK_C
PYTHOS:CORE:SCHEDTEST:TASK_A
PYTHOS:CORE:SCHEDTEST:TASK_B
PYTHOS:CORE:SCHEDTEST:TASK_C
PYTHOS:CORE:SCHEDULER_TESTS_READY
PYTHOS:CORE:SERVICE_IDENTITY_READY
PYTHOS:CORE:IPC:SEND
PYTHOS:CORE:IPC:RECV
PYTHOS:CORE:IPC_CHANNELS_READY
PYTHOS:CORE:IPC:QUEUE_FULL
PYTHOS:CORE:BOUNDED_QUEUES_READY
PYTHOS:CORE:IPC:REQUEST
PYTHOS:CORE:IPC:REPLY
PYTHOS:CORE:IPC:REPLY_TIMEOUT
PYTHOS:CORE:REQUEST_REPLY_READY
PYTHOS:CORE:CAPABILITY:GRANT
PYTHOS:CORE:CAPABILITY:USE
PYTHOS:CORE:CAPABILITY_HANDLES_READY
PYTHOS:CORE:SHM:READ_ONLY
PYTHOS:CORE:SHM:WRITE_DENIED
PYTHOS:CORE:SHARED_MEMORY_HANDLES_READY
PYTHOS:CORE:PERMISSION:IPC_ALLOWED
PYTHOS:CORE:PERMISSION:IPC_DENIED
PYTHOS:CORE:PERMISSION_VALIDATION_READY
PYTHOS:CORE:CAPABILITY:REVOKE
PYTHOS:CORE:CAPABILITY:STALE_DENIED
PYTHOS:CORE:REVOCATION_READY
PYTHOS:CORE:CAPABILITY:KNOWN_TARGET_DENIED
PYTHOS:CORE:NEGATIVE_AUTHORIZATION_READY
PYTHOS:CORE:AUDIT:GRANT
PYTHOS:CORE:AUDIT:USE
PYTHOS:CORE:AUDIT:DENIAL
PYTHOS:CORE:AUDIT:REVOCATION
PYTHOS:CORE:AUDIT_LOGGING_READY
PYTHOS:CORE:PHASE_3_COMPLETE
PYTHOS:CORE:RUNTIME_SELECTED
PYTHOS:CORE:INIT_PAK_LOADED
PYTHOS:CORE:INTERPRETER_BOOTED
PYTHOS:CORE:SYSTEM:LOG
PYTHOS:CORE:SYSTEM_API_READY
PYTHOS:CORE:VALUE_VALIDATION_READY
PYTHOS:CORE:SERVICE:READY
PYTHOS:CORE:SERVICE_MANAGER_READY
PYTHOS:CORE:SERVICE:EXCEPTION
PYTHOS:CORE:SERVICE_EXCEPTION_CONTAINED
PYTHOS:CORE:SERVICE:RESTART
PYTHOS:CORE:SERVICE_RESTART_READY
PYTHOS:CORE:SERVICE:EVENT
PYTHOS:CORE:ASYNC_EVENTS_READY
PYTHOS:CORE:INPUT:KEYBOARD
PYTHOS:CORE:INPUT:MOUSE
PYTHOS:CORE:INPUT_DRIVERS_READY
PYTHOS:CORE:INPUT:EVENT
PYTHOS:CORE:INPUT_EVENT_SERVICE_READY
PYTHOS:CORE:RENDER:RECT
PYTHOS:CORE:SOFTWARE_RENDERER_READY
PYTHOS:CORE:FONT:PSF_LOADED
PYTHOS:CORE:FONT_SYSTEM_READY
PYTHOS:CORE:COMPOSITOR:SURFACE
PYTHOS:CORE:COMPOSITOR:CLIP
PYTHOS:CORE:COMPOSITOR_READY
PYTHOS:CORE:POINTER_CURSOR_READY
PYTHOS:CORE:WINDOW_FOCUS_READY
PYTHOS:CORE:MOVABLE_WINDOWS_READY
PYTHOS:CORE:WIDGET:BUTTON
PYTHOS:CORE:WIDGET:TEXT_FIELD
PYTHOS:CORE:WIDGETS_READY
PYTHOS:CORE:APP:LAUNCHER
PYTHOS:CORE:APP:SERVICE_MONITOR
PYTHOS:CORE:APP:PYTHON_CONSOLE
PYTHOS:CORE:APP:SETTINGS_PANEL
PYTHOS:CORE:PHASE_5_COMPLETE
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
PYTHOS:CORE:USER_ELF:REJECTED:BUFFER_RANGE
PYTHOS:CORE:USER_ELF:REJECTED:WX_SEGMENT
PYTHOS:CORE:USER_ELF:REJECTED:KERNEL_RANGE
PYTHOS:CORE:USER_ELF:LOADED
PYTHOS:CORE:USER_ELF:SEGMENTS_MAPPED
PYTHOS:CORE:DYNAMIC_ELF_LOADING_READY
PYTHOS:CORE:SYSCALL_ABI:VERSIONED
PYTHOS:CORE:SYSCALL_ABI:KNOWN_DISPATCH
PYTHOS:CORE:SYSCALL_ABI:UNKNOWN_DENIED
PYTHOS:CORE:GENERAL_SYSCALL_ABI_READY
PYTHOS:CORE:COPY:VALIDATED
PYTHOS:CORE:COPY:OUT_OF_RANGE_DENIED
PYTHOS:CORE:COPY:LENGTH_OVERFLOW_DENIED
PYTHOS:CORE:COPY:CROSS_MAPPING_DENIED
PYTHOS:CORE:COPY_IN_COPY_OUT_READY
PYTHOS:CORE:DYNAMIC_CAPABILITY:PROCESS_CREATED
PYTHOS:CORE:DYNAMIC_CAPABILITY:ZERO_DEFAULT
PYTHOS:CORE:DYNAMIC_CAPABILITY:NO_GRANT_DENIED
PYTHOS:CORE:DYNAMIC_CAPABILITY:GRANT
PYTHOS:CORE:DYNAMIC_CAPABILITY:USE
PYTHOS:CORE:DYNAMIC_CAPABILITY_GRANTS_READY
PYTHOS:CORE:PROCESS_ARGV:DELIVERED
PYTHOS:CORE:PROCESS_ENV:CAPABILITY_ALLOWED
PYTHOS:CORE:PROCESS_ENV:UNGRANTED_DENIED
PYTHOS:CORE:PROCESS_ARGV_ENV_READY
PYTHOS:CORE:CRASH:USER_FAULT
PYTHOS:CORE:DYNAMIC_FAULT:ELF_LOADED
PYTHOS:CORE:DYNAMIC_FAULT:USER_FAULT
PYTHOS:CORE:DYNAMIC_FAULT:SERVICE_TERMINATED
PYTHOS:CORE:DYNAMIC_FAULT:PEER_ALIVE
PYTHOS:CORE:GENERAL_FAULT_ISOLATION_READY
PYTHOS:CORE:USER_MODE:ENTER
PYTHOS:CORE:USER_MODE:RETURN
PYTHOS:CORE:CRASH:USER_FAULT
PYTHOS:CORE:CRASH:USER_FAULT
PYTHOS:CORE:PROCESS_MODEL:PROGRAM_RAN
PYTHOS:CORE:PROCESS_MODEL:ELF_VARIANTS_LOADED
PYTHOS:CORE:PROCESS_MODEL:FORGED_CAPABILITY_DENIED
PYTHOS:CORE:PROCESS_MODEL:BAD_SYSCALL_POINTER_DENIED
PYTHOS:CORE:PROCESS_MODEL:HARDWARE_ACCESS_DENIED
PYTHOS:CORE:PROCESS_MODEL_ADVERSARIAL_READY
PYTHOS:CORE:PHASE_9_COMPLETE
PYTHOS:CORE:ALLOCATOR:BITMAP_READY
PYTHOS:CORE:ALLOCATOR:METADATA_JOURNALED
PYTHOS:CORE:ALLOCATOR:TORN_METADATA_ROLLED_BACK
PYTHOS:CORE:BLOCK_ALLOCATOR_READY
PYTHOS:CORE:DYNAMIC_OBJECT:CREATED
PYTHOS:CORE:DYNAMIC_OBJECT:DELETED
PYTHOS:CORE:DYNAMIC_OBJECT_COUNT_READY
PYTHOS:CORE:FRAGMENTATION:POLICY_RECORDED
PYTHOS:CORE:FRAGMENTATION:FREED_BLOCK_REUSED
PYTHOS:CORE:FRAGMENTATION_COMPACTION_POLICY_READY
PYTHOS:CORE:STORAGE_QUOTA:GRANTED
PYTHOS:CORE:STORAGE_QUOTA:DENIED
PYTHOS:CORE:STORAGE_QUOTA_PER_SERVICE_READY
PYTHOS:CORE:CONCURRENT_WRITE:SERIALIZED
PYTHOS:CORE:CONCURRENT_WRITE:CORRUPTION_DENIED
PYTHOS:CORE:CONCURRENT_WRITE_SAFETY_READY
PYTHOS:CORE:STORAGE_ADVERSARIAL:CREATE_DELETE_CYCLE
PYTHOS:CORE:STORAGE_ADVERSARIAL:OUT_OF_QUOTA_DENIED
PYTHOS:CORE:STORAGE_ADVERSARIAL:DYNAMIC_TORN_WRITE_RECOVERED
PYTHOS:CORE:STORAGE_ADVERSARIAL_SUITE_READY
PYTHOS:CORE:PHASE_10_COMPLETE
PYTHOS:CORE:LOCATOR:RESOLVED
PYTHOS:CORE:LOCATOR:INVALID_NAVIGATION_DENIED
PYTHOS:CORE:LOCATOR:TRAVERSAL_AUTH_DENIED
PYTHOS:CORE:LOCATOR:FINAL_AUTH_DENIED
PYTHOS:CORE:OBJECT_LOCATOR_RESOLUTION_READY
PYTHOS:CORE:LOCATOR:EMPTY_SEGMENT_DENIED
PYTHOS:CORE:LOCATOR:STALE_BINDING_DENIED
PYTHOS:CORE:LOCATOR:MISSING_SEGMENT_DENIED
PYTHOS:CORE:LOCATOR:MISSING_TRAVERSAL_DENIED
PYTHOS:CORE:LOCATOR:MISSING_FINAL_AUTH_DENIED
PYTHOS:CORE:LOCATOR:NAME_COLLISION_DENIED
PYTHOS:CORE:LOCATOR:LINK_CONFUSION_DENIED
PYTHOS:CORE:LOCATOR:GLOBAL_ROOT_DENIED
PYTHOS:CORE:PATH_ADVERSARIAL_SUITE_READY
PYTHOS:CORE:PHASE_12_COMPLETE
PYTHOS:CORE:FRAMEBUFFER_READY
PYTHOS:CORE:MILESTONE_1_COMPLETE
```

The QEMU harness must report `QEMU_OUTCOME success` for successful ESP and ISO milestone boots. Timeout termination is not valid success evidence.

Do not land a slice that regresses any already-verified marker in QEMU serial capture.

## Scope Boundary

The first milestone may contain only:

```text
boot/
core/
shared/
scripts/
tests/
docs/
```

Do not add embedded Python, MicroPython, services, semantic storage, networking, audio beyond the Phase 6 QEMU AC97 target, typed action-control compatibility fixtures beyond the fixed Phase 5 proof, package management, AI, SMP, ring-3 applications, or broad hardware support.

## Unsafe Rust Policy

Every `unsafe` block must document:

1. the invariant being relied upon
2. who established that invariant
3. the permitted lifetime of the invariant
4. pointer ownership
5. expected alignment
6. expected mapped length
7. concurrency assumptions
8. consequences of violation

Keep unsafe regions small. Do not wrap large functions in `unsafe`.
