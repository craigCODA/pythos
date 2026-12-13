#!/usr/bin/env python3
"""Build a native terminal ISO or verify its USB keyboard and display in QEMU."""

from __future__ import annotations

import argparse
import importlib.util
from pathlib import Path
import subprocess
import sys
import time
from uuid import uuid4

import launcher_click
from qemu_probe_support import AcceptanceTimeline, SerialTail


ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target" / "native-terminal"
PREFIX = "PYTHOS:TERMINAL:"
USER_RETURN = "PYTHOS:CORE:USER_MODE:RETURN"
USB_HANDOFF = tuple(f"PYTHOS:CORE:USB_XHCI_PROBE:XHCI_{stage}" for stage in (
    "CONTROLLER_RESET_READY", "BUS_MASTER_ENABLED", "COMMAND_RING_READY", "EVENT_RING_READY",
))


def load_script(name):
    spec = importlib.util.spec_from_file_location(name, ROOT / "scripts" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build(directory, *, emulated):
    directory.mkdir(parents=True)
    feature = "native-terminal-qemu" if emulated else "native-terminal"
    boot = load_script("test-vault-pulse")
    esp = boot.build_artifacts(
        directory,
        feature,
        worker_package="pythos-user-native-terminal",
        worker_features=("native",),
        worker_name=b"native-terminal.elf",
        principal=0x50595445524D0001,
        build_dir=TARGET / "build" / feature,
        release=True,
    )
    image = load_script("build-iso")
    files = {
        path.relative_to(esp).as_posix(): path.read_bytes()
        for path in esp.rglob("*")
        if path.is_file()
    }
    iso = directory / "pythos-native-terminal.iso"
    iso.write_bytes(image.build_iso_bytes(image.build_esp_image(files), files))
    return iso


def wait_marker(tail, process, marker, start=0):
    deadline = time.monotonic() + 25
    while time.monotonic() < deadline:
        tail.poll()
        try:
            return tail.lines.index(marker, start) + 1
        except ValueError:
            if process.poll() is not None:
                break
            time.sleep(0.025)
    raise AssertionError(f"Expected {marker!r} after line {start}. See {tail.path}")


def reply_pixels(runner, path):
    runner.request_screendump(path)
    magic, size, intensity, pixels = path.read_bytes().split(b"\n", 3)
    width, height = map(int, size.split())
    assert magic == b"P6" and intensity == b"255" and height >= 164, path
    assert len(pixels) == width * height * 3, path
    return pixels[136 * width * 3 : 164 * width * 3]


def exercise(iso, directory):
    serial = directory / "terminal.serial.log"
    output = directory / "terminal.runner.log"
    stop = directory / "terminal.stop"
    runner = load_script("run-qemu")
    command = [
        sys.executable, "-B", "scripts/run-qemu.py",
        "--iso", str(iso), "--no-virtio-blk", "--no-audio-device",
        "--xhci", "--usb-keyboard", "--display", "none",
        "--serial-log", str(serial), "--interrupt-file", str(stop),
        "--timeout", "90", "--success-marker", PREFIX + "EXIT", "--require-debug-exit",
    ]
    print("Booting the terminal with one USB keyboard and optical media", flush=True)
    with output.open("x", encoding="utf-8") as stream:
        process = subprocess.Popen(command, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
        tail = SerialTail(serial, AcceptanceTimeline())
        try:
            cursor = wait_marker(tail, process, PREFIX + "READY")
            empty = reply_pixels(runner, directory / "ready.ppm")

            def key(qcode, marker):
                nonlocal cursor
                launcher_click.press_qcode_keys([qcode])
                cursor = wait_marker(tail, process, PREFIX + marker, cursor)

            for qcode, length in zip(("h", "e", "l", "l", "backspace", "p"), (1, 2, 3, 4, 3, 4)):
                key(qcode, f"EDIT length:{length}")
            key("ret", "REPLY:HELP")
            help_row = reply_pixels(runner, directory / "help.ppm")

            for length, qcode in enumerate("status", start=1):
                key(qcode, f"EDIT length:{length}")
            key("ret", "REPLY:STATUS")
            status_row = reply_pixels(runner, directory / "status.ppm")

            key("z", "EDIT length:1")
            key("ret", "REPLY:UNKNOWN")
            unknown_row = reply_pixels(runner, directory / "unknown.ppm")
            assert len({empty, help_row, status_row, unknown_row}) == 4

            # QEMU owns the release even when Escape immediately exits the guest.
            runner.run_qmp_commands(({
                "execute": "send-key",
                "arguments": {"keys": [{"type": "qcode", "data": "esc"}], "hold-time": 50},
            },))
            wait_marker(tail, process, PREFIX + "EXIT", cursor)
            assert process.wait(timeout=15) == 0, output
            assert output.read_text(encoding="utf-8").splitlines().count("QEMU_OUTCOME success") == 1
            tail.poll()
            lines = tail.lines
            selected = [
                line for line in lines if line in (USER_RETURN, *USB_HANDOFF) or line.startswith((
                    PREFIX + "BOOT", PREFIX + "READY", PREFIX + "REPLY", PREFIX + "EXIT",
                    "PYTHOS:WORLD:USB_KEYBOARD_READY", "PYTHOS:WORLD:USB_QUIESCED",
                ))
            ]
            assert selected == [
                PREFIX + "BOOT",
                *USB_HANDOFF,
                "PYTHOS:WORLD:USB_KEYBOARD_READY",
                PREFIX + "READY",
                USER_RETURN, PREFIX + "REPLY:HELP",
                USER_RETURN, PREFIX + "REPLY:STATUS",
                USER_RETURN, PREFIX + "REPLY:UNKNOWN",
                "PYTHOS:WORLD:USB_QUIESCED",
                PREFIX + "EXIT",
            ], serial
            assert lines.index("PYTHOS:LOADER:EXIT_BOOT_SERVICES_OK") < lines.index(PREFIX + "BOOT")
            assert "PYTHOS:PANIC" not in lines
            assert not any(line.startswith(("PYTHOS:NVME:", "PYTHOS:VAULT:")) for line in lines)
        finally:
            if process.poll() is None:
                stop.touch(exist_ok=True)
                process.wait(timeout=25)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--hardware-iso", type=Path, metavar="NEW_DIRECTORY")
    args = parser.parse_args()
    if args.hardware_iso is not None:
        print(build(args.hardware_iso.resolve(), emulated=False), flush=True)
        return
    directory = TARGET / f"proof-{uuid4().hex[:8]}"
    print(f"Native terminal evidence in {directory}", flush=True)
    iso = build(directory, emulated=True)
    exercise(iso, directory)
    print("PYTHOS_NATIVE_TERMINAL_OK", flush=True)


if __name__ == "__main__":
    main()
