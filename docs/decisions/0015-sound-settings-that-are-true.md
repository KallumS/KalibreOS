# 0015. Sound settings that are true, and Recording Lock

Adds to [0005](0005-pipewire-is-the-engine.md).

## Asked
An outside review found that a rate or buffer could be shown as set when the engine hadn't taken it, that late blocks could be missed, and that the buffer could change in the middle of a take.

## Decision
A setting is asked for, read back, and only then kept. If that fails, what there was is put back and the person is told. PipeWire keeps a setting it won't use without saying so, so reading it back isn't enough: what the devices are really running at is looked at once a second, and a difference that lasts is shown.

Late blocks are counted for each device and app apart. The first count seen of anything isn't news, whichever program starts first.

**Recording Lock** is a switch, not a guess. An app joined to a microphone may be recording or only listening, and nothing in PipeWire says which. It holds off everyone: the automatic buffer, the person, an AI. It outlives the sound service, but not the computer's restart, so it can't be forgotten for good.

## What it costs
While it's on, a computer that can't keep up clicks rather than takes a larger buffer.
