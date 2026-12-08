# Vendored regression corpus

These files are unmodified real-world Rust source, copied from the local Cargo
registry. Each directory includes its upstream MIT and Apache-2.0 licenses.
They are test inputs, not compiled or linked into the formatter.

- ash 0.38.0+1.3.281, `src/extensions/ext/mesh_shader.rs`, Vulkan mesh-shader
  wrappers. [Pinned upstream source](https://github.com/ash-rs/ash/blob/b724b78dac8d83879ed7a1aad2b91bb9f2beb5cf/ash/src/extensions/ext/mesh_shader.rs).
- allocator-api2 0.2.22, `src/stable/vec/set_len_on_drop.rs`, vector length
  guard. [Pinned upstream source](https://github.com/zakarumych/allocator-api2/blob/e5f95eb0f8ec7569c816d01bd9a4bb1415fb995e/src/stable/vec/set_len_on_drop.rs).

Tests run default, systems, compact and preserve with the backend disabled,
checking token preservation and a formatting fixed point. This is a small initial
corpus, not a claim that the complete upstream projects have been validated.
