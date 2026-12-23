# 0004. The kernel: fully preemptible, not yet PREEMPT_RT

## Asked
Deterministic scheduling for real-time work. Low latency, low buffers.

## Decision
Linux 6.18 (long-term), built by us: fully preemptible, a 1000 Hz clock, threaded interrupts, and MIDI 2.0 through to the sequencer, which NixOS's own build leaves out. The processor is kept at full readiness.

`realtime = true` in `system/kernel-package.nix` makes it PREEMPT_RT, where the kernel's own locks give way to sound too. It isn't on, because Linux 6.18 (and 7.3) switches **Intel graphics** off when it is, and most laptops have them. Nothing worse is a value (0001).

## What it costs
The worst case is a little longer than PREEMPT_RT's. Laptops use more power and run warmer.

## Later
The real-time project's own patches bring Intel graphics back under PREEMPT_RT. With them, it can be the default.
