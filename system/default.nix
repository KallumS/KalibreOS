# KalibreOS, whole. Each part is a file of its own and can be changed or left
# out alone; the same file makes the same system on any computer.
{ ... }:
{
  imports = [
    ./start.nix # how it starts: any drive, going back, the person
    ./sound.nix # the sound engine, and time to run it in
    ./drivers.nix # whatever is plugged in
    ./services.nix # KalibreOS's own services, each behind its own walls
    ./desk.nix # the screen
    ./apps.nix # what runs apps of every kind
    ./safety.nix # what's shut, and what's written down
  ];
}
