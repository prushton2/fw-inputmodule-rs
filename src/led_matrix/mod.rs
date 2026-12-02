use crate::InputmoduleCommand;

pub mod pframe;
pub mod simple;

pub use pframe::PFrameMatrix;
pub use simple::SimpleMatrix;

/// Columns in a Framework 16 LED Matrix Module
pub const COLS: usize = 9;
/// Rows in a Framework 16 LED Matrix Module
pub const ROWS: usize = 34;

pub trait LedMatrix {
    fn from_device_label(device_label: &str) -> Self;
    fn send_command(&mut self, cmd: InputmoduleCommand, params: &[u8]) -> std::io::Result<()>;
}

/// discover is used to discover LED Matrices on the machine and open a serial port to them. To decide which interface you want to use to manage the LED matrices, provide a struct that implements [LedMatrix] as the generic argument.
/// ```no_run
/// use fwinputmodule::led_matrix::{discover, SimpleMatrix};
/// let matrices = discover::<SimpleMatrix>();
/// ```
pub fn discover<T: LedMatrix>() -> Vec<T> {
    list_ports()
        .iter()
        .map(|e| T::from_device_label(e))
        .collect::<Vec<T>>()
}

/// List ports with an LED Matrix on them, without binding to any port. Useful for assigning matrices to different structs (e.g. one SimpleMatrix, one PFrameMatrix). To bind these to a device, import the trait [LedMatrix] and call [from_device_label](LedMatrix::from_device_label)
/// ```no_run
/// use fwinputmodule::led_matrix::{list_ports, LedMatrix, SimpleMatrix, PFrameMatrix};
/// let ports = list_ports();
/// let mut simple = SimpleMatrix::from_device_label(&ports[0]);
/// let mut pframe = PFrameMatrix::from_device_label(&ports[1]);
/// ```
pub fn list_ports() -> Vec<String> {
    serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .filter(|e| match &e.port_type {
            serialport::SerialPortType::UsbPort(port_info) => {
                port_info.vid == 0x32AC && port_info.pid == 0x0020
                // port_info.manufacturer == Some("Framework Computer Inc".to_owned())
                    // && port_info.product == Some("LED Matrix Input Module".to_owned())
            }
            _ => false,
        })
        .map(|e| e.port_name)
        .collect::<Vec<String>>()
}
