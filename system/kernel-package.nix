# KalibreOS's kernel: Linux 6.18 (long-term), built so that sound comes first.
#
# Fully preemptible, a 1000 Hz clock, and MIDI 2.0 all the way to the
# sequencer, which the stock kernel leaves out. It runs on every machine.
#
# PREEMPT_RT: even the kernel's own locks give way to sound. Linux 6.18 would
# switch Intel graphics (i915) off for that; the real-time project's changes to
# that driver bring them back (decision 0004). The patch is CachyOS's
# gathering of them: github.com/CachyOS/kernel-patches, 6.18/misc, at
# 54512f714f1a14813933fa7d3974fa47d09783ca. A new kernel needs its own.
{ linux_6_18, linuxPackagesFor, lib, realtime ? true }:
let
  inherit (lib.kernel) yes no freeform;
  inherit (lib) mkForce;
in
linuxPackagesFor (linux_6_18.override {
  ignoreConfigErrors = true;
  kernelPatches = linux_6_18.kernelPatches ++ lib.optional realtime { name = "intel-graphics-realtime"; patch = ./intel-graphics-realtime.patch; };
  structuredExtraConfig = {
    # Deterministic scheduling
    EXPERT = yes;
    PREEMPT = mkForce yes;
    PREEMPT_LAZY = mkForce no;
    HZ_1000 = yes;
    HZ = freeform "1000";
    NO_HZ_FULL = yes;
    RCU_NOCB_CPU = yes;

    # MIDI 2.0, from the socket to the sequencer
    SND_USB_AUDIO_MIDI_V2 = yes;
    SND_SEQ_UMP = yes;
    SND_UMP_LEGACY_RAWMIDI = yes;

    # Nothing a musician plugs in
    DEBUG_INFO_BTF = mkForce no;
    DEBUG_INFO_NONE = mkForce yes;
    DEBUG_INFO_DWARF_TOOLCHAIN_DEFAULT = mkForce no;
    INFINIBAND = mkForce no;
    SCHED_CLASS_EXT = mkForce no;
  } // lib.optionalAttrs realtime {
    PREEMPT_RT = yes;
    RT_GROUP_SCHED = mkForce no;
  };
})
