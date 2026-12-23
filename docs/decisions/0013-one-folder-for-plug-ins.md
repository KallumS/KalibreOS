# 0013. One folder for plug-ins

## Asked
Plug-ins in Kalibre, from wherever plug-ins come.

## Decision
**Plug-ins**, in Home, holds VST3, CLAP and LV2. The hidden places Linux apps look (`~/.vst3`, `~/.clap`, `~/.lv2`) lead there, so a DAW finds them unset.

An app reads that folder only if its file in `apps/` says `plugins = true`, and can't write to it. It isn't asked about: what's in it is there to be played. A plug-in then lives inside the walls of the app that plays it, and can do only what that app may.

Plug-ins are nearly always made on Ubuntu, and look for libraries where Ubuntu keeps them. The common ones are provided (`system/apps.nix`).

## What it costs
- A plug-in that needs a library not on that list won't load until it's added there.
- Its installer, if it has one, can't put it there: a plug-in is dragged in.
- One that checks a licence over the network needs Kalibre to be allowed the network.
