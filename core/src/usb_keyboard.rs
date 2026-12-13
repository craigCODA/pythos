//! Owns the selected xHCI controller for one native input session.

use crate::{
    architecture::x86_64::interrupts,
    block_device::{disable_pci_message_interrupts, read_config_u32, write_pci_config_word},
    memory::r#virtual::{PhysicalDeviceMapping, translate_active_address},
    serial, session_input,
    usb_boot_keyboard::BootKeyboard,
    usb_xhci_driver::{
        XHCI_DRIVER_MMIO_LEN, XhciBootKeyboard, claim_keyboard_controller, stop_keyboard_controller,
    },
    usb_xhci_probe::{self, UsbController, UsbControllerKind},
};

const PCI_COMMAND: u8 = 4;
const MEMORY_SPACE: u16 = 1 << 1;
const BUS_MASTER: u16 = 1 << 2;
const DISABLE_INTX: u16 = 1 << 10;
const CONTROL_BITS: u16 = MEMORY_SPACE | BUS_MASTER | DISABLE_INTX;

pub(crate) struct UsbLocation {
    controller: UsbController,
    mapping: PhysicalDeviceMapping,
    emulated: bool,
}

impl UsbLocation {
    pub(crate) fn discover(emulated: bool) -> Result<Self, &'static str> {
        let report = usb_xhci_probe::run_probe();
        let mut candidates = (0..report.count())
            .filter_map(|index| report.controller_at(index))
            .filter(|controller| {
                controller.kind == UsbControllerKind::Xhci && matches(*controller, emulated)
            });
        let controller = candidates.next().ok_or("USB_KEYBOARD_CONTROLLER_ABSENT")?;
        if report.overflowed() || candidates.next().is_some() {
            return Err("USB_KEYBOARD_CONTROLLER_AMBIGUOUS");
        }
        let mapping =
            usb_xhci_probe::controller_mmio_mapping_with_len(controller, XHCI_DRIVER_MMIO_LEN)
                .map_err(|_| "USB_BAR0_MAPPING")?;
        Ok(Self {
            controller,
            mapping,
            emulated,
        })
    }

    pub(crate) fn mapping(&self) -> PhysicalDeviceMapping {
        self.mapping
    }

    /// Owns the boot keyboard on the retained kernel root after IDT, PIC
    /// and PIT setup with IF clear and other input producers disabled.
    /// The session returns on that root with IF clear for controller teardown.
    pub(crate) fn with_keyboard(
        self,
        decoder: BootKeyboard,
        run: impl FnOnce(&mut UsbKeyboard) -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        let (physical, virtual_base, length) = self.mapping;
        if translate_active_address(virtual_base).ok() != Some(physical)
            || translate_active_address(virtual_base + length - 1).ok()
                != Some(physical + length - 1)
        {
            return Err("USB_BAR0_MAPPING");
        }
        let controller = self.controller;
        let stopped = read_pci(controller, PCI_COMMAND) as u16 & !BUS_MASTER;
        let registers_only = stopped | MEMORY_SPACE | DISABLE_INTX;
        if !set_command(controller, registers_only) {
            return Err(self.restore(stopped, "USB_PCI_ENABLE"));
        }
        let registers = match usb_xhci_probe::snapshot_controller(controller) {
            Ok(registers) => registers,
            Err(_) => return Err(self.restore(stopped, "USB_REGISTER_LAYOUT")),
        };
        let start = || {
            disable_pci_message_interrupts(controller.bus, controller.device, controller.function)?;
            claim_keyboard_controller(registers)?;
            let (port, vendor, product) = if self.emulated {
                let ports =
                    usb_xhci_probe::read_port_status_from_mapped_window(virtual_base, registers)
                        .map_err(|_| "USB_PORT_LAYOUT")?;
                let port = (0..usize::from(ports.captured_ports))
                    .filter_map(|index| ports.port_at(index))
                    .find(|port| port.portsc & 1 != 0)
                    .map(|port| port.port_number)
                    .ok_or("USB_KEYBOARD_PORT_EMPTY")?;
                (port, 0x0627, 0x0001)
            } else {
                (3, 0x062a, 0x261b)
            };
            let driver = XhciBootKeyboard::start(registers, port, vendor, product, || {
                if !set_command(controller, registers_only | BUS_MASTER) {
                    return Err("USB_PCI_BUS_MASTER");
                }
                serial::write_line("PYTHOS:CORE:USB_XHCI_PROBE:XHCI_BUS_MASTER_ENABLED");
                Ok(())
            })?;
            serial::write_line("PYTHOS:WORLD:USB_KEYBOARD_READY");
            Ok(UsbKeyboard { driver, decoder })
        };
        // SAFETY: the native session owns the retained kernel root and
        // enters with IF clear. The installed PIT can advance driver
        // deadlines without accessing xHCI state. No input IRQ or proof
        // preemption is active and startup retains the root and IF.
        let startup = unsafe { interrupts::with_input_interrupts(start) };
        let result = startup.and_then(|mut keyboard| run(&mut keyboard));
        let halted = if read_pci(controller, PCI_COMMAND) as u16 & BUS_MASTER != 0 {
            // SAFETY: the input loop restores the retained kernel root and
            // IF-clear state before returning on every path. The enabled
            // PIT cannot touch the controller and preemption stays inactive.
            unsafe { interrupts::with_input_interrupts(|| stop_keyboard_controller(registers)) }
        } else {
            Ok(())
        };
        if !set_command(controller, stopped) {
            return Err("USB_PCI_QUIESCE");
        }
        halted?;
        serial::write_line("PYTHOS:WORLD:USB_QUIESCED");
        result
    }

    fn restore(&self, command: u16, failure: &'static str) -> &'static str {
        if set_command(self.controller, command) {
            failure
        } else {
            "USB_PCI_QUIESCE"
        }
    }
}

pub(crate) struct UsbKeyboard {
    driver: XhciBootKeyboard,
    decoder: BootKeyboard,
}

impl UsbKeyboard {
    /// Polls and publishes from the sole producer while PS/2 remains disabled.
    pub(crate) fn poll(&mut self) -> Result<(), &'static str> {
        if let Some(report) = self.driver.poll()? {
            self.decoder.update(&report, |event| {
                session_input::publish(event);
            });
        }
        Ok(())
    }
}

fn matches(controller: UsbController, emulated: bool) -> bool {
    if emulated {
        controller.vendor_id == 0x1b36 && controller.device_id == 0x000d
    } else {
        // The receiver is on HS03 of the AMD controller at function 3.
        controller.vendor_id == 0x1022
            && controller.device_id == 0x15e0
            && controller.function == 3
            && read_pci(controller, 0x2c) == 0x8619_103c
    }
}

fn read_pci(controller: UsbController, offset: u8) -> u32 {
    read_config_u32(
        controller.bus,
        controller.device,
        controller.function,
        offset,
    )
}

fn set_command(controller: UsbController, command: u16) -> bool {
    write_pci_config_word(
        controller.bus,
        controller.device,
        controller.function,
        PCI_COMMAND,
        command,
    );
    read_pci(controller, PCI_COMMAND) as u16 & CONTROL_BITS == command & CONTROL_BITS
}
