# ADR 0122 — Native terminal on the USB keyboard target

Status: Owner-invoked first hardware terminal slice. The QEMU terminal
proof passed and the target ISO was built locally. Physical acceptance
is pending.

## Boot and authority

The opt-in `native-terminal` profile boots through the existing UEFI loader.
PythCore maps the GOP display, claims the selected xHCI controller, polls
the boot keyboard, and renders the current input and reply. The
`native-terminal-qemu` companion selects QEMU's USB keyboard fixture.
The hardware profile selects the AMD controller and receiver identified
in [ADR 0117](0117-native-world-startup.md).

PythCore keeps PCI bus mastering disabled through firmware ownership
handoff and the controller halt and reset. It prepares its DMA buffers,
verifies bus-master enablement, and publishes the new rings before starting
the controller. Publishing the event ring segment table address can trigger
a DMA read while the controller is halted. [QEMU xHCI implementation](https://github.com/qemu/qemu/blob/54e84cdc7a/hw/usb/hcd-xhci.c#L750-L772)

One protected PythOS task interprets each submitted line. The private
exchange uses the named `native-terminal.elf` program with principal
`0x50595445524D0001`. Input holds at most 32 ASCII characters, padded
with zeros. The one-byte response admits help, status, and unknown
request. PythCore validates the response before drawing its fixed
presentation. Only the protected task recognizes the request words.
The task receives no disk, device, or network capabilities.

The terminal starts with two read-only native requests. `help` shows
the available requests. `status` shows the live PythCore and USB keyboard
status. Backspace edits the line, Enter submits it, and Escape ends the
proof and quiesces the controller. The proof keeps its input and reply
in memory. [Kai's native interaction design](0121-kai-native-interaction.md)

## Acceptance

1. Reuse the world profile's xHCI ownership, report validation, and
   controller teardown. Exercise the text keys and key release.
2. Boot the test ISO in QEMU with xHCI input and the PS/2 controller
   disabled. Submit an edited help request, a status request, and an
   unknown request. Verify the protected return, rendered replies, and
   teardown. The harness attaches only the optical boot image.
3. Re-run the USB world acceptance and the normal boot regressions.
4. Build the hardware ISO. Boot it on the selected PC, enter the requests,
   and observe the rendered results. Record hardware evidence separately.

## Build and test

```powershell
python -B scripts/test-native-terminal.py
python -B scripts/test-native-terminal.py --hardware-iso target/native-terminal/hardware-amd-usb
```

The first command boots the QEMU-profile ISO with a USB keyboard. The
second writes `pythos-native-terminal.iso` to a new directory for the
physical test. Boot that ISO through UEFI with the ADR 0117 receiver in the
same USB port. At **PythOS terminal**, enter `help` and `status`. Expect
`Available requests  help  status` and `PythCore and USB keyboard ready`.
Escape ends the proof with a visible confirmation.
