use std::time::Duration;

use serialport::SerialPort;

use crate::{
    InputmoduleCommand,
    led_matrix::{COLS, LedMatrix, ROWS},
};

pub struct PFrameMatrix {
    port: Box<dyn SerialPort>,
    framebuffer: [[Option<u8>; ROWS]; COLS],
    display: [[u8; ROWS]; COLS],
}

impl PFrameMatrix {
    /// Write a desired LED state to the internal buffer. Any Some(u8) value will signal the [stage_changes](Self::stage_changes) function that the u8 provided will be the new pixel value. Providing a None will signal that the pixel should not be updated. This will write to the internal buffer, and won't be visible until staging and flushing the buffer.
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, PFrameMatrix};
    /// let mut matrices = discover::<PFrameMatrix>();
    /// matrices[0].write_buffer(2, 3, Some(255)); // turn on all the way
    /// matrices[0].write_buffer(2, 3, None); // Actually don't do that, leave the LED as is
    /// matrices[0].write_buffer(2, 2, Some(128)); // turn on halfway
    /// ```
    pub fn write_buffer(&mut self, col: usize, row: usize, brightness: Option<u8>) {
        self.framebuffer[col][row] = brightness;
    }
    
    /// Acts the same as [write_buffer](Self::write_buffer), however it writes to the entire buffer instead of one LED. This will write to the internal buffer, and won't be visible until staging and flushing the buffer.
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, PFrameMatrix};
    /// let mut matrices = discover::<PFrameMatrix>();
    /// matrices[0].fill_buffer(Some(22)); // set a dim background
    /// matrices[0].write_buffer(2, 2, Some(128)); // turn on halfway
    /// ```
    pub fn fill_buffer(&mut self, value: Option<u8>) {
        self.framebuffer = [[value; ROWS]; COLS];
    }

    /// Send all changed columns to the LED Matrix and clear the object's memory of which LEDs to update. It is recommended to follow this function with a call to [flush_buffer](Self::flush_buffer) to ensure that all changes are visible on the LED matrix
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, PFrameMatrix};
    /// let mut matrices = discover::<PFrameMatrix>();
    /// matrices[0].fill_buffer(Some(22)); // set a dim background
    /// matrices[0].stage_changes();
    /// ```
    pub fn stage_changes(&mut self) {
        for i in 0..COLS {
            self.stage_col_if_changed(i);
        }
    }

    fn stage_col_if_changed(&mut self, column: usize) {
        let mut col = self.display[column];
        let mut changed = false;

        for (i, e) in col.iter_mut().enumerate().take(ROWS) {
            if let Some(new_value) = self.framebuffer[column][i]
                && new_value != *e
            {
                changed = true;
                *e = new_value;
            }
        }

        if changed {
            let mut params = Vec::with_capacity(1 + ROWS);

            params.push(column as u8);
            params.extend_from_slice(&col);

            let _ = self.send_command(InputmoduleCommand::StageCol, &params);

            // update the state of the frame
            self.display[column] = col;
            self.framebuffer[column] = [None; ROWS];
        }
    }

    /// Flushes any staged changes to the LED matrix. Repeated calls will not yield any unexpected behavior.
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, PFrameMatrix};
    /// let mut matrices = discover::<PFrameMatrix>();
    /// matrices[0].fill_buffer(Some(22)); // set a dim background
    /// matrices[0].stage_changes();
    /// matrices[0].flush_buffer(); // It's visible on the LED matrix!
    /// ```
    pub fn flush_buffer(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self
            .send_command(InputmoduleCommand::FlushCols, &[])
            .map_err(|e| e.into())
    }
}

impl LedMatrix for PFrameMatrix {
    fn from_device_label(device_label: &str) -> Self {
        let port = serialport::new(device_label, 115_200)
            .timeout(Duration::from_millis(500))
            .open()
            .expect("failed to open port. Do you have the correct permissions?");
        Self {
            port,
            framebuffer: [[None; ROWS]; COLS],
            display: [[0; ROWS]; COLS],
        }
    }

    fn send_command(&mut self, cmd: InputmoduleCommand, params: &[u8]) -> std::io::Result<()> {
        let mut buf = vec![0x32, 0xAC, cmd.into()];
        buf.extend_from_slice(params);
        self.port.write_all(&buf)
    }
}
