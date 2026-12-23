# 0008. The desk: a bar on the left, one window at a time

## Asked
The Good Idea house style, Apple's HIG Foundations, and a menu bar on the left edge that opens apps or Settings, with an AI's way in built into it.

## Decision
What's happening is at the top of the bar (the clock, the delay, whether an AI has the desk), then the ways in, then apps. Wide screens have width to spare, so a bar at the side leaves music its height. Apps fill the rest of the desk: labwc maximises them. Panels open beside the bar, questions and messages at the top.

Colours, sizes and words are Good Idea's (`COLOUR.md`): its 11 themes, and its yellow, which means “on” and nothing else.

The windows are Qt Quick. Kalibre's own framework draws a DAW, and has no text fields for other languages, accessibility or Wayland layers yet.
