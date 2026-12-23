# 0009. Every part replaceable

## Asked
Every component replaceable without reinstalling.

## Decision
Two ways. **By hand:** a program in `/var/lib/kalibre/parts` with a service's name runs in its place, from the next time that service starts. Only the administrator can write there. Take it away and the original's back. **For good:** change one file in `system/` and build. Only what changed is made again, and the result arrives as an ordinary update that can be undone.
