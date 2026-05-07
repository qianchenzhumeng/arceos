use axplat::console::ConsoleIf;
use core::fmt::Write;

/// The maximum number of bytes that can be read at once.
const MAX_RW_SIZE: usize = 256;

struct ConsoleIfImpl;

pub fn try_write_bytes(bytes: &[u8]) -> usize {
    let mut uart = dw_apb_uart::DW8250::new(crate::config::devices::UART_PADDR);
    uart.set_ier(false);
    bytes.iter().for_each(|x| {
        if *x == b'\n' {
            uart.putchar(b'\r');
            uart.putchar(*x)
        } else {
            uart.putchar(*x)
        }
    });
    bytes.len()
}

#[impl_interface]
impl ConsoleIf for ConsoleIfImpl {
    /// Writes given bytes to the console.
    fn write_bytes(bytes: &[u8]) {
        let mut write_len = 0;
        let mut buf = [0; MAX_RW_SIZE];
        while write_len < bytes.len() {
            let n = buf.len().min(bytes.len() - write_len);
            if n == 0 {
                break;
            }
            // `bytes` can be from user space, copy it into a kernel buffer
            // to correctly use `virt_to_phys`.
            buf[..n].copy_from_slice(&bytes[write_len..write_len + n]);
            write_len += try_write_bytes(&buf[..n]);
        }
    }

    /// Reads bytes from the console into the given mutable slice.
    ///
    /// Returns the number of bytes read.
    fn read_bytes(bytes: &mut [u8]) -> usize {
        todo!()
    }
}
