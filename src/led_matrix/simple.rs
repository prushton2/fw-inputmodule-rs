use std::time::Duration;

use serialport::SerialPort;

use crate::{
    InputmoduleCommand,
    led_matrix::{COLS, LedMatrix, ROWS},
};

pub struct SimpleMatrix {
    port: Box<dyn SerialPort>,
    framebuffer: [[u8; ROWS]; COLS],
}

impl SimpleMatrix {
    /// Write a single pixel to the buffer, providing the column, row, and the desired brightness of the pixel. This will write to the internal buffer, and won't be visible until staging and flushing the buffer
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, SimpleMatrix};
    /// let mut matrices = discover::<SimpleMatrix>();
    /// matrices[0].write_buffer(8, 20, 221);
    /// ```
    pub fn write_buffer(&mut self, col: usize, row: usize, brightness: u8) {
        self.framebuffer[col][row] = brightness;
    }

    /// Write a 2d grid of brightnesses to the buffer. Provide the coordinates for the top left of the image, and the vector in row major order of values to write. Writing outside the bounds or with a jagged vector is supported, and will not panic.
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, SimpleMatrix};
    /// let mut matrices = discover::<SimpleMatrix>();
    ///
    /// let number_2 = vec![
    ///     vec![255, 255, 255],
    ///     vec![  0,   0, 255],
    ///     vec![255, 255, 255],
    ///     vec![255,   0,   0],
    ///     vec![255, 255, 255],
    /// ];
    ///
    /// matrices[0].write_2d(6, 29, &number_2); // put the number 2 in the bottom right corner
    /// matrices[0].stage_cols();
    /// matrices[0].flush_buffer();
    /// ```
    pub fn write_2d(&mut self, top_left_col: usize, top_left_row: usize, grid: &[Vec<u8>]) {
        #[allow(clippy::needless_range_loop)]
        for row in 0..grid.len() {
            #[allow(clippy::needless_range_loop)]
            for col in 0..grid[row].len() {
                if top_left_col + col < COLS && top_left_row + row < ROWS {
                    self.framebuffer[top_left_col + col][top_left_row + row] = grid[row][col];
                }
            }
        }
    }

    /// Clear the buffer by turning off all LEDs. This will write to the internal buffer, and won't be visible until staging and flushing the buffer.
    pub fn clear_buffer(&mut self) {
        self.fill_buffer(0);
    }

    /// Fill the buffer with a set brightness. This will write to the internal buffer, and won't be visible until staging and flushing the buffer.
    pub fn fill_buffer(&mut self, brightness: u8) {
        self.framebuffer = [[brightness; ROWS]; COLS];
    }

    /// Stage a single column, allowing it to be flushed to the LED matrix on the next call to [flush_buffer](Self::flush_buffer). This is useful to help prevent writing no new information to the LED matrix. If you can't be certain which columns have changed, use [stage_cols](Self::stage_cols). If you plan to only use this function, check out [PFrameMatrix](super::PFrameMatrix)
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, SimpleMatrix};
    /// let mut matrices = discover::<SimpleMatrix>();
    /// matrices[0].write_buffer(8, 20, 221);
    /// matrices[0].stage_col(8);
    /// matrices[0].flush_buffer();
    /// ```
    pub fn stage_col(&mut self, col: usize) {
        // StageCol: [column_index, 34 brightness bytes for that column]
        let mut params = Vec::with_capacity(1 + ROWS);
        params.push(col as u8);
        params.extend_from_slice(&self.framebuffer[col]);
        let _ = self.send_command(InputmoduleCommand::StageCol, &params);
    }

    /// Stage all columns to the LED Matrix. This function doesn't check if columns have been modified before staging. If you need this functionality, consider using [PFrameMatrix](super::PFrameMatrix)
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, SimpleMatrix};
    /// let mut matrices = discover::<SimpleMatrix>();
    /// matrices[0].write_buffer(8, 20, 221);
    /// matrices[0].write_buffer(2, 22, 221);
    /// matrices[0].stage_cols();
    /// matrices[0].flush_buffer();
    /// ```
    pub fn stage_cols(&mut self) {
        for col in 0..COLS {
            self.stage_col(col);
        }
    }

    /// Render all staged changes to the LED Matrix.
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, SimpleMatrix};
    /// let mut matrices = discover::<SimpleMatrix>();
    /// matrices[0].write_buffer(8, 20, 221);
    /// matrices[0].write_buffer(2, 22, 221);
    /// matrices[0].stage_cols();
    /// matrices[0].flush_buffer();
    /// ```
    pub fn flush_buffer(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.send_command(InputmoduleCommand::FlushCols, &[])
            .map_err(|e| e.into())
    }

    /// This function will write either `on` or `off` to each LED, and replace both [stage_cols](Self::stage_cols) and [flush_buffer](Self::flush_buffer). Whether a bit is on or off depends on the brightness in the buffer when the function is called. A brightness less than 128 turns the LED off, while 128 or greater turns the LED on. This is a good method to call when you need a fast refresh rate on the LED Matrix and are willing to sacrifice per LED brightness.
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, SimpleMatrix};
    /// let mut matrices = discover::<SimpleMatrix>();
    /// matrices[0].write_buffer(8, 20, 127); // this will be off
    /// matrices[0].write_buffer(2, 22, 221); // this will be on
    /// matrices[0].draw_bw();
    /// ```
    pub fn draw_bw(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.draw_bw_threshold(128)
    }

    /// Operates the same as [draw_bw](Self::draw_bw), except allowing the caller to decide the threshold
    /// ```no_run
    /// use fwinputmodule::led_matrix::{discover, SimpleMatrix};
    /// let mut matrices = discover::<SimpleMatrix>();
    /// matrices[0].write_buffer(8, 20, 127); // this will be on
    /// matrices[0].write_buffer(2, 22, 221); // this will also be on
    /// matrices[0].draw_bw_threshold(32);
    /// ```
    pub fn draw_bw_threshold(&mut self, threshold: u8) -> Result<(), Box<dyn std::error::Error>> {
        let mut bytes: Vec<u8> = Vec::with_capacity((ROWS * COLS).div_ceil(8));
        let mut byte: u8 = 0;
        let mut nbits: u32 = 0;

        for y in 0..ROWS {
            for x in 0..COLS {
                let px = self.framebuffer[x][y]; // [col][row]

                byte = (byte >> 1) | (u8::from(px >= threshold) << 7);
                nbits += 1;

                if nbits == 8 {
                    bytes.push(byte);
                    byte = 0;
                    nbits = 0;
                }
            }
        }

        if nbits > 0 {
            bytes.push(byte >> (8 - nbits))
        }

        while bytes.len() < 39 {
            bytes.push(0);
        }

        self.send_command(InputmoduleCommand::DrawBW, &bytes)
            .map_err(|e| e.into())
    }
}

impl LedMatrix for SimpleMatrix {
    fn from_device_label(device_label: &str) -> Self {
        let port = serialport::new(device_label, 115_200)
            .timeout(Duration::from_millis(500))
            .open()
            .expect("failed to open port");
        Self {
            port,
            framebuffer: [[0; ROWS]; COLS],
        }
    }

    fn send_command(&mut self, cmd: InputmoduleCommand, params: &[u8]) -> std::io::Result<()> {
        let mut buf = vec![0x32, 0xAC, cmd.into()];
        buf.extend_from_slice(params);
        self.port.write_all(&buf)
    }
}
