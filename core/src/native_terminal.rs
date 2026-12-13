//! Standalone terminal presentation and USB input for the ADR 0122 proof.

use core::arch::asm;
use pythos_shared::{
    boot_protocol::PythBootInfo,
    native_terminal::{LINE_LEN, PRINCIPAL, REPLY_LEN, Reply},
    session_input_abi::{
        KEY_A, KEY_BACKSPACE, KEY_DIGIT0, KEY_DIGIT9, KEY_ENTER, KEY_ESCAPE, KEY_SPACE, KEY_Z,
        SESSION_INPUT_FLAG_GAP_BEFORE, SESSION_INPUT_KIND_KEY_DOWN, SESSION_INPUT_SOURCE_KEYBOARD,
    },
};

use crate::{
    architecture::x86_64::{interrupts, timer},
    framebuffer,
    memory::{
        physical::PhysicalMemory,
        r#virtual::{KernelAddressSpace, KernelAddressSpaceBuildOptions},
    },
    proof_worker::ProofWorker,
    serial,
    service_identity::{ServiceId, ServiceIdentityTable},
    session_input, syscall,
    tasks::TaskId,
    usb_boot_keyboard::BootKeyboard,
    usb_keyboard::{UsbKeyboard, UsbLocation},
    user_stacks,
};

type Worker = ProofWorker<LINE_LEN, REPLY_LEN>;
const EMULATED: bool = cfg!(feature = "native-terminal-qemu");

pub(crate) fn run(boot: &PythBootInfo, memory: &mut PhysicalMemory) -> ! {
    serial::write_line("PYTHOS:TERMINAL:BOOT");
    let result = run_session(boot, memory).and_then(|()| {
        framebuffer::render_hardware_probe_lines(
            &boot.framebuffer,
            &[
                "PythOS terminal",
                "USB keyboard released",
                "Restart to return",
            ],
        )
        .map_err(|_| "TERMINAL_DISPLAY")
    });
    if let Err(code) = result {
        let _ = framebuffer::render_hardware_probe_lines(
            &boot.framebuffer,
            &["PythOS terminal stopped", code],
        );
        serial::write_str("PYTHOS:TERMINAL:ERROR:");
        serial::write_line(code);
        serial::write_line("PYTHOS:PANIC");
    } else {
        serial::write_line("PYTHOS:TERMINAL:EXIT");
    }

    #[cfg(feature = "native-terminal-qemu")]
    {
        if result.is_ok() {
            crate::qemu_exit::success();
        }
        crate::qemu_exit::panic();
    }
    #[cfg(not(feature = "native-terminal-qemu"))]
    loop {
        // SAFETY: the terminal session has returned and the keyboard ownership
        // path has quiesced or denied the controller. Halt this boot CPU with
        // interrupts disabled. The instructions take no memory operands.
        unsafe { asm!("cli", "hlt", options(nomem, nostack)) };
    }
}

fn run_session(boot: &PythBootInfo, memory: &mut PhysicalMemory) -> Result<(), &'static str> {
    interrupts::initialize().map_err(|_| "INTERRUPTS")?;
    let usb = UsbLocation::discover(EMULATED)?;
    let mut identities = ServiceIdentityTable::new();
    let holder = identities
        .register_task(TaskId::new(1))
        .map_err(|_| "TERMINAL_IDENTITY")?;
    let worker = Worker::prepare(boot, memory, holder, b"native-terminal.elf", PRINCIPAL)?;
    let kernel = KernelAddressSpace::build(
        memory,
        boot,
        KernelAddressSpaceBuildOptions {
            xhci_mmio: Some(usb.mapping()),
            ..KernelAddressSpaceBuildOptions::new()
        },
    )
    .map_err(|_| "KERNEL_ROOT")?;
    // SAFETY: the new root maps this CPU's kernel stack, interrupt handlers,
    // framebuffer, and admitted device span. No worker or USB producer is
    // active during the switch.
    unsafe { kernel.activate() };
    kernel.validate_active(boot).map_err(|_| "KERNEL_MAPPING")?;
    syscall::initialize();
    user_stacks::initialize().map_err(|_| "USER_STACKS")?;
    session_input::bind_session_consumer_quiescent(holder).map_err(|_| "INPUT_BIND")?;
    let clock = timer::initialize();
    // SAFETY: the PIT startup had permission to enable interrupts on the
    // active kernel root. Restore IF clear before device ownership and the
    // retained input loop. CLI has no pointer or mapping requirements.
    unsafe { asm!("cli", options(nomem, nostack)) };
    clock.map_err(|_| "TERMINAL_TIMER")?;
    usb.with_keyboard(BootKeyboard::text(), |keyboard| {
        terminal_loop(boot, &kernel, holder, &worker, keyboard)
    })
}

struct Terminal {
    line: [u8; LINE_LEN],
    length: usize,
    reply: &'static str,
    discard_line: bool,
}

impl Terminal {
    fn clear_line(&mut self) {
        self.line.fill(0);
        self.length = 0;
    }

    fn discard(&mut self, reason: &'static str) {
        self.clear_line();
        self.reply = reason;
        self.discard_line = true;
    }

    fn present(&self, boot: &PythBootInfo) -> Result<(), &'static str> {
        let line = core::str::from_utf8(&self.line[..self.length])
            .map_err(|_| "TERMINAL_INPUT_ENCODING")?;
        // SAFETY: the terminal runs on the retained kernel root with IF
        // clear. Only the initialized PIT fires while drawing. Its handler
        // cannot access this borrowed line or the framebuffer.
        unsafe {
            interrupts::with_input_interrupts(|| {
                framebuffer::render_hardware_probe_lines(
                    &boot.framebuffer,
                    &[
                        "PythOS terminal",
                        "Type help and press Enter",
                        line,
                        self.reply,
                    ],
                )
            })
        }
        .map_err(|_| "TERMINAL_DISPLAY")
    }

    fn edit(&mut self, key: u16) -> bool {
        let byte = match key {
            KEY_BACKSPACE if self.length > 0 => {
                self.length -= 1;
                self.line[self.length] = 0;
                return true;
            }
            KEY_A..=KEY_Z => b'a' + (key - KEY_A) as u8,
            KEY_DIGIT0..=KEY_DIGIT9 => b'0' + (key - KEY_DIGIT0) as u8,
            KEY_SPACE => b' ',
            _ => return false,
        };
        if let Some(slot) = self.line.get_mut(self.length) {
            *slot = byte;
            self.length += 1;
        } else {
            self.discard("Line too long. Press Enter.");
        }
        true
    }
}

fn terminal_loop(
    boot: &PythBootInfo,
    kernel: &KernelAddressSpace,
    holder: ServiceId,
    worker: &Worker,
    keyboard: &mut UsbKeyboard,
) -> Result<(), &'static str> {
    let mut terminal = Terminal {
        line: [0; LINE_LEN],
        length: 0,
        reply: "USB keyboard connected",
        discard_line: false,
    };
    terminal.present(boot)?;
    serial::write_line("PYTHOS:TERMINAL:READY");

    loop {
        keyboard.poll()?;
        let Some(event) = session_input::try_read_session(holder).map_err(|_| "INPUT_READ")? else {
            // SAFETY: this is the bound consumer on its active kernel stack
            // with IF clear and the PIT handler installed. The timer wakes
            // the session for its next bounded USB poll.
            unsafe { interrupts::enable_halt_disable() };
            continue;
        };
        if event.flags & SESSION_INPUT_FLAG_GAP_BEFORE != 0 {
            terminal.discard("Input interrupted. Press Enter.");
            terminal.present(boot)?;
        }
        if event.kind != SESSION_INPUT_KIND_KEY_DOWN
            || event.source != SESSION_INPUT_SOURCE_KEYBOARD
        {
            continue;
        }
        let Ok(key) = u16::try_from(event.value0) else {
            continue;
        };
        if key == KEY_ESCAPE {
            return Ok(());
        }
        if terminal.discard_line {
            if key == KEY_ENTER {
                terminal.discard_line = false;
                terminal.reply = "Enter a request";
                terminal.present(boot)?;
            }
            continue;
        }
        if key == KEY_ENTER && terminal.length != 0 {
            let reply =
                Reply::decode(&worker.exchange(kernel, &terminal.line)?).ok_or("TERMINAL_REPLY")?;
            let (message, marker) = match reply {
                Reply::Help => (
                    "Available requests  help  status",
                    "PYTHOS:TERMINAL:REPLY:HELP",
                ),
                Reply::Status => (
                    "PythCore and USB keyboard ready",
                    "PYTHOS:TERMINAL:REPLY:STATUS",
                ),
                Reply::Unknown => (
                    "Unknown request. Type help.",
                    "PYTHOS:TERMINAL:REPLY:UNKNOWN",
                ),
            };
            terminal.clear_line();
            terminal.reply = message;
            terminal.present(boot)?;
            serial::write_line(marker);
        } else if terminal.edit(key) {
            terminal.present(boot)?;
            serial::write_str("PYTHOS:TERMINAL:EDIT length:");
            serial::write_dec_u64_value(terminal.length as u64);
            serial::write_line("");
        }
    }
}
