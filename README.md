# fw-inputmodule-rs
A Rust wrapper for the framework 16 input modules. Currently the only supported module is the LED matrix


# LED Matrix
There are two structs for interacting with the LED matrix.

## led_matrix::SimpleMatrix
`SimpleMatrix` is a simple and easy interface for writing to the LED matrix.

To acquire a `SimpleMatrix`, call discover with the `SimpleMatrix` as a generic
```rs
use fwinputmodule::led_matrix::{disocver, SimpleMatrix};

// Must be mut!
let mut matrices: Vec<SimpleMatrix> = discover<SimpleMatrix>();

let mut matrix = matrices[0];
```

To write to the module, call `write_buffer()`
```rs
// Turn column 2 row 3 on full brightness
matrix.write_buffer(2, 3, 255); 
// Turn column 1 row 1 off
matrix.write_buffer(2, 1, 0); 
```

To push the changes, stage and then flush the buffer.
```rs
// Any columns that are contain a new brightness will be staged
matrix.stage_changes();
// Write the new buffer to the led matrix
matrix.flush_buffer();
```

If instead of calling `stage_changes()` you want to manually stage a single column, call `stage_col` instead.
```rs
// Only stage the third column
matrix.stage_col(2);
```
If you plan on taking advantage of only staging columns that were changed, the PFrameMatrix object handles this automatically.

If you care more about write speed than brightness, you can call `draw_bw()`
```rs
// Each LED will be the same brightness, but this is super fast!
matrix.draw_bw();
```
This command will write either `on` or `off` to each pixel, depending on if the brightness in the buffer is above or below 128. The LED will either be on or off, with no customizable brightness.

## led_matrix::PFrameMatrix
`PFrameMatrix` is a slightly optimized version of the simple matrix, only sending changed colums at the cost of slightly more memory usage.

To acquire a PFrameMatrix object, call discover with the `PFrameMatrix` as a generic.
```rs
use fwinputmodule::led_matrix::{disocver, PFrameMatrix};

// Must be mut!
let mut matrices: Vec<PFrameMatrix> = discover<PFrameMatrix>();

let mut matrix = matrices[0];
```

To write to the module, call `write_buffer()`
```rs
// Turn column 2 row 3 on full brightness
matrix.write_buffer(2, 3, Some(255)); 
// Turn column 1 row 1 off
matrix.write_buffer(1, 1, Some(0)); 
```

Passing a `None` will instead remove the change, signaling that this specific LED does not need to be updated.

```rs
// We dont want to update row 1 column 1 on the next stage, leave it as is
matrix.write_buffer(0, 0, None); 
```

To push the changes to the matrix, call `stage_changes()` and then `flush_changes()`
```rs
// Any columns that are contain a new brightness will be staged
matrix.stage_changes();
// Write the new buffer to the led matrix
matrix.flush_buffer();
```
