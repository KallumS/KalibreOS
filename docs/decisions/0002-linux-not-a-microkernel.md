# 0002. Linux underneath, the microkernel's idea on top

## Asked
A microkernel with minimal privileged code, and drivers, services and subsystems isolated from one another. Also: drivers that need no input from you, Linux and Windows apps, and every popular format.

## Decision
Those two pull apart. Every microkernel there is (seL4, Redox, Fuchsia's Zircon) lacks drivers for most sound interfaces, graphics cards and Wi-Fi, and none runs Linux and Windows apps well. Writing those drivers is the work of thousands of people over decades. So the kernel is Linux, which has them, and the microkernel's idea is kept where it can be:

- KalibreOS's services are small programs with one job each, walled off from one another. One has privileges.
- Apps and plug-ins are each apart from everything.
- The kernel is one replaceable part of the system.

## What it costs
Linux's drivers run inside the kernel. A bad one can still stop the computer, and they aren't isolated from each other. That part of the request **isn't met**.

## Later
Drivers can be moved out a kind at a time, into small virtual machines of their own (as Qubes OS does for network and USB), without changing anything above. Sound's would be last: it has the least time to spare.
