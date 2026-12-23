# The Windows app tools/test-asio.sh runs.
{ pkgsCross }:
pkgsCross.mingwW64.stdenv.mkDerivation {
  name = "asio-test";
  dontUnpack = true;
  buildPhase = "$CC -O1 -Wall -Werror -o asio-test.exe ${../tools/asio-test.c} -lole32 -ladvapi32";
  installPhase = "install -D asio-test.exe $out/bin/asio-test.exe";
}
