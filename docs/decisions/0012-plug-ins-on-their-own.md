# 0012. Plug-ins on their own

## Asked
System-wide plug-in hosting.

## Decision
Any VST3, LV2 or VST2 plug-in opens as an app, by Carla, each in its own process behind its own walls, and is joined to a keyboard or another app in Connections. So an instrument can be played with no DAW open.

CLAP isn't offered that way: Carla 2.5 can't host it. Kalibre hosts CLAP itself.
