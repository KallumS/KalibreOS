# 0003. Built on NixOS

## Asked
Reproducible configurations, going back after a bad update, every part replaceable, updates that are proved.

## Decision
NixOS makes a whole system from one description, keeps each version whole beside the last, and names every file by what it was made from. Those requests are how it already works, so they didn't have to be invented. Nixpkgs is pinned (`flake.lock`): the same commit makes the same system.

## What it costs
A program made for another Linux doesn't find its libraries where it expects. AppImages, Flathub, containers and `nix-ld` cover nearly all of them.
