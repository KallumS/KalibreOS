# Kalibre, the DAW KalibreOS is named after, built from its own source. The
# libraries its build would download are given to it, each at the version
# Kalibre's cmake/App.cmake names.
{ stdenv, lib, fetchFromGitHub, cmake, ninja, pkg-config, makeWrapper, alsa-lib, jack2, freetype, fontconfig, libx11, libxrandr
, libxinerama, libxcursor, libxext, libxcomposite, libxi, cairo, pango, harfbuzz, libGL, ladspa-header, pipewire, python3 }:
let
  from = owner: repo: rev: hash: more: fetchFromGitHub ({ inherit owner repo rev hash; } // more);
  libraries = {
    CLAP = from "free-audio" "clap" "1.2.9" "sha256-iQRy4+FNT2oun2pkl89A/bPZyv2R0YyF35IhkIwA1B0=" { };
    SIGNALSMITH_STRETCH = from "Signalsmith-Audio" "signalsmith-stretch" "1.4.0" "sha256-HINSAfJpQPWRp6pfmbm08C9TP8aqQuStd2nsLqPXpMw=" { };
    SIGNALSMITH-LINEAR = from "Signalsmith-Audio" "linear" "0.6.4" "sha256-3qGczd2GIO1qlL9VY+moDLR77viPOX/TS4q286UuTew=" { };
    MINIMP3 = from "lieff" "minimp3" "4d4fc5c9cf7446eab24f14dde6e322891dc82135" "sha256-/ckkEWaIGO9rUsfbEd0FomvEM6HedJg8pRKswONUdVc=" { };
    LINK = from "Ableton" "link" "Link-4.1.1" "sha256-TpOq18gTevp6QEs0Jnss/KdCIlDn/y+uu3YpqWDv2e0=" { fetchSubmodules = true; };
    YSFX = from "JoepVanlier" "ysfx" "5c3452fee62583aa3d1b7e877d0c758c4024af89" "sha256-f46hiWcj2oluRqPll+9DkGlcPA642AcCWjnAYJsXAlM=" { fetchSubmodules = true; };
    IMGUI = from "ocornut" "imgui" "v1.91.9b" "sha256-dkukDP0HD8CHC2ds0kmqy7KiGIh4148hMCyA1QF3IMo=" { };
  };
in
stdenv.mkDerivation {
  pname = "kalibre";
  version = "build";
  src = from "KallumS" "Kalibre" "3d4de4f0189ffbfe5cae5c1fc956ced4b6d66214" "sha256-5MofvYlb/IasmofR2HV2csEJC1yiWc1JiiyYIM/Gr5I=" { };
  nativeBuildInputs = [ cmake ninja pkg-config makeWrapper python3 ];
  buildInputs = [ alsa-lib jack2 freetype fontconfig libx11 libxrandr libxinerama libxcursor libxext libxcomposite libxi cairo pango harfbuzz libGL ladspa-header ];
  # Kalibre at this commit opens without its own look (nothing makes one since
  # JUCE went): plain blue buttons, their words cut short. To go when it's
  # mended there.
  postPatch = ''
    substituteInPlace Source/App/Main.cpp \
      --replace-fail '        plugins = std::make_unique<PluginManager>();' '        look = std::make_unique<theme::LookAndFeel>();
        plugins = std::make_unique<PluginManager>();' \
      --replace-fail '    std::unique_ptr<PluginManager> plugins;' '    std::unique_ptr<theme::LookAndFeel> look;   // made first, gone last
    std::unique_ptr<PluginManager> plugins;'
    sed -i '0,/#include/s//#include "Theme.h"\n#include/' Source/App/Main.cpp
    # And no menu in its menu bar opens until a right-click menu has: only that
    # one gave menus their windows.
    substituteInPlace Source/App/Uikf.cpp \
      --replace-fail 'kf::ui::setClipboard (&' 'readyDrawnMenus(); kf::ui::setClipboard (&'
  '';
  # Where its build would have put them. Copies, since Kalibre corrects a line of ysfx.
  preConfigure = lib.concatStrings (lib.mapAttrsToList (n: s: let at = "build/_deps/${lib.toLower n}-src"; in ''
    mkdir -p build/_deps; cp -r --no-preserve=mode ${s} ${at}
    cmakeFlagsArray+=("-DFETCHCONTENT_SOURCE_DIR_${n}=$PWD/${at}")
  '') libraries);
  cmakeFlags = [ "-DCMAKE_BUILD_TYPE=Release" "-DKALIBRE_BUILD_TESTS=OFF" "-DFETCHCONTENT_FULLY_DISCONNECTED=ON" ];
  ninjaFlags = [ "Kalibre" ];
  installPhase = ''
    runHook preInstall
    here=$(dirname "$(find . -type f -name Kalibre -perm -u+x | head -1)")
    mkdir -p $out/lib/kalibre $out/share/icons/hicolor/256x256/apps
    cp $here/Kalibre $here/Licences.txt $out/lib/kalibre/
    cp -r $src/Scripts $out/lib/kalibre/
    cp $src/Resources/linux/kalibre.png $out/share/icons/hicolor/256x256/apps/
    # PipeWire's own JACK, so Kalibre is on the same clock as everything else.
    makeWrapper $out/lib/kalibre/Kalibre $out/bin/kalibre --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath [ pipewire.jack libGL ]}
    runHook postInstall
  '';
  meta = { license = lib.licenses.gpl3Only; mainProgram = "kalibre"; platforms = [ "x86_64-linux" ]; };
}
