# 0004. The kernel: real-time (PREEMPT_RT)

## Asked
Deterministic scheduling for real-time work. Low latency, low buffers.

## Decision
Linux 6.18 (long-term), built by us, with PREEMPT_RT: even the kernel's own locks give way to sound, so the longest it can be kept waiting is short and known. A 1000 Hz clock, and MIDI 2.0 through to the sequencer, which NixOS's own build leaves out. The processor is kept at full readiness.

Linux 6.18 switches **Intel graphics** off when it's real-time, and most laptops have them. The real-time project's changes to that driver bring them back: one patch, `system/intel-graphics-realtime.patch`, read through before it was taken. CachyOS gathers it, for its own real-time kernels.

## What it costs
- Everything else is a little slower, by a few in the hundred, for sound to be on time.
- A new kernel version needs its own version of the patch.
- Laptops use more power and run warmer.
- Nvidia's own driver doesn't support real-time kernels. Nvidia cards use the open one (NVK).

## If it goes wrong
`realtime = false` in `system/kernel-package.nix` makes the ordinary, fully preemptible kernel.
