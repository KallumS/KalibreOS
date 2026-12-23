# 0005. PipeWire is the sound engine, and the buffer looks after itself

## Asked
A system-wide low-latency engine, ASIO's equal; sample-accurate sound between apps; devices shared and looked after automatically.

## Decision
PipeWire. It runs every app in one graph on one clock, speaks JACK, ALSA and PulseAudio, and Windows apps reach it by ASIO (WineASIO). An interface shows every channel it has, straight through (the “pro audio” profile).

Nobody should have to know what a buffer is, so it's automatic: 64 samples, doubled at once when blocks come late, tried smaller again after ten quiet minutes unless that size already failed. The size can be fixed, from 16 to 1024. What's late in the three seconds after a change isn't counted, since changing it restarts the devices. The next start tries one size below the last: a bad day isn't kept.

## What it costs
The buffer is the whole system's: one struggling app raises it for all.
