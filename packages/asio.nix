# WineASIO, by the name Wine looks for: a driver is found by the name inside
# it, wineasio.dll, and its files say wineasio64. (64-bit only, as Wine is here.)
{ runCommand, wineasio }:
runCommand "kalibre-asio" { } ''
  mkdir -p $out/lib/wine/x86_64-{windows,unix}
  ln -s ${wineasio}/lib/wine/x86_64-windows/wineasio64.dll $out/lib/wine/x86_64-windows/wineasio.dll
  ln -s ${wineasio}/lib/wine/x86_64-unix/wineasio64.dll.so $out/lib/wine/x86_64-unix/wineasio.dll.so
''
