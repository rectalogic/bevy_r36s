# R36S Experiments

Experiments with Bevy on an R36S Rockchip RK3326 with Mali-G31 MP2 GPU.

[Arch R](https://github.com/archr-linux/Arch-R/releases) uses Wayland,
so with Bevy 0.20.1 we just need a patched `wgpu-hal` that fixes https://github.com/gfx-rs/wgpu/issues/10263
