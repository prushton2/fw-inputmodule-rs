# fwinputmodule
A Rust wrapper for the Framework 16 input modules. Currently the only supported module is the LED matrix.
Read the documentation [here](https://prushton2.github.io/fw-inputmodule-rs)

# Installation
In Cargo.toml, paste
```no-check
fwinputmodule = { git="https://github.com/prushton2/fw-inputmodule-rs", package="fwinputmodule" }
```

# LED Matrix
There are two structs for interacting with the LED matrix, [SimpleMatrix](crate::led_matrix::SimpleMatrix) and [PFrameMatrix](crate::led_matrix::PFrameMatrix).

## SimpleMatrix
[SimpleMatrix](crate::led_matrix::SimpleMatrix) is a simple and easy interface for writing to the LED matrix.

To acquire a [SimpleMatrix](crate::led_matrix::SimpleMatrix), call [discover](crate::led_matrix::discover) with the [SimpleMatrix](crate::led_matrix::SimpleMatrix) as a generic
```no_run
use fwinputmodule::led_matrix::{discover, SimpleMatrix};

// Must be mut!
let mut matrices: Vec<SimpleMatrix> = discover::<SimpleMatrix>();

let matrix = &mut matrices[0];
```

To write to the module, call [write_buffer](crate::led_matrix::SimpleMatrix::write_buffer)
```no_run
use fwinputmodule::led_matrix::{discover, SimpleMatrix};
let mut matrices: Vec<SimpleMatrix> = discover::<SimpleMatrix>();
let matrix = &mut matrices[0];

// Turn column 2 row 3 on full brightness
matrix.write_buffer(2, 3, 255); 
// Turn column 2 row 1 off
matrix.write_buffer(2, 1, 0); 
```

To push the changes, stage and then flush the buffer.
```no_run
use fwinputmodule::led_matrix::{discover, SimpleMatrix};
let mut matrices: Vec<SimpleMatrix> = discover::<SimpleMatrix>();
let matrix = &mut matrices[0];

// Stage all columns
matrix.stage_cols();
// Write the new buffer to the led matrix
matrix.flush_buffer();
```

If instead of calling [stage_cols](crate::led_matrix::SimpleMatrix::stage_cols) you want to manually stage a single column, call [stage_col](crate::led_matrix::SimpleMatrix::stage_col) instead.
```no_run
use fwinputmodule::led_matrix::{discover, SimpleMatrix};
let mut matrices: Vec<SimpleMatrix> = discover::<SimpleMatrix>();
let matrix = &mut matrices[0];

// Only stage the third column
matrix.stage_col(2);
```
If you plan on taking advantage of only staging columns that were changed, the PFrameMatrix object handles this automatically.

If you care more about write speed than brightness, you can call [draw_bw](crate::led_matrix::SimpleMatrix::draw_bw)
```no_run
use fwinputmodule::led_matrix::{discover, SimpleMatrix};
let mut matrices: Vec<SimpleMatrix> = discover::<SimpleMatrix>();
let matrix = &mut matrices[0];

// Each LED will be the same brightness, but this is super fast!
matrix.draw_bw();
```
This command will write either `on` or `off` to each pixel, depending on if the brightness in the buffer is above or below 128. The LED will either be on or off, with no customizable brightness.

## PFrameMatrix
[PFrameMatrix](crate::led_matrix::PFrameMatrix) is a slightly optimized version of the simple matrix, only sending changed columns at the cost of slightly more memory usage.

To acquire a PFrameMatrix object, call [discover](crate::led_matrix::discover) with the [PFrameMatrix](crate::led_matrix::PFrameMatrix) as a generic.
```no_run
use fwinputmodule::led_matrix::{discover, PFrameMatrix};

// Must be mut!
let mut matrices: Vec<PFrameMatrix> = discover::<PFrameMatrix>();

let matrix = &mut matrices[0];
```

To write to the module, call [write_buffer](crate::led_matrix::PFrameMatrix::write_buffer)
```no_run
use fwinputmodule::led_matrix::{discover, PFrameMatrix};
let mut matrices: Vec<PFrameMatrix> = discover::<PFrameMatrix>();
let matrix = &mut matrices[0];

// Turn column 2 row 3 on full brightness
matrix.write_buffer(2, 3, Some(255)); 
// Turn column 1 row 1 off
matrix.write_buffer(1, 1, Some(0)); 
```

Passing a `None` will instead remove the change, signaling that this specific LED does not need to be updated.

```no_run
use fwinputmodule::led_matrix::{discover, PFrameMatrix};
let mut matrices: Vec<PFrameMatrix> = discover::<PFrameMatrix>();
let matrix = &mut matrices[0];

// We don't want to update row 0 column 0 on the next stage, leave it as is
matrix.write_buffer(0, 0, None); 
```

To push the changes to the matrix, call [stage_changes](crate::led_matrix::PFrameMatrix::stage_changes) and then [flush_buffer](crate::led_matrix::PFrameMatrix::flush_buffer)
```no_run
use fwinputmodule::led_matrix::{discover, PFrameMatrix};
let mut matrices: Vec<PFrameMatrix> = discover::<PFrameMatrix>();
let matrix = &mut matrices[0];

// Any columns that contain a new brightness will be staged
matrix.stage_changes();
// Write the new buffer to the led matrix
matrix.flush_buffer();
```
